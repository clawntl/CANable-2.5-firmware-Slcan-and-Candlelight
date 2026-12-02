// SPDX-License-Identifier: AGPL-3.0-or-later
//! Tests of the Candlelight firmware, run on one adapter in internal loopback mode
//! (frames are sent and received by the adapter itself, nothing goes to the bus).

use crate::adapter::{self, Mode};
use crate::report::{Run, Status};
use crate::Opts;
use canable25::can::{CanFrame, HostFilter};
use canable25::{boards, candle, timing};
use nusb::transfer::{Buffer, ControlIn, ControlType, Recipient};
use nusb::{Interface, MaybeFuture};
use std::time::{Duration, Instant};

const MS_OS_VENDOR_CODE: u8 = 0x20;

pub fn suite(run: &mut Run, key: &str, opts: &Opts) {
    let Some(m @ Mode::Candle(_)) = adapter::find(key) else {
        run.add("Adapter found as Candlelight", Status::Fail, "not connected or not running Candlelight");
        return;
    };
    let Mode::Candle(d) = &m else { unreachable!() };

    for (k, v) in adapter::usb_fingerprint(&m) {
        run.add(&format!("USB: {k}"), Status::Info, v);
    }
    match d.manufacturer_string() {
        Some(s) if !s.to_lowercase().contains("elm") => run.add("USB manufacturer is the adapter maker", Status::Pass, s),
        other => run.add("USB manufacturer is the adapter maker", Status::Warn, other.unwrap_or("(none)")),
    }

    let dev = match adapter::open(d) {
        Ok(d) => d,
        Err(e) => return run.add("Open USB device", Status::Fail, e),
    };
    let intf = match dev.detach_and_claim_interface(0).wait() {
        Ok(i) => i,
        Err(e) => return run.add("Claim interface 0", Status::Fail, format!("{e} (close CAN Bench and other programs)")),
    };

    // ---- Windows driver installation: Microsoft OS descriptors
    ms_os_descriptors(run, &dev, &intf, d);

    // ---- board information
    let info = match candle::read_info(&intf, 0) {
        Ok(i) => i,
        Err(e) => return run.add("Read board information", Status::Fail, e),
    };
    for l in candle::info_lines(&info, 0) {
        println!("      {l}");
    }
    run.add("Firmware version", Status::Info, candle::bcd(info.sw_version));
    run.add("Board / processor", Status::Info, format!("{} / {} ({} channel(s), CAN FD: {})", info.board, info.mcu, info.channels, info.fd()));
    run.add("Extended CANable 2.5 protocol", if info.extended() { Status::Pass } else { Status::Fail }, "");
    let caps = boards::caps_of(&info.board);
    if let Some(c) = caps {
        let ok = c.can_fd == info.fd() && c.channels == info.channels;
        run.add("Board table matches the firmware", if ok { Status::Pass } else { Status::Warn }, format!("table: CAN FD {}, {} channel(s)", c.can_fd, c.channels));
    }

    // ---- simple requests
    let r = candle::identify(&intf, 0, true);
    if run.result("Identify (LEDs blink)", &r, "LEDs blinking for 2 s") {
        std::thread::sleep(Duration::from_secs(2));
        let _ = candle::identify(&intf, 0, false);
    }
    // invalid requests must fail the same way as before (stall + feedback code)
    let bad_channel = candle::ctrl_in(&intf, candle::REQ_GET_CAPS, 9, 40);
    run.add("Invalid channel is refused", if bad_channel.is_err() { Status::Pass } else { Status::Fail }, bad_channel.err().unwrap_or_else(|| "accepted".into()));
    let bad_mode = candle::set_mode(&intf, 0, 7, candle::F_EXTENDED);
    run.add("Invalid mode is reported", Status::Info, match bad_mode {
        Ok(()) => last_error(&intf),
        Err(e) => e,
    });
    let _ = candle::set_mode(&intf, 0, 0, candle::F_EXTENDED);

    // ---- frames in loopback
    let mut intf = intf;
    let nominal = (500_000, 87.5);
    intf = loopback(run, intf, &info, &Test { name: "Classic frames, 500 kbit/s", nominal, data: None, len: 8, count: opts.frames, seconds: 0.0, filter: None });
    intf = loopback(run, intf, &info, &Test { name: "Classic frames, 29-bit IDs, 0–8 bytes", nominal: (1_000_000, 75.0), data: None, len: 99, count: opts.frames, seconds: 0.0, filter: None });
    if info.fd() {
        intf = loopback(run, intf, &info, &Test { name: "CAN FD 64 bytes + BRS 2 Mbit/s", nominal, data: Some((2_000_000, 75.0)), len: 64, count: opts.frames, seconds: 0.0, filter: None });
    }
    intf = loopback(run, intf, &info, &Test {
        name: "Host filter (only ID 123 passes)",
        nominal,
        data: None,
        len: 8,
        count: 100,
        seconds: 0.0,
        filter: Some(HostFilter { id: 0x123, mask: 0x7FF, ext: false }),
    });

    // ---- throughput: as many frames as the adapter takes, for a few seconds each
    intf = loopback(run, intf, &info, &Test { name: "Throughput classic 8 bytes, 1 Mbit/s", nominal: (1_000_000, 75.0), data: None, len: 8, count: 0, seconds: opts.seconds, filter: None });
    if info.fd() {
        let max = caps.map(|c| c.max_bitrate).unwrap_or(5_000_000).min(5_000_000);
        let name = format!("Throughput CAN FD 64 bytes, 1 M / {} Mbit/s", max / 1_000_000);
        intf = loopback(run, intf, &info, &Test { name: &name, nominal: (1_000_000, 75.0), data: Some((max, 75.0)), len: 64, count: 0, seconds: opts.seconds, filter: None });
    }

    // release the interface and hand the adapter back to the operating system's driver (Linux: gs_usb)
    drop(intf);
    std::thread::sleep(Duration::from_millis(200));
    let _ = dev.attach_kernel_driver(0);
}

