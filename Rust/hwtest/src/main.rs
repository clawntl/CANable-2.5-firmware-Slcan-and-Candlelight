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

  canable-hwtest all [--interactive]
      Test everything: the latest release, then the firmware of every branch build on GitHub (test
      pre-releases), for Candlelight and Slcan, and screenshots of every CAN Bench branch build with
      the adapter. The replug and sleep tests (asked at the start) run last, on the branch that changes USB.
      Linux: the SocketCAN test runs too when can-utils is installed. Ends with the release firmware.

  canable-hwtest compare --candidate <FILES> [--baseline <FILES>] [options]
      Flash the baseline firmware, test it, flash the candidate, test it – for Candlelight and Slcan –
      and write a side-by-side report. Does it 3 times (--repeat), then writes a summary of all runs and
      packs everything into one zip file. The adapter ends with the candidate Candlelight firmware.

  canable-hwtest builds
      List the branch test builds on GitHub that `all` tests.

  canable-hwtest flash <FILES> [--kind candlelight|slcan]
      Flash the matching file for this adapter and start it.

<FILES> is `release` (the latest release on GitHub, the default baseline), a folder of .dfu files,
a .zip (for example the firmware artifact of a GitHub Actions run), or one .dfu file.

Options:
  --kinds both|candlelight|slcan   firmware types to test (default: both)
  --finish candidate|baseline|none which firmware to leave on the adapter after compare (default: candidate)
  --replug / --no-replug           unplug/replug test at the end (you unplug the adapter 3 times)
  --sleep / --no-sleep             sleep test at the end (you put the computer to sleep and wake it)
  --interactive                    both of the above. Without these options the tool asks at the start;
                                   everything else then runs on its own, the hands-on tests come last
  --interactive-on <BRANCH>        all: which branch gets those tests (default: the one with usb in its name)
  --socketcan                      Linux: also test through the kernel driver (needs can-utils and sudo)
  --can-bench <PATH>               take screenshots of CAN Bench with this adapter at the end
  --seconds <N>                    duration of each throughput run (default 5)
  --repeat <N>                     compare: how many times to run the tests (default 3)
  --frames <N>                     frames per loopback test (default 500)
  --serial <KEY>                   which adapter, if several are connected (first 12 digits of the serial)
  --board <NAME> --mcu <MCU>       board and processor, if the firmware cannot tell (legacy / DFU mode)
  --report <DIR>                   where to write report.md and results.json (default hwtest-<date-time>);
                                   compare: run1, run2, … and summary.md in it, and <DIR>.zip next to it
";

#[derive(Clone)]
pub struct Opts {
    pub seconds: f64,
    pub frames: usize,
    repeat: usize,
    interactive: bool,
    /// hands-on tests at the end: None = ask at the start
    replug: Option<bool>,
    sleep: Option<bool>,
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
    interactive_on: Option<String>,
}

