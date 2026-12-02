// SPDX-License-Identifier: AGPL-3.0-or-later
//! canable-hwtest: automated hardware tests for CANable 2.5 adapters and firmware builds.
//!
//! Run `canable-hwtest help` for the commands. See Rust/hwtest/README.md.

mod adapter;
mod candle_tests;
mod files;
mod report;
mod slcan_tests;

use adapter::Mode;
use canable25::fwmatch;
use report::{Report, Run, Status};
use std::path::PathBuf;
use std::time::Duration;

const HELP: &str = "\
canable-hwtest – automated hardware tests for CANable 2.5 adapters (Candlelight and Slcan firmware)

Connect ONE adapter (no CAN bus needed: the tests use internal loopback), close CAN Bench, then:

  canable-hwtest list
      Show the connected adapters and their USB details.

  canable-hwtest test [options]
      Test the firmware that is on the adapter now.

  canable-hwtest compare --candidate <FILES> [--baseline <FILES>] [options]
      Flash the baseline firmware, test it, flash the candidate, test it – for Candlelight and Slcan –
      and write a side-by-side report. The adapter ends with the candidate Candlelight firmware.

  canable-hwtest flash <FILES> [--kind candlelight|slcan]
      Flash the matching file for this adapter and start it.

<FILES> is `release` (the latest release on GitHub, the default baseline), a folder of .dfu files,
a .zip (for example the firmware artifact of a GitHub Actions run), or one .dfu file.

Options:
  --kinds both|candlelight|slcan   firmware types to test (default: both)
  --finish candidate|baseline|none which firmware to leave on the adapter after compare (default: candidate)
  --interactive                    also ask you to unplug/replug the adapter and to sleep the computer
  --socketcan                      Linux: also test through the kernel driver (needs can-utils and sudo)
  --can-bench <PATH>               take screenshots of CAN Bench with this adapter at the end
  --seconds <N>                    duration of each throughput run (default 5)
  --frames <N>                     frames per loopback test (default 500)
  --serial <KEY>                   which adapter, if several are connected (first 12 digits of the serial)
  --board <NAME> --mcu <MCU>       board and processor, if the firmware cannot tell (legacy / DFU mode)
  --report <DIR>                   where to write report.md and results.json (default hwtest-<date-time>)
";

pub struct Opts {
    pub seconds: f64,
    pub frames: usize,
    interactive: bool,
    socketcan: bool,
    kinds: Vec<&'static str>,
    finish: String,
    can_bench: Option<PathBuf>,
    serial: Option<String>,
    board: Option<String>,
    mcu: Option<String>,
    report: PathBuf,
    baseline: String,
    candidate: Option<String>,
    files: Option<String>,
    kind: Option<String>,
}

fn parse_args(args: &[String]) -> Result<Opts, String> {
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let mut o = Opts {
        seconds: 5.0,
        frames: 500,
        interactive: false,
        socketcan: false,
        kinds: vec!["Candlelight", "Slcan"],
        finish: "candidate".into(),
        can_bench: None,
        serial: None,
        board: None,
        mcu: None,
        report: PathBuf::from(format!("hwtest-{stamp}")),
        baseline: "release".into(),
        candidate: None,
        files: None,
        kind: None,
    };
    let mut i = 0;
    let val = |i: &mut usize| -> Result<String, String> {
        *i += 1;
        args.get(*i).cloned().ok_or_else(|| format!("{} needs a value", args[*i - 1]))
    };
    while i < args.len() {
        match args[i].as_str() {
            "--seconds" => o.seconds = val(&mut i)?.parse().map_err(|_| "--seconds needs a number")?,
            "--frames" => o.frames = val(&mut i)?.parse().map_err(|_| "--frames needs a number")?,
            "--interactive" => o.interactive = true,
            "--socketcan" => o.socketcan = true,
            "--kinds" => {
                o.kinds = match val(&mut i)?.to_lowercase().as_str() {
                    "both" => vec!["Candlelight", "Slcan"],
                    "candlelight" | "candle" => vec!["Candlelight"],
                    "slcan" => vec!["Slcan"],
                    k => return Err(format!("unknown --kinds {k}")),
                }
            }
            "--kind" => o.kind = Some(val(&mut i)?),
            "--finish" => o.finish = val(&mut i)?,
            "--can-bench" => o.can_bench = Some(PathBuf::from(val(&mut i)?)),
            "--serial" => o.serial = Some(val(&mut i)?.to_uppercase()),
            "--board" => o.board = Some(val(&mut i)?),
            "--mcu" => o.mcu = Some(val(&mut i)?),
            "--report" => o.report = PathBuf::from(val(&mut i)?),
            "--baseline" => o.baseline = val(&mut i)?,
            "--candidate" => o.candidate = Some(val(&mut i)?),
            a if a.starts_with("--") => return Err(format!("unknown option {a}")),
            a => o.files = Some(a.to_string()),
        }
        i += 1;
    }
    Ok(o)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("help");
    let opts = match parse_args(args.get(1..).unwrap_or(&[])) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("{e}\n\n{HELP}");
            std::process::exit(2);
        }
    };
    let r = match cmd {
        "list" => list(),
        "test" => test(&opts),
        "compare" => compare(&opts),
        "flash" => flash_cmd(&opts),
        _ => {
            print!("{HELP}");
            Ok(0)
        }
    };
    match r {
        Ok(failures) => std::process::exit(if failures > 0 { 1 } else { 0 }),
        Err(e) => {
            eprintln!("\nError: {e}");
            std::process::exit(2);
        }
    }
}