fn last_error(intf: &Interface) -> String {
    match candle::ctrl_in(intf, candle::REQ_GET_LAST_ERROR, 0, 1) {
        Ok(v) => match v.first() {
            Some(&c) if c > 2 => candle::feedback_text(c),
            Some(_) => "accepted, no error".into(),
            None => "no answer".into(),
        },
        Err(e) => e,
    }
}

fn ms_os_descriptors(run: &mut Run, dev: &nusb::Device, intf: &Interface, d: &nusb::DeviceInfo) {
    if let Some(idx) = std::num::NonZeroU8::new(0xEE) {
        match dev.get_string_descriptor(idx, 0, Duration::from_secs(1)).wait() {
            Ok(s) => run.add("MS OS string descriptor (0xEE)", if s.starts_with("MSFT100") { Status::Pass } else { Status::Fail }, format!("{:?}", s)),
            Err(e) => run.add("MS OS string descriptor (0xEE)", Status::Skip, format!("not readable on this system: {e}")),
        }
    }
    // Asked as device requests: Windows' WinUSB rewrites wIndex of interface requests.
    let get = |value: u16, index: u16| {
        intf.control_in(
            ControlIn { control_type: ControlType::Vendor, recipient: Recipient::Device, request: MS_OS_VENDOR_CODE, value, index, length: 255 },
            Duration::from_secs(1),
        )
        .wait()
    };
    match get(0, 4) {
        Ok(b) => {
            let winusb = b.windows(6).filter(|w| w == b"WINUSB").count();
            let n = d.interfaces().count();
            run.add("MS OS compatible ID (WinUSB) for every interface", if winusb == n { Status::Pass } else { Status::Fail }, format!("{winusb} of {n}"));
            run.add("MS OS feature descriptor bytes", Status::Info, adapter::hex(&b));
        }
        Err(e) => run.add("MS OS compatible ID (WinUSB) for every interface", Status::Fail, e.to_string()),
    }
    for i in d.interfaces() {
        let n = i.interface_number();
        let want = if n == candle::DFU_INTERFACE { "{c25b4308" } else { "{c15b4308" };
        match get(n as u16, 5) {
            Ok(b) => {
                let text: String = b.chunks(2).map(|c| c[0] as char).filter(|c| c.is_ascii_graphic()).collect();
                run.add(&format!("MS OS interface GUID, interface {n}"), if text.contains(want) { Status::Pass } else { Status::Fail }, text.split("DeviceInterfaceGUIDs").last().unwrap_or("").to_string());
            }
            Err(e) => run.add(&format!("MS OS interface GUID, interface {n}"), Status::Fail, e.to_string()),
        }
    }
}

struct Test<'a> {
    name: &'a str,
    nominal: (u32, f64),
    data: Option<(u32, f64)>,
    /// payload length; 99 = cycle through 0..=8 bytes with 29-bit IDs
    len: usize,
    /// number of frames (count mode), or 0 for a timed throughput run
    count: usize,
    seconds: f64,
    filter: Option<HostFilter>,
}

