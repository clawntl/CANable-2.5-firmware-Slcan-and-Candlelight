// SPDX-License-Identifier: AGPL-3.0-or-later
//! Tests of the Slcan firmware over its serial port, in internal loopback mode.

use crate::adapter::{self, Mode};
use crate::report::{Run, Status};
use crate::Opts;
use canable25::can::CanFrame;
use canable25::{boards, slcan, timing};
use std::time::{Duration, Instant};

pub fn suite(run: &mut Run, key: &str, opts: &Opts) {
    let Some(m @ Mode::Slcan { .. }) = adapter::find(key) else {
        run.add("Adapter found as Slcan", Status::Fail, "not connected or not running Slcan");
        return;
    };
    for (k, v) in adapter::usb_fingerprint(&m) {
        run.add(&format!("USB: {k}"), Status::Info, v);
    }
    let Mode::Slcan { port, .. } = &m else { unreachable!() };

    let mut s = match slcan::Slcan::open(port) {
        Ok(s) => s,
        Err(e) => return run.add("Open serial port", Status::Fail, e),
    };
    let info = match s.init() {
        Ok(i) => i,
        Err(e) => return run.add("Version (V) and feedback mode", Status::Fail, e),
    };
    run.add("Version (V) and feedback mode", Status::Pass, info.raw.replace('\t', "  "));
    run.add("Firmware version", Status::Info, format!("{:06X}, Slcan version {}", info.firmware, info.slcan_ver));
    run.add("Board / processor", Status::Info, format!("{} / {} ({} channel(s))", info.board, info.mcu, info.channels));
    if !info.extended {
        return run.add("CANable 2.5 Slcan", Status::Fail, "legacy firmware: the remaining tests need the CANable 2.5 commands");
    }
    let fd = boards::caps_of(&info.board).map(|c| c.can_fd).unwrap_or(true);

    let mut other = Vec::new();
    let r = s.command("MI", &mut other);
    if run.result("Identify (MI)", &r, "LEDs blinking for 2 s") {
        std::thread::sleep(Duration::from_secs(2));
        let _ = s.command("Mi", &mut other);
    }
    let bad = s.command("Q", &mut other);
    run.add("Invalid command is refused", if bad.is_err() { Status::Pass } else { Status::Fail }, bad.err().unwrap_or_else(|| "accepted".into()));
    let boot0 = s.command("*Boot0:?", &mut other);
    run.add("Pin BOOT0 (*Boot0:?)", if boot0.is_ok() { Status::Info } else { Status::Warn }, boot0.unwrap_or_else(|e| e));

    let clock = info.clock_mhz.max(1) * 1_000_000;
    let ln = info.nominal.unwrap_or(timing::Limits::nominal_g4());
    let ld = info.data.unwrap_or(timing::Limits::data_g4());
    // (name, nominal, data, payload length, frames (0 = timed), seconds)
    type Case = (&'static str, (u32, f64), Option<(u32, f64)>, usize, usize, f64);
    let tests: Vec<Case> = {
        let mut v = vec![
            ("Classic frames, 500 kbit/s", (500_000, 87.5), None, 8, opts.frames, 0.0),
            ("Classic frames, 29-bit IDs, 0–8 bytes", (1_000_000, 75.0), None, 99, opts.frames, 0.0),
        ];
        if fd {
            v.push(("CAN FD 64 bytes + BRS 2 Mbit/s", (500_000, 87.5), Some((2_000_000, 75.0)), 64, opts.frames, 0.0));
        }
        v.push(("Throughput classic 8 bytes, 1 Mbit/s", (1_000_000, 75.0), None, 8, 0, opts.seconds));
        if fd {
            v.push(("Throughput CAN FD 64 bytes, 1 M / 2 Mbit/s", (1_000_000, 75.0), Some((2_000_000, 75.0)), 64, 0, opts.seconds));
        }
        v
    };
    for (name, nominal, data, len, count, secs) in tests {
        loopback(run, &mut s, clock, &ln, &ld, name, nominal, data, len, count, secs);
    }
    let _ = s.send_raw("C\r");
}

fn frame_for(len: usize, fd: bool, seq: u32) -> CanFrame {
    let (len, ext) = if len == 99 { ((seq % 9) as usize, true) } else { (len, false) };
    let mut data: Vec<u8> = (0..len).map(|i| (seq as u8).wrapping_mul(7).wrapping_add(i as u8)).collect();
    for (i, b) in seq.to_le_bytes().iter().enumerate().take(len.min(4)) {
        data[i] = *b;
    }
    let id = if ext { 0x18DA_0000 | (seq & 0xFFFF) } else { 0x100 + (seq & 0x3FF) };
    CanFrame { id, ext, rtr: false, fd, brs: fd, esi: false, data }
}

#[allow(clippy::too_many_arguments)]
fn loopback(
    run: &mut Run,
    s: &mut slcan::Slcan,
    clock: u32,
    ln: &timing::Limits,
    ld: &timing::Limits,
    name: &str,
    nominal: (u32, f64),
    data: Option<(u32, f64)>,
    len: usize,
    count: usize,
    seconds: f64,
) {
    let mut other = Vec::new();
    let setup = (|| -> Result<(), String> {
        let _ = s.send_raw("C\r");
        std::thread::sleep(Duration::from_millis(50));
        let _ = s.pump();
        s.pending.clear();
        // the same open sequence as CAN Bench: error reports, feedback, auto retransmit, echo markers
        s.command("MDEFAMS", &mut other)?;
        match data {
            None => {
                let (n, _) = timing::calc(clock, nominal.0, nominal.1, ln)?;
                s.command(&format!("s{},{},{},{}", n.brp, n.seg1, n.seg2, n.sjw), &mut other)?;
            }
            Some(d) => {
                let (n, dt, _) = timing::calc_fd(clock, nominal, d, ln, ld)?;
                s.command(&format!("s{},{},{},{}", n.brp, n.seg1, n.seg2, n.sjw), &mut other)?;
                s.command(&format!("y{},{},{},{}", dt.brp, dt.seg1, dt.seg2, dt.sjw), &mut other)?;
            }
        }
        if count == 0 {
            s.command("L10", &mut other)?;
        }
        s.command("OI", &mut other).map(|_| ())
    })();
    if let Err(e) = setup {
        run.add(name, Status::Fail, format!("opening the channel: {e}"));
        return;
    }

    let fd = data.is_some();
    let (mut sent, mut echoes, mut received, mut bad_data, mut busload) = (0u32, 0u32, 0u32, 0u32, 0u32);
    let mut errors: Vec<String> = Vec::new();
    let mut expect_rx = 0u32;
    let mut skipped = 0u32; // frames missing between received ones
    let mut profile: [String; 2] = Default::default(); // firmware profiling, see Firmware/profile.c
    let mut marker: u8 = 0;
    let mut bytes: u64 = 0;
    let start = Instant::now();
    let mut done_sending = None;
    let timeout = if count > 0 { Duration::from_secs(15 + count as u64 / 200) } else { Duration::from_secs_f64(seconds + 6.0) };
    loop {
        let sending = if count > 0 { (sent as usize) < count } else { start.elapsed().as_secs_f64() < seconds };
        if !sending && done_sending.is_none() {
            done_sending = Some(Instant::now());
        }
        // at most 32 frames on their way (marker - echoed), then wait for echoes
        let mut batch = String::new();
        while sending && sent.wrapping_sub(echoes) < 32 && batch.len() < 1500 {
            if count > 0 && sent as usize >= count {
                break;
            }
            marker = if marker == 255 { 1 } else { marker + 1 };
            batch += &slcan::frame_cmd(&frame_for(len, fd, sent), Some(marker));
            batch.push('\r');
            sent += 1;
        }
        if !batch.is_empty() {
            bytes += batch.len() as u64;
            if let Err(e) = s.send_raw(&batch) {
                errors.push(e);
                break;
            }
        }
        if let Err(e) = s.pump() {
            errors.push(e);
            break;
        }
        for l in s.pending.drain(..).collect::<Vec<_>>() {
            bytes += l.len() as u64 + 1;
            let t = l.trim_start_matches(['&', '$']);
            if t == "#" || t.is_empty() {
                continue;
            }
            if let Some(f) = slcan::parse_frame(t) {
                received += 1;
                // in order? otherwise a frame in between was lost (look up to 64 ahead) or the data is wrong
                let same = |w: CanFrame| f.id == w.id && f.data == w.data && f.ext == w.ext;
                if same(frame_for(len, fd, expect_rx)) {
                    expect_rx += 1;
                } else if let Some(k) = (1..=64u32).find(|&k| same(frame_for(len, fd, expect_rx + k))) {
                    skipped += k;
                    expect_rx += k + 1;
                } else {
                    bad_data += 1;
                    expect_rx += 1;
                }
            } else if t.starts_with('M') && t.len() <= 3 {
                echoes += 1;
            } else if let Some(rest) = t.strip_prefix('L') {
                busload = busload.max(rest.parse().unwrap_or(0));
            } else if let Some(rest) = t.strip_prefix('E') {
                let (txt, lvl) = slcan::error_text(rest);
                if lvl >= 2 {
                    errors.push(txt);
                }
            } else if let Some(text) = t.strip_prefix('>') {
                // firmware profiling readings: keep the last pair taken while sending
                if (text.starts_with("P1 ") || text.starts_with("P2 ")) && done_sending.is_none() {
                    profile[if text.starts_with("P1 ") { 0 } else { 1 }] = text.to_string();
                }
            } else if t.starts_with('#') {
                errors.push(format!("feedback {t}"));
            }
        }
        if let Some(ds) = done_sending {
            if (echoes >= sent && (received >= sent || received == 0) && ds.elapsed() > Duration::from_millis(200)) || ds.elapsed() > Duration::from_secs(3) {
                break;
            }
        }
        if start.elapsed() > timeout {
            errors.push("timed out".into());
            break;
        }
    }
    let secs = done_sending.map(|d| d.duration_since(start)).unwrap_or(start.elapsed()).as_secs_f64().max(0.001);
    let _ = s.send_raw("C\r");
    std::thread::sleep(Duration::from_millis(50));
    let _ = s.pump();
    s.pending.clear();

    errors.dedup();
    let ok = echoes >= sent && received >= sent && skipped == 0 && bad_data == 0 && errors.is_empty();
    let status = if ok {
        Status::Pass
    } else if received == 0 && echoes >= sent {
        Status::Warn
    } else {
        Status::Fail
    };
    let detail = format!(
        "sent {sent}, echoes {echoes}, received {received}{}{}{}",
        if skipped > 0 { format!(", {skipped} lost in between") } else { String::new() },
        if bad_data > 0 { format!(", {bad_data} with wrong data") } else { String::new() },
        if errors.is_empty() { String::new() } else { format!(", errors: {}", errors.join("; ")) }
    );
    if count > 0 {
        run.add(name, status, detail);
    } else {
        run.metric(name, status, sent as f64 / secs, "frames/s", false, detail);
        run.metric(&format!("{name} – serial data"), Status::Info, bytes as f64 / secs / 1024.0, "KB/s", false, "");
        let lines: Vec<String> = profile.iter().filter(|l| !l.is_empty()).cloned().collect();
        run.profile(name, &lines);
        if busload > 0 {
            run.metric(&format!("{name} – busload report"), Status::Info, busload as f64, "%", false, "");
        }
    }
}