fn list() -> Result<usize, String> {
    let all = adapter::scan();
    if all.is_empty() {
        println!("No CANable adapter found (Candlelight 1D50:606F, Slcan 16D0:117E, DFU 0483:DF11).");
    }
    for (key, m) in &all {
        println!("{key}  {}", m.name());
        for (k, v) in adapter::usb_fingerprint(m) {
            if k != "Configuration descriptor" {
                println!("    {k}: {v}");
            }
        }
    }
    Ok(0)
}

/// The adapter to test: the only one connected, or the one given with --serial.
fn choose(opts: &Opts) -> Result<(String, Mode), String> {
    let all = adapter::scan();
    match &opts.serial {
        Some(s) => all.into_iter().find(|(k, _)| k == s).ok_or_else(|| format!("No adapter with serial {s} (see `canable-hwtest list`)")),
        None => {
            let mut keys: Vec<&String> = all.iter().map(|(k, _)| k).collect();
            keys.dedup();
            match keys.len() {
                0 => Err("No CANable adapter found. Connect one (and on Linux install the udev rule).".into()),
                1 => Ok(all.into_iter().next().unwrap()),
                _ => Err("Several adapters are connected; choose one with --serial (see `canable-hwtest list`).".into()),
            }
        }
    }
}

fn detected(opts: &Opts, m: &Mode) -> Result<fwmatch::Detected, String> {
    if let (Some(b), Some(c)) = (&opts.board, &opts.mcu) {
        return Ok(fwmatch::Detected { kind: String::new(), board: b.clone(), mcu: c.clone() });
    }
    adapter::detect(m)
}

fn prompt(interactive: bool) -> impl Fn(&str) {
    move |msg: &str| {
        println!("\n>>> {msg}");
        if interactive {
            println!("    (press Enter when done)");
            let mut s = String::new();
            let _ = std::io::stdin().read_line(&mut s);
        }
    }
}

fn run_suite(run: &mut Run, key: &str, kind: &str, opts: &Opts) {
    match kind {
        "Candlelight" => {
            candle_tests::suite(run, key, opts);
            if opts.socketcan {
                candle_tests::socketcan(run, key);
            }
        }
        _ => slcan_tests::suite(run, key, opts),
    }
}

fn test(opts: &Opts) -> Result<usize, String> {
    let (key, m) = choose(opts)?;
    let kind = match m {
        Mode::Candle(_) => "Candlelight",
        Mode::Slcan { .. } => "Slcan",
        Mode::Boot(_) => return Err("The adapter is in DFU mode. Flash a firmware first (`canable-hwtest flash release`).".into()),
    };
    let mut report = Report::new();
    report.note(format!("Adapter {key}, firmware on the adapter: {kind}"));
    let mut run = Run::new(&format!("current {kind}"), "firmware on the adapter");
    run_suite(&mut run, &key, kind, opts);
    if opts.interactive {
        interactive(&mut run, &key, kind);
    }
    report.runs.push(run);
    finish_report(&report, opts)
}