fn frame_for(t: &Test, seq: u32) -> CanFrame {
    let (len, ext) = if t.len == 99 { ((seq % 9) as usize, true) } else { (t.len, false) };
    let mut data: Vec<u8> = (0..len).map(|i| (seq as u8).wrapping_mul(7).wrapping_add(i as u8)).collect();
    for (i, b) in seq.to_le_bytes().iter().enumerate().take(len.min(4)) {
        data[i] = *b;
    }
    let id = match (&t.filter, ext) {
        (Some(_), _) => if seq.is_multiple_of(2) { 0x123 } else { 0x456 },
        (None, true) => 0x18DA_0000 | (seq & 0xFFFF),
        (None, false) => 0x100 + (seq & 0x3FF),
    };
    CanFrame { id, ext, rtr: false, fd: t.data.is_some(), brs: t.data.is_some(), esi: false, data }
}

/// Opens the endpoints. Right after the previous test they can still be busy for a moment: on Windows a
/// cancelled transfer ends in the background and keeps its endpoint in use until then.
fn open_channel(intf: &Interface) -> Result<candle::Candle, String> {
    let start = Instant::now();
    loop {
        match candle::Candle::open(intf.clone(), 0) {
            Err(e) if e.contains("already in use") && start.elapsed() < Duration::from_secs(2) => std::thread::sleep(Duration::from_millis(10)),
            r => return r,
        }
    }
}

/// Cancels the transfers still in flight and waits until they have ended, so that the next test can open the endpoints.
fn release_endpoints(c: &mut candle::Candle) {
    c.ep_in.cancel_all();
    c.ep_out.cancel_all();
    let end = Instant::now() + Duration::from_secs(2);
    while c.ep_in.pending() > 0 && Instant::now() < end {
        let _ = c.ep_in.wait_next_complete(Duration::from_millis(100));
    }
    while c.ep_out.pending() > 0 && Instant::now() < end {
        let _ = c.ep_out.wait_next_complete(Duration::from_millis(100));
    }
}