fn parse_args(args: &[String]) -> Result<Opts, String> {
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let mut o = Opts {
        seconds: 5.0,
        frames: 500,
        repeat: 3,
        interactive: false,
        replug: None,
        sleep: None,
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
        interactive_on: None,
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
            "--repeat" => {
                o.repeat = val(&mut i)?.parse().ok().filter(|n| *n > 0).ok_or("--repeat needs a number, 1 or more")?
            }
            "--interactive" => {
                o.replug = Some(true);
                o.sleep = Some(true);
            }
            "--replug" => o.replug = Some(true),
            "--no-replug" => o.replug = Some(false),
            "--sleep" => o.sleep = Some(true),
            "--no-sleep" => o.sleep = Some(false),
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
            "--interactive-on" => o.interactive_on = Some(val(&mut i)?),
            "--can-bench" => o.can_bench = Some(PathBuf::from(val(&mut i)?)),
            "--serial" => o.serial = Some(val(&mut i)?.to_uppercase()),
            "--board" => o.board = Some(val(&mut i)?),
            "--mcu" => o.mcu = Some(val(&mut i)?),
            "--report" => o.report = PathBuf::from(val(&mut i)?),
            "--baseline" => o.baseline = val(&mut i)?,
            "--candidate" => o.candidate = Some(val(&mut i)?),
            "--fetch-can-bench" => o.files = Some("--fetch-can-bench".into()),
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
    let mut opts = match parse_args(args.get(1..).unwrap_or(&[])) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("{e}\n\n{HELP}");
            std::process::exit(2);
        }
    };
    if cmd == "all" && cfg!(target_os = "linux") {
        opts.socketcan = true; // skipped by itself when can-utils is not installed
    }
    if matches!(cmd, "all" | "compare" | "test") {
        // ask now, so that everything else can run without anybody watching
        use std::io::IsTerminal;
        let ask = std::io::stdin().is_terminal();
        if opts.replug.is_none() {
            opts.replug = Some(ask && yes_no("At the end, test unplugging and plugging in the adapter (3 times, you do it)?"));
        }
        if opts.sleep.is_none() {
            opts.sleep = Some(ask && yes_no("At the end, test sleep (you put the computer to sleep and wake it)?"));
        }
        opts.interactive = opts.replug == Some(true) || opts.sleep == Some(true);
        if opts.interactive {
            println!("\nEverything else now runs on its own; the tool beeps when it needs you.");
        }
    }
    let r = match cmd {
        "list" => list(),
        "test" => test(&opts),
        "compare" => compare(&opts),
        "all" => all(&opts),
        "builds" => builds(opts.files.as_deref() == Some("--fetch-can-bench")),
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

/// The test builds on GitHub that `all` would use.
fn builds(fetch: bool) -> Result<usize, String> {
    for repo in [files::REPO, "clawntl/can-bench"] {
        println!("{repo}:");
        let list = files::test_builds(repo)?;
        if list.is_empty() {
            println!("  (no test builds)");
        }
        for b in list {
            let names: Vec<&str> = b.assets.iter().map(|(n, _)| n.as_str()).collect();
            println!("  {} ({}): {} files", b.branch, b.tag, names.len());
            if fetch && repo != files::REPO {
                let dir = std::env::temp_dir().join(format!("hwtest-{}", b.tag));
                match files::fetch_can_bench(&b, &dir) {
                    Ok(p) => println!("    CAN Bench unpacked: {}", p.display()),
                    Err(e) => println!("    {e}"),
                }
            }
        }
    }
    Ok(0)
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
/// CAN Bench's udev rule (packaging/linux/60-can-bench.rules in the CAN Bench repository).
const UDEV_RULE: &str = r#"# CAN Bench: let normal users open CANable 2.5 adapters without root (installed by canable-hwtest).
# The number must stay below 73: systemd gives the logged-in user access to devices tagged "uaccess" in 73-seat-late.rules.
SUBSYSTEM=="usb", ATTRS{idVendor}=="1d50", ATTRS{idProduct}=="606f", MODE="0660", TAG+="uaccess"
SUBSYSTEM=="tty", ATTRS{idVendor}=="16d0", ATTRS{idProduct}=="117e", MODE="0660", TAG+="uaccess"
SUBSYSTEM=="usb", ATTRS{idVendor}=="0483", ATTRS{idProduct}=="df11", MODE="0660", TAG+="uaccess"
"#;

/// Whether this program may open the adapter (Linux: needs the udev rule or root).
fn can_open(m: &Mode) -> Result<(), String> {
    match m {
        Mode::Candle(d) | Mode::Boot(d) => adapter::open(d).map(|_| ()),
        Mode::Slcan { port, .. } => serialport::new(port, 115_200).open().map(|_| ()).map_err(|e| format!("Cannot open {port}: {e}")),
    }
}

fn denied(e: &str) -> bool {
    e.contains("ermission") || e.contains("errno 13") || e.contains("Access is denied")
}

/// The adapter to test, after making sure it can be opened: on Linux, offers to install the udev rule.
fn choose_ready(opts: &Opts) -> Result<(String, Mode), String> {
    let (key, m) = choose(opts)?;
    let Err(e) = can_open(&m) else { return Ok((key, m)) };
    if !denied(&e) || !cfg!(target_os = "linux") {
        return Err(e);
    }
    let path = "/etc/udev/rules.d/60-can-bench.rules";
    println!("\nLinux does not let this program open the adapter: {e}");
    if std::path::Path::new(path).exists() {
        println!("The rule {path} is installed but not active for this device yet.");
    } else if yes_no(&format!("Install CAN Bench's udev rule ({path}) now? It asks for your sudo password once.")) {
        let tmp = std::env::temp_dir().join("60-can-bench.rules");
        std::fs::write(&tmp, UDEV_RULE).map_err(|e| e.to_string())?;
        let ok = std::process::Command::new("sh")
            .args(["-c", &format!("sudo install -m 644 '{}' {path} && sudo udevadm control --reload && sudo udevadm trigger", tmp.display())])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if !ok {
            return Err(format!("Installing the rule failed. By hand: sudo cp {} {path} && sudo udevadm control --reload && sudo udevadm trigger", tmp.display()));
        }
        std::thread::sleep(Duration::from_secs(2));
        if let Some(m) = adapter::find(&key) {
            if can_open(&m).is_ok() {
                println!("Rule installed – access works.");
                return Ok((key, m));
            }
        }
    } else {
        return Err("Without the udev rule, run the tool with sudo, or install CAN Bench's Arch package (from its PR #4 build).".into());
    }
    // a device that was already plugged in gets its new permissions when it is plugged in again
    println!("\n>>> Unplug the adapter and plug it in again.");
    adapter::wait_gone(&key, Duration::from_secs(120)).ok_or("The adapter was not unplugged.")?;
    let (m, _) = adapter::wait_for(&key, Duration::from_secs(120), |_| true).ok_or("The adapter did not come back.")?;
    std::thread::sleep(Duration::from_secs(1));
    can_open(&m).map_err(|e| format!("Still no access after replugging: {e}. Try running with sudo."))?;
    println!("Access works.");
    Ok((key, m))
}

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

fn detected(opts: &Opts, key: &str, m: &Mode) -> Result<fwmatch::Detected, String> {
    if let (Some(b), Some(c)) = (&opts.board, &opts.mcu) {
        return Ok(fwmatch::Detected { kind: String::new(), board: b.clone(), mcu: c.clone() });
    }
    let first = match adapter::detect(m) {
        Ok(d) => {
            println!("Board: {} ({})", d.board, d.mcu);
            return Ok(d);
        }
        Err(e) => e,
    };
    if let Some(d) = adapter::board_from_can_bench(key) {
        println!("Board (remembered by CAN Bench): {} ({})", d.board, d.mcu);
        return Ok(d);
    }
    println!("{first}");
    choose_board()
}

/// Asks which board the adapter is, from the boards of the latest release.
fn choose_board() -> Result<fwmatch::Detected, String> {
    let set = files::FwSet::load("release")?;
    let mut boards: Vec<(String, String)> = set.files.iter().map(|f| (f.board.clone(), f.mcu.clone())).collect();
    boards.sort();
    boards.dedup();
    println!("\nWhich board is connected?");
    for (i, (b, m)) in boards.iter().enumerate() {
        println!("  {:>2}  {b} ({m})", i + 1);
    }
    loop {
        println!("Type the number and press Enter:");
        let mut s = String::new();
        if std::io::stdin().read_line(&mut s).map(|n| n == 0).unwrap_or(true) {
            return Err("No board chosen; pass --board and --mcu.".into());
        }
        if let Some((b, m)) = s.trim().parse::<usize>().ok().and_then(|n| boards.get(n.wrapping_sub(1))) {
            return Ok(fwmatch::Detected { kind: String::new(), board: b.clone(), mcu: m.clone() });
        }
    }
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
    let (key, m) = choose_ready(opts)?;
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
        interactive(&mut run, &key, kind, opts);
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
    let mut entered = adapter::enter_dfu(key, &prompt(opts.interactive));
    if let Err(e) = &entered {
        // the firmware that was on the adapter does not answer any more: a person can bring it back
        run.add("Firmware before this one enters DFU mode", Status::Fail, e.clone());
        if !ask_replug(key) {
            run.add("Enter DFU mode", Status::Fail, "the adapter was not plugged in again within 10 minutes");
            return false;
        }
        entered = adapter::enter_dfu(key, &prompt(opts.interactive));
    }
    match entered {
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

/// The adapter hangs: waits until it has been unplugged and plugged in again.
fn ask_replug(key: &str) -> bool {
    let limit = Duration::from_secs(600);
    print!("\x07");
    println!("\n>>> The adapter does not answer. UNPLUG it and PLUG IT IN again; the tests then go on by themselves.");
    println!(">>> (If that does not help: hold its BOOT button while plugging it in. Waiting up to 10 minutes.)");
    if adapter::wait_gone(key, limit).is_none() || adapter::wait_for(key, limit, |_| true).is_none() {
        return false;
    }
    std::thread::sleep(Duration::from_millis(1500)); // let the OS bind its drivers
    true
}

fn flash_cmd(opts: &Opts) -> Result<usize, String> {
    let spec = opts.files.clone().unwrap_or_else(|| "release".into());
    let (key, m) = choose_ready(opts)?;
    let det = detected(opts, &key, &m)?;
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
    let (key, m) = choose_ready(opts)?;
    let det = detected(opts, &key, &m)?;
    let baseline = files::FwSet::load(&opts.baseline)?;
    let candidate = files::FwSet::load(&cand_spec)?;
    let dir = new_folder(&opts.report);
    let cands = vec![("candidate".to_string(), candidate)];
    let mut reports: Vec<Report> = Vec::new();
    for n in 1..=opts.repeat {
        println!("\n##### Run {n} of {} #####", opts.repeat);
        let o = Opts { report: dir.join(format!("run{n}")), ..opts.clone() };
        let mut report = Report::new();
        header(&mut report, &key, &det);
        report.note(format!("Baseline: {}", baseline.source));
        report.note(format!("Candidate: {}", cands[0].1.source));
        // alternate, so that a slow phase of the computer does not always hit the same firmware
        let baseline_last = n % 2 == 0;
        report.note(format!("Tested first: {}", if baseline_last { "candidate" } else { "baseline" }));
        let ok = test_sets(&mut report, &key, &det, &o, &baseline, &cands, baseline_last);
        if ok && n == opts.repeat {
            if opts.interactive {
                hands_on(&mut report, &key, &det, &o, "candidate", &cands[0].1);
            }
            let end = match opts.finish.as_str() {
                "baseline" => Some(&baseline),
                "none" => None,
                _ => Some(&cands[0].1),
            };
            finish_flash(&key, &det, end, &o);
            if let Some(cb) = &opts.can_bench {
                screenshots(&mut report, cb, "", &o);
            }
        }
        let saved = finish_report(&report, &o);
        reports.push(report);
        if let Err(e) = saved {
            eprintln!("Cannot save the report of run {n}: {e}");
        }
        if !ok {
            println!("\nStopped in run {n} of {}: flashing failed.", opts.repeat);
            break;
        }
    }

    let fails = reports.iter().map(Report::total_failures).sum();
    let summary = report::summary(&reports);
    std::fs::create_dir_all(&dir).map_err(|e| format!("Cannot create {}: {e}", dir.display()))?;
    std::fs::write(dir.join("summary.md"), &summary).map_err(|e| e.to_string())?;
    let zip_file = zip_name(&dir);
    report::zip_folder(&dir, &zip_file)?;
    println!("\n{summary}\nAll results: {}", std::path::absolute(&zip_file).unwrap_or(zip_file).display());
    Ok(fails)
}

/// "result" → "result.zip" (keeps dots in the folder name).
fn zip_name(dir: &std::path::Path) -> PathBuf {
    let mut name = dir.file_name().unwrap_or(std::ffi::OsStr::new("hwtest")).to_os_string();
    name.push(".zip");
    dir.with_file_name(name)
}

/// The folder, or "<folder>-2", … if it (or its zip file) exists: never mix in or overwrite older results.
fn new_folder(dir: &std::path::Path) -> PathBuf {
    let mut p = dir.to_path_buf();
    let mut n = 2;
    while p.exists() || zip_name(&p).exists() {
        let mut name = dir.file_name().unwrap_or(std::ffi::OsStr::new("hwtest")).to_os_string();
        name.push(format!("-{n}"));
        p = dir.with_file_name(name);
        n += 1;
    }
    p
}

fn header(report: &mut Report, key: &str, det: &fwmatch::Detected) {
    report.note(format!("Adapter {key}: board {}, processor {}", det.board, det.mcu));
    report.note(format!("Operating system: {} {}", std::env::consts::OS, std::env::consts::ARCH));
}

/// Flashes and tests the baseline, then every candidate, for each firmware type.
fn test_sets(
    report: &mut Report,
    key: &str,
    det: &fwmatch::Detected,
    opts: &Opts,
    baseline: &files::FwSet,
    candidates: &[(String, files::FwSet)],
    baseline_last: bool,
) -> bool {
    let mut all: Vec<(&str, &files::FwSet, bool)> =
        std::iter::once(("baseline", baseline, true)).chain(candidates.iter().map(|(l, s)| (l.as_str(), s, false))).collect();
    if baseline_last {
        all.rotate_left(1);
    }
    for (label, set, is_base) in all {
        for kind in &opts.kinds {
            let Some(file) = set.pick(kind, det) else {
                report.note(format!("{label}: no {kind} file for {} / {}", det.board, det.mcu));
                continue;
            };
            let mut run = Run::new(&format!("{label} {kind}"), &format!("{} ({})", file.name, set.source));
            run.kind = kind.to_string();
            run.baseline = is_base;
            if !flash_step(&mut run, key, file, opts) {
                report.runs.push(run);
                report.note("Stopped: flashing failed, so the remaining firmwares were not tested (see the error above).");
                return false;
            }
            run_suite(&mut run, key, kind, opts);
            report.runs.push(run);
            let _ = report.save(&opts.report, "CANable hardware test (in progress)");
        }
    }
    true
}

/// Leaves the adapter with the Candlelight firmware of `set`.
fn finish_flash(key: &str, det: &fwmatch::Detected, set: Option<&files::FwSet>, opts: &Opts) {
    if let Some(file) = set.and_then(|s| s.pick("Candlelight", det)) {
        let mut run = Run::new("finish", &file.name);
        flash_step(&mut run, key, file, opts);
    }
}

/// Everything: the release against every firmware test build (CI pre-releases "test-<branch>"),
/// then screenshots of every CAN Bench test build with the adapter.
fn all(opts: &Opts) -> Result<usize, String> {
    let (key, m) = choose_ready(opts)?;
    let det = detected(opts, &key, &m)?;
    let mut report = Report::new();
    header(&mut report, &key, &det);
    let baseline = files::FwSet::load("release")?;
    report.note(format!("Baseline: {}", baseline.source));

    // the firmware of every branch; builds identical to the release or to another branch are tested once
    let fingerprint = |set: &files::FwSet| -> Vec<u8> {
        ["Candlelight", "Slcan"].iter().filter_map(|k| set.pick(k, &det)).flat_map(|f| f.bytes.clone()).collect()
    };
    let base_fp = fingerprint(&baseline);
    let mut candidates: Vec<(String, files::FwSet)> = Vec::new();
    let mut seen: Vec<(Vec<u8>, String)> = Vec::new();
    for b in files::test_builds(files::REPO)? {
        match files::FwSet::load(&format!("tag:{}", b.tag)) {
            Ok(set) => {
                let fp = fingerprint(&set);
                if fp.is_empty() {
                    report.note(format!("{}: no firmware for this board", b.branch));
                } else if fp == base_fp {
                    report.note(format!("{}: same firmware as the release – not tested again", b.branch));
                } else if let Some((_, other)) = seen.iter().find(|(f, _)| *f == fp) {
                    report.note(format!("{}: same firmware as {other} – not tested again", b.branch));
                } else {
                    report.note(format!("Candidate: {} ({})", b.branch, set.source));
                    seen.push((fp, b.branch.clone()));
                    candidates.push((b.branch.clone(), set));
                }
            }
            Err(e) => report.note(format!("{}: {e}", b.branch)),
        }
    }
    // the replug and sleep tests: on the branch that changes USB (or the one chosen), they are slow
    let interactive_for = if opts.interactive {
        opts.interactive_on
            .clone()
            .or_else(|| candidates.iter().map(|(l, _)| l.clone()).find(|l| l.to_lowercase().contains("usb")))
            .or_else(|| candidates.last().map(|(l, _)| l.clone()))
    } else {
        None
    };
    if let Some(b) = &interactive_for {
        report.note(format!("Replug and sleep tests on: {b}"));
    }
    if !test_sets(&mut report, &key, &det, opts, &baseline, &candidates, false) {
        return finish_report(&report, opts);
    }
    if let Some(b) = &interactive_for {
        if let Some((_, set)) = candidates.iter().find(|(l, _)| l == b) {
            hands_on(&mut report, &key, &det, opts, b, set);
        }
    }

    // leave the adapter with the release firmware, then let every CAN Bench test build look at it
    finish_flash(&key, &det, Some(&baseline), opts);
    match files::test_builds("clawntl/can-bench") {
        Ok(builds) => {
            for b in builds {
                let dir = opts.report.join("can-bench").join(b.tag.trim_start_matches("test-"));
                match files::fetch_can_bench(&b, &dir) {
                    Ok(exe) => screenshots(&mut report, &exe, &format!("{}-", b.tag.trim_start_matches("test-")), opts),
                    Err(e) => report.note(format!("CAN Bench {}: {e}", b.branch)),
                }
            }
        }
        Err(e) => report.note(format!("CAN Bench test builds: {e}")),
    }
    finish_report(&report, opts)
}

/// The hands-on tests, after all automatic ones: flash each firmware type of `set` again and
/// add the results to its test run.
fn hands_on(report: &mut Report, key: &str, det: &fwmatch::Detected, opts: &Opts, label: &str, set: &files::FwSet) {
    print!("\x07");
    println!("\n=== Hands-on tests ({label}) – your turn ===");
    for kind in &opts.kinds {
        let Some(file) = set.pick(kind, det) else { continue };
        let mut flash = Run::new(&format!("hands-on {kind}"), &file.name);
        if !flash_step(&mut flash, key, file, opts) {
            report.note(format!("Hands-on tests: flashing {kind} failed"));
            return;
        }
        let name = format!("{label} {kind}");
        if let Some(run) = report.runs.iter_mut().find(|r| r.label == name) {
            interactive(run, key, kind, opts);
        }
        let _ = report.save(&opts.report, "CANable hardware test (in progress)");
    }
}

/// Replugging and sleep: things only a person can do.
fn interactive(run: &mut Run, key: &str, kind: &str, opts: &Opts) {
    let ask = prompt(true);
    let (replug, sleep) = (opts.replug == Some(true), opts.sleep == Some(true));
    print!("\x07");
    println!("\n--- {kind} ---");
    for i in 1..=3 {
        if !replug {
            break;
        }
        println!("\n>>> Replug test {i} of 3: unplug the adapter now.");
        if adapter::wait_gone(key, Duration::from_secs(60)).is_none() {
            run.add(&format!("Replug {i}"), Status::Skip, "the adapter was not unplugged within 60 s");
            continue;
        }
        println!(">>> Unplugged. Plug it in again.");
        let back = adapter::wait_for(key, Duration::from_secs(60), |m| m.name() == kind);
        run.add(&format!("Replug {i}: found again"), if back.is_some() { Status::Pass } else { Status::Fail }, "");
    }
    if replug {
        std::thread::sleep(Duration::from_millis(1500));
        quick_check(run, key, kind, "after replugging");
    }
    if sleep {
        ask("Sleep test: put the computer to sleep (suspend), wake it after about 10 s, log in, then come back here.");
        let back = adapter::wait_for(key, Duration::from_secs(30), |m| m.name() == kind);
        run.add("After sleep: found again", if back.is_some() { Status::Pass } else { Status::Fail }, "");
        std::thread::sleep(Duration::from_millis(1500));
        quick_check(run, key, kind, "after sleep");
    }
    let blink = yes_no(if replug && sleep {
        "Did the LEDs blink 4 times each time the adapter was plugged in, and after waking up?"
    } else if replug {
        "Did the LEDs blink 4 times each time the adapter was plugged in?"
    } else {
        "Did the LEDs blink 4 times after waking up?"
    });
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
fn screenshots(report: &mut Report, cb: &std::path::Path, prefix: &str, opts: &Opts) {
    let _ = std::fs::create_dir_all(&opts.report);
    for (name, args) in [
        ("canbench-firmware.png", vec!["--firmware"]),
        ("canbench-terminal.png", vec!["--open"]),
        ("canbench-updates.png", vec!["--updates"]),
    ] {
        let name = format!("{prefix}{name}");
        let out = opts.report.join(&name);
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