/// Enters DFU mode, flashes the file, waits for the firmware to start. Records the times.
fn flash_step(run: &mut Run, key: &str, file: &files::FwFile, opts: &Opts) -> bool {
    let dfu_file = match file.parse() {
        Ok(f) => f,
        Err(e) => {
            run.add("Read firmware file", Status::Fail, e);
            return false;
        }
    };
    match adapter::enter_dfu(key, &prompt(opts.interactive)) {
        Ok(t) => run.metric("Enter DFU mode", Status::Pass, t.as_secs_f64() * 1000.0, "ms", true, ""),
        Err(e) => {
            run.add("Enter DFU mode", Status::Fail, e);
            return false;
        }
    }
    let r = adapter::flash(key, &dfu_file, &|s| println!("      {s} …"));
    if !run.result("Flash (erase, write, verify)", &r, &file.name) {
        return false;
    }
    let want = file.kind.clone();
    match adapter::wait_for(key, Duration::from_secs(20), |m| m.name() == want) {
        Some((_, t)) => {
            // from leaving DFU mode until the computer has enumerated the firmware (includes the LED blink)
            run.metric("Start-up until the computer sees the adapter", Status::Pass, t.as_secs_f64() * 1000.0, "ms", true, "");
            std::thread::sleep(Duration::from_millis(1500)); // let the OS bind its drivers
            true
        }
        None => {
            run.add("Start-up until the computer sees the adapter", Status::Fail, format!("not found as {want} within 20 s"));
            false
        }
    }
}

fn flash_cmd(opts: &Opts) -> Result<usize, String> {
    let spec = opts.files.clone().unwrap_or_else(|| "release".into());
    let (key, m) = choose(opts)?;
    let det = detected(opts, &m)?;
    let set = files::FwSet::load(&spec)?;
    let kind = match opts.kind.as_deref().map(str::to_lowercase).as_deref() {
        Some("slcan") => "Slcan",
        Some(_) => "Candlelight",
        None if det.kind.is_empty() => "Candlelight",
        None => {
            if det.kind == "Slcan" {
                "Slcan"
            } else {
                "Candlelight"
            }
        }
    };
    let file = set.pick(kind, &det).ok_or_else(|| format!("No {kind} file for {} / {} in {}", det.board, det.mcu, set.source))?;
    let mut run = Run::new("flash", &file.name);
    let ok = flash_step(&mut run, &key, file, opts);
    Ok(if ok { 0 } else { 1 })
}

fn compare(opts: &Opts) -> Result<usize, String> {
    let cand_spec = opts.candidate.clone().or_else(|| opts.files.clone()).ok_or("compare needs --candidate <FILES>")?;
    let (key, m) = choose(opts)?;
    let det = detected(opts, &m)?;
    let baseline = files::FwSet::load(&opts.baseline)?;
    let candidate = files::FwSet::load(&cand_spec)?;
    let mut report = Report::new();
    report.note(format!("Adapter {key}: board {}, processor {}", det.board, det.mcu));
    report.note(format!("Baseline: {}", baseline.source));
    report.note(format!("Candidate: {}", candidate.source));
    report.note(format!("Operating system: {} {}", std::env::consts::OS, std::env::consts::ARCH));

    for (label, set) in [("baseline", &baseline), ("candidate", &candidate)] {
        for kind in &opts.kinds {
            let Some(file) = set.pick(kind, &det) else {
                report.note(format!("{label}: no {kind} file for {} / {}", det.board, det.mcu));
                continue;
            };
            let mut run = Run::new(&format!("{label} {kind}"), &format!("{} ({})", file.name, set.source));
            if flash_step(&mut run, &key, file, opts) {
                run_suite(&mut run, &key, kind, opts);
                if opts.interactive && label == "candidate" {
                    interactive(&mut run, &key, kind);
                }
            }
            report.runs.push(run);
            let _ = report.save(&opts.report, "CANable hardware test (in progress)");
        }
    }

    let end = match opts.finish.as_str() {
        "baseline" => Some(&baseline),
        "none" => None,
        _ => Some(&candidate),
    };
    if let Some(set) = end {
        if let Some(file) = set.pick("Candlelight", &det) {
            let mut run = Run::new("finish", &file.name);
            flash_step(&mut run, &key, file, opts);
        }
    }
    if let Some(cb) = &opts.can_bench {
        screenshots(&mut report, cb, opts);
    }
    finish_report(&report, opts)
}