/// Opens the channel in internal loopback mode, sends the frames, checks what comes back.
fn loopback(run: &mut Run, intf: Interface, info: &candle::CandleInfo, t: &Test) -> Interface {
    let ln = info.nominal.unwrap_or(timing::Limits::nominal_g4());
    let ld = info.data.unwrap_or(timing::Limits::data_g4());
    let setup = (|| -> Result<(), String> {
        candle::set_mode(&intf, 0, 0, candle::F_EXTENDED)?;
        match t.data {
            None => {
                let (n, _) = timing::calc(info.fclk, t.nominal.0, t.nominal.1, &ln)?;
                candle::set_timing(&intf, 0, false, &n)?;
            }
            Some(d) => {
                let (n, dt, _) = timing::calc_fd(info.fclk, t.nominal, d, &ln, &ld)?;
                candle::set_timing(&intf, 0, false, &n)?;
                candle::set_timing(&intf, 0, true, &dt)?;
            }
        }
        if let Some(f) = &t.filter {
            candle::add_filter(&intf, 0, f)?;
        }
        if t.count == 0 {
            candle::ctrl_out(&intf, candle::REQ_SET_BUSLOAD, 0, &[10])?; // busload report every second
        }
        let mut flags = candle::F_EXTENDED | candle::F_LISTEN_ONLY | candle::F_LOOPBACK;
        for f in [candle::F_BLOBS, candle::F_ERROR_REPORTS] {
            flags |= info.feature & f;
        }
        if t.data.is_some() {
            flags |= candle::F_CAN_FD;
        }
        candle::set_mode(&intf, 0, 1, flags)
    })();
    if let Err(e) = setup {
        run.add(t.name, Status::Fail, format!("opening the channel: {e}"));
        let _ = candle::set_mode(&intf, 0, 0, candle::F_EXTENDED);
        return intf;
    }
    let mut c = match open_channel(&intf) {
        Ok(c) => c,
        Err(e) => {
            run.add(t.name, Status::Fail, e);
            let _ = candle::set_mode(&intf, 0, 0, candle::F_EXTENDED);
            return intf;
        }
    };

    let mut sent: u32 = 0;
    let mut marker: u8 = 0;
    let mut echoed: u8 = 0;
    let (mut echoes, mut received, mut bad_data, mut wrong_id, mut errors, mut busload) = (0u32, 0u32, 0u32, 0u32, Vec::<String>::new(), 0u8);
    let mut expect_rx: u32 = 0; // next sequence number expected back
    let mut skipped: u32 = 0; // frames missing between received ones
    let mut profile: [String; 3] = Default::default(); // firmware profiling, see Firmware/profile.c
    let mut usb_bytes: u64 = 0;
    let start = Instant::now();
    let mut done_sending = None;
    let timeout = if t.count > 0 { Duration::from_secs(10 + t.count as u64 / 500) } else { Duration::from_secs_f64(t.seconds + 5.0) };

    loop {
        let sending = if t.count > 0 { (sent as usize) < t.count } else { start.elapsed().as_secs_f64() < t.seconds };
        if !sending && done_sending.is_none() {
            done_sending = Some(Instant::now());
        }
        // keep up to 4 USB transfers in flight, never more frames than the firmware's queue takes
        while sending && c.ep_out.pending() < 4 && candle::free_tx_slots(marker, echoed) > 0 {
            if t.count > 0 && sent as usize >= t.count {
                break;
            }
            marker = if marker == 255 { 1 } else { marker + 1 };
            let bytes = candle::tx_bytes(&frame_for(t, sent), marker);
            usb_bytes += bytes.len() as u64;
            let mut b = Buffer::new(bytes.len());
            b.extend_from_slice(&bytes);
            c.ep_out.submit(b);
            sent += 1;
        }
        // (nusb panics when asked for a completion while nothing is in flight)
        while c.ep_out.pending() > 0 {
            let Some(done) = c.ep_out.wait_next_complete(Duration::ZERO) else { break };
            if let Err(e) = done.status {
                errors.push(format!("USB write: {e}"));
            }
        }
        match c.poll(Duration::from_millis(2)) {
            Ok(Some(buf)) => {
                usb_bytes += buf.len() as u64;
                for msg in candle::parse_in(&buf) {
                    match msg {
                        candle::InMsg::Echo(m) => {
                            echoed = m;
                            echoes += 1;
                        }
                        candle::InMsg::Rx(f) => {
                            received += 1;
                            if t.filter.is_some() {
                                if f.id != 0x123 {
                                    wrong_id += 1;
                                }
                                continue;
                            }
                            // in order? otherwise a frame in between was lost (look up to 64 ahead) or the data is wrong
                            let same = |w: CanFrame| f.id == w.id && f.data == w.data && f.ext == w.ext;
                            if same(frame_for(t, expect_rx)) {
                                expect_rx += 1;
                            } else if let Some(k) = (1..=64u32).find(|&k| same(frame_for(t, expect_rx + k))) {
                                skipped += k;
                                expect_rx += k + 1;
                            } else {
                                bad_data += 1;
                                expect_rx += 1;
                            }
                        }
                        candle::InMsg::Error { err_id, data } => {
                            let (txt, lvl) = candle::error_text(err_id, &data);
                            if lvl >= 2 || data[5] != 0 {
                                errors.push(txt);
                            }
                        }
                        candle::InMsg::Busload(p) => busload = busload.max(p),
                        // firmware profiling readings: keep the last set taken while sending
                        candle::InMsg::Text(t) if crate::report::profile_slot(&t).is_some() && done_sending.is_none() => {
                            let slot = crate::report::profile_slot(&t).unwrap();
                            profile[slot] = t;
                        }
                        candle::InMsg::Text(_) => {}
                    }
                }
            }
            Ok(None) => {}
            Err(e) => {
                errors.push(e);
                break;
            }
        }
        let all_back = echoes >= sent && (t.filter.is_some() || received >= sent || received == 0);
        if let Some(ds) = done_sending {
            if (all_back && ds.elapsed() > Duration::from_millis(200)) || ds.elapsed() > Duration::from_secs(3) {
                break;
            }
        }
        if start.elapsed() > timeout {
            errors.push("timed out".into());
            break;
        }
    }
    let secs = done_sending.map(|d| d.duration_since(start)).unwrap_or(start.elapsed()).as_secs_f64().max(0.001);
    let _ = candle::set_mode(&c.intf, 0, 0, candle::F_EXTENDED);
    release_endpoints(&mut c);

    errors.dedup();
    let lost_echo = sent.saturating_sub(echoes);
    let expected_rx = if t.filter.is_some() { sent.div_ceil(2) } else { sent };
    let lost_rx = expected_rx.saturating_sub(received);
    let detail = format!(
        "sent {sent}, echoes {echoes}, received {received}{}{}{}{}",
        if skipped > 0 { format!(", {skipped} lost in between") } else { String::new() },
        if bad_data > 0 { format!(", {bad_data} with wrong data") } else { String::new() },
        if wrong_id > 0 { format!(", {wrong_id} that the filter should have blocked") } else { String::new() },
        if errors.is_empty() { String::new() } else { format!(", errors: {}", errors.join("; ")) }
    );
    let ok = lost_echo == 0 && lost_rx == 0 && skipped == 0 && bad_data == 0 && wrong_id == 0 && errors.is_empty();
    let status = if ok {
        Status::Pass
    } else if received == 0 && echoes == sent && t.filter.is_none() {
        Status::Warn // loopback delivers no frames back on this firmware
    } else {
        Status::Fail
    };
    if t.count > 0 {
        run.add(t.name, status, detail);
    } else {
        run.metric(t.name, status, sent as f64 / secs, "frames/s", false, detail);
        run.metric(&format!("{} – USB data", t.name), Status::Info, usb_bytes as f64 / secs / 1024.0, "KB/s", false, "");
        let lines: Vec<String> = profile.iter().filter(|l| !l.is_empty()).cloned().collect();
        run.profile(t.name, &lines);
        if busload > 0 {
            run.metric(&format!("{} – busload report", t.name), Status::Info, busload as f64, "%", false, "");
        }
    }
    c.intf
}

/// Linux only: the kernel's gs_usb driver (SocketCAN), with can-utils. Needs sudo for `ip link`.
pub fn socketcan(run: &mut Run, key: &str) {
    use std::process::Command;
    let have = |p: &str| Command::new("sh").args(["-c", &format!("command -v {p}")]).output().map(|o| o.status.success()).unwrap_or(false);
    if !cfg!(target_os = "linux") {
        return;
    }
    if !(have("ip") && have("candump") && have("cangen")) {
        return run.add("SocketCAN (gs_usb)", Status::Skip, "install can-utils (candump, cangen) to run this test – Arch / CachyOS: paru -S can-utils (AUR), Debian / Ubuntu: sudo apt install can-utils");
    }
    // find the canX interface of this adapter: /sys/class/net/canX/device/../serial
    std::thread::sleep(Duration::from_secs(2));
    let mut ifname = None;
    if let Ok(rd) = std::fs::read_dir("/sys/class/net") {
        for e in rd.flatten() {
            let serial = std::fs::read_to_string(e.path().join("device/../serial")).unwrap_or_default();
            if canable25::fwmatch::adapter_key(serial.trim()).as_deref() == Some(key) {
                ifname = Some(e.file_name().to_string_lossy().to_string());
            }
        }
    }
    let Some(can) = ifname else {
        return run.add("SocketCAN (gs_usb)", Status::Skip, "no canX interface for this adapter (is the gs_usb module loaded?)");
    };
    println!("      SocketCAN test on {can} (sudo may ask for your password)");
    let sh = |c: &str| Command::new("sh").args(["-c", c]).output();
    let _ = sh(&format!("sudo ip link set {can} down"));
    let up = sh(&format!("sudo ip link set {can} up type can bitrate 500000 loopback on"));
    if !up.as_ref().map(|o| o.status.success()).unwrap_or(false) {
        let err = up.map(|o| String::from_utf8_lossy(&o.stderr).to_string()).unwrap_or_else(|e| e.to_string());
        return run.add("SocketCAN (gs_usb)", Status::Fail, format!("ip link up failed: {err}"));
    }
    let n = 1000;
    let dump = Command::new("candump").args(["-n", &n.to_string(), "-T", "8000", &can]).stdout(std::process::Stdio::piped()).spawn();
    std::thread::sleep(Duration::from_millis(300));
    let t0 = Instant::now();
    // -g 2: a 2 ms gap, so the kernel queue never fills (with -g 0 cangen stops at "No buffer space")
    let _ = sh(&format!("cangen {can} -n {n} -g 2 -I 123 -L 8 -D i"));
    let got = dump.and_then(|c| c.wait_with_output()).map(|o| String::from_utf8_lossy(&o.stdout).lines().count()).unwrap_or(0);
    let secs = t0.elapsed().as_secs_f64();
    let _ = sh(&format!("sudo ip link set {can} down"));
    run.add(
        &format!("SocketCAN: {n} frames through {can} in loopback"),
        if got == n { Status::Pass } else { Status::Fail },
        format!("{got} of {n} received in {secs:.1} s"),
    );
}