/// Replugging and sleep: things only a person can do.
fn interactive(run: &mut Run, key: &str, kind: &str) {
    let ask = prompt(true);
    for i in 1..=3 {
        println!("\n>>> Replug test {i} of 3: unplug the adapter now.");
        if adapter::wait_gone(key, Duration::from_secs(60)).is_none() {
            run.add(&format!("Replug {i}"), Status::Skip, "the adapter was not unplugged within 60 s");
            continue;
        }
        println!(">>> Unplugged. Plug it in again.");
        let back = adapter::wait_for(key, Duration::from_secs(60), |m| m.name() == kind);
        run.add(&format!("Replug {i}: found again"), if back.is_some() { Status::Pass } else { Status::Fail }, "");
    }
    std::thread::sleep(Duration::from_millis(1500));
    quick_check(run, key, kind, "after replugging");
    ask("Sleep test: put the computer to sleep (suspend), wake it after about 10 s, log in, then come back here.");
    let back = adapter::wait_for(key, Duration::from_secs(30), |m| m.name() == kind);
    run.add("After sleep: found again", if back.is_some() { Status::Pass } else { Status::Fail }, "");
    std::thread::sleep(Duration::from_millis(1500));
    quick_check(run, key, kind, "after sleep");
    let blink = yes_no("Did the LEDs blink 4 times each time the adapter was plugged in, and after waking up?");
    run.add("LEDs blink at start-up (your answer)", if blink { Status::Pass } else { Status::Fail }, "");
}

fn yes_no(q: &str) -> bool {
    loop {
        println!("\n>>> {q} [y/n]");
        let mut s = String::new();
        if std::io::stdin().read_line(&mut s).is_err() {
            return false;
        }
        match s.trim().to_lowercase().as_str() {
            "y" | "yes" => return true,
            "n" | "no" => return false,
            _ => {}
        }
    }
}

/// Opens the adapter and reads its information.
fn quick_check(run: &mut Run, key: &str, kind: &str, when: &str) {
    let name = format!("Opens and answers {when}");
    match adapter::find(key) {
        Some(m) => {
            let r = adapter::detect(&m).map(|d| format!("{} / {}", d.board, d.mcu));
            let _ = kind;
            run.result(&name, &r, r.clone().unwrap_or_default());
        }
        None => run.add(&name, Status::Fail, "not connected"),
    }
}

/// CAN Bench with the adapter: firmware page (auto-selected file, photo), terminal (opened), updates.
fn screenshots(report: &mut Report, cb: &std::path::Path, opts: &Opts) {
    let _ = std::fs::create_dir_all(&opts.report);
    for (name, args) in [
        ("canbench-firmware.png", vec!["--firmware"]),
        ("canbench-terminal.png", vec!["--open"]),
        ("canbench-updates.png", vec!["--updates"]),
    ] {
        let out = opts.report.join(name);
        let mut c = std::process::Command::new(cb);
        c.args(&args).args(["--shot-delay", "6000", "--screenshot"]).arg(&out);
        match c.status() {
            Ok(s) if s.success() && out.exists() => report.note(format!("Screenshot: {name} (check it)")),
            Ok(s) => report.note(format!("Screenshot {name} failed ({s})")),
            Err(e) => report.note(format!("Cannot start CAN Bench ({}): {e}", cb.display())),
        }
    }
}

fn finish_report(report: &Report, opts: &Opts) -> Result<usize, String> {
    report.save(&opts.report, "CANable hardware test")?;
    let fails = report.total_failures();
    println!(
        "\n{}  Report: {}",
        if fails == 0 { "All checks passed.".to_string() } else { format!("{fails} check(s) FAILED.") },
        opts.report.join("report.md").display()
    );
    Ok(fails)
}
