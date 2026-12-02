// SPDX-License-Identifier: AGPL-3.0-or-later
//! Finding the adapter under test in any of its modes, switching to DFU mode and flashing.
//!
//! The adapter is followed by the first 12 hex digits of its USB serial number, which the
//! Candlelight firmware, the Slcan firmware and the STM32 bootloader all derive from the
//! processor's unique ID (see canable25::fwmatch::adapter_key).

use canable25::{candle, dfu, dfufile, fwmatch, slcan};
use nusb::MaybeFuture;
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub enum Mode {
    Candle(nusb::DeviceInfo),
    Slcan { port: String, product: String, serial: String },
    Boot(nusb::DeviceInfo),
}

impl Mode {
    pub fn name(&self) -> &'static str {
        match self {
            Mode::Candle(_) => "Candlelight",
            Mode::Slcan { .. } => "Slcan",
            Mode::Boot(_) => "DFU",
        }
    }
}

/// Every CANable-like device present: (key, mode).
pub fn scan() -> Vec<(String, Mode)> {
    let mut out = Vec::new();
    if let Ok(list) = nusb::list_devices().wait() {
        for d in list {
            let vp = (d.vendor_id(), d.product_id());
            let key = fwmatch::adapter_key(d.serial_number().unwrap_or("")).unwrap_or_else(|| d.serial_number().unwrap_or("?").to_string());
            if candle::IDS.contains(&vp) {
                out.push((key, Mode::Candle(d)));
            } else if vp == (dfu::VID, dfu::PID) {
                out.push((key, Mode::Boot(d)));
            }
        }
    }
    if let Ok(ports) = serialport::available_ports() {
        for p in ports {
            if cfg!(target_os = "macos") && p.port_name.starts_with("/dev/tty.") {
                continue;
            }
            if let serialport::SerialPortType::UsbPort(u) = &p.port_type {
                if slcan::IDS.contains(&(u.vid, u.pid)) {
                    let serial = u.serial_number.clone().unwrap_or_default();
                    let key = fwmatch::adapter_key(&serial).unwrap_or_else(|| serial.clone());
                    out.push((key, Mode::Slcan { port: p.port_name.clone(), product: u.product.clone().unwrap_or_default(), serial }));
                }
            }
        }
    }
    out
}

pub fn find(key: &str) -> Option<Mode> {
    scan().into_iter().find(|(k, _)| k == key).map(|(_, m)| m)
}

/// Waits until the adapter shows up in a mode accepted by `want`; returns the mode and the time it took.
pub fn wait_for(key: &str, timeout: Duration, want: impl Fn(&Mode) -> bool) -> Option<(Mode, Duration)> {
    let start = Instant::now();
    while start.elapsed() < timeout {
        if let Some(m) = find(key) {
            if want(&m) {
                return Some((m, start.elapsed()));
            }
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    None
}

pub fn wait_gone(key: &str, timeout: Duration) -> Option<Duration> {
    let start = Instant::now();
    while start.elapsed() < timeout {
        if find(key).is_none() {
            return Some(start.elapsed());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    None
}

pub fn open(d: &nusb::DeviceInfo) -> Result<nusb::Device, String> {
    d.open().wait().map_err(|e| {
        let s = e.to_string();
        let hint = if cfg!(target_os = "linux") && (s.contains("ermission") || s.contains("13")) {
            " Install CAN Bench's udev rule (60-can-bench.rules) or run with sudo."
        } else {
            ""
        };
        format!("Cannot open the USB device: {s}.{hint}")
    })
}

/// What a Candlelight or Slcan firmware says about the board, for choosing firmware files.
pub fn detect(m: &Mode) -> Result<fwmatch::Detected, String> {
    match m {
        Mode::Candle(d) => {
            let dev = open(d)?;
            let intf = dev.detach_and_claim_interface(0).wait().map_err(|e| format!("Cannot claim the adapter (close other programs using it): {e}"))?;
            let info = candle::read_info(&intf, 0)?;
            if !info.extended() {
                return Err("The adapter has a firmware without board information; pass --board and --mcu.".into());
            }
            Ok(fwmatch::Detected { kind: "Candlelight".into(), board: info.board, mcu: info.mcu })
        }
        Mode::Slcan { port, .. } => {
            let mut s = slcan::Slcan::open(port)?;
            let info = s.init()?;
            if !info.extended {
                return Err("The adapter has a firmware without board information; pass --board and --mcu.".into());
            }
            Ok(fwmatch::Detected { kind: "Slcan".into(), board: info.board, mcu: info.mcu })
        }
        Mode::Boot(_) => Err("The adapter is in DFU mode, which cannot tell its board; pass --board and --mcu.".into()),
    }
}

/// Asks the firmware to start the bootloader and waits for it. Returns the time until it appeared.
pub fn enter_dfu(key: &str, prompt: &dyn Fn(&str)) -> Result<Duration, String> {
    let m = find(key).ok_or("The adapter is not connected")?;
    let start = Instant::now();
    match &m {
        Mode::Boot(_) => return Ok(Duration::ZERO),
        Mode::Candle(d) => {
            let dev = open(d)?;
            let intf = dev
                .detach_and_claim_interface(candle::DFU_INTERFACE)
                .wait()
                .map_err(|e| format!("Cannot claim the DFU interface: {e}"))?;
            let ok = candle::enter_dfu(&intf)?;
            drop(intf);
            drop(dev);
            if !ok {
                prompt("Pin BOOT0 is disabled: unplug the adapter and plug it in again now.");
            }
        }
        Mode::Slcan { port, .. } => {
            let mut s = slcan::Slcan::open(port)?;
            let info = s.init()?;
            if !info.extended {
                return Err("Legacy Slcan firmware cannot enter DFU mode by command; use the BOOT button.".into());
            }
            let mut o = Vec::new();
            if let Err(e) = s.command("*DFU", &mut o) {
                if e.contains("reconnect") {
                    prompt("Pin BOOT0 is disabled: unplug the adapter and plug it in again now.");
                } else {
                    return Err(e);
                }
            }
        }
    }
    match wait_for(key, Duration::from_secs(20), |m| matches!(m, Mode::Boot(_))) {
        Some(_) => Ok(start.elapsed()),
        None => Err("The adapter did not appear in DFU mode. On Windows the bootloader needs the WinUSB driver once (Zadig).".into()),
    }
}

/// Flashes a firmware file through the bootloader (erase, write, verify), then starts it.
pub fn flash(key: &str, file: &dfufile::DfuFile, progress: &dyn Fn(&str)) -> Result<(), String> {
    let Some(Mode::Boot(info)) = find(key) else { return Err("The adapter is not in DFU mode".into()) };
    let dev = open(&info)?;
    let d = dfu::Dfu::open(&dev)?;
    let t = file.targets.iter().find(|t| t.alt_setting == 0).ok_or("The DFU file has no data for the internal flash")?;
    for e in &t.elements {
        let end = e.address as u64 + e.data.len() as u64;
        if e.address < d.layout.start || end > d.layout.start as u64 + d.layout.size() as u64 {
            return Err(format!("The firmware block at 0x{:08X} does not fit this processor's flash (wrong file?)", e.address));
        }
    }
    progress("erasing");
    for e in &t.elements {
        d.erase_range(e.address, e.data.len() as u32, &mut |_, _| {})?;
    }
    progress("writing");
    for e in &t.elements {
        d.write(e.address, &e.data, &mut |_| {})?;
    }
    progress("verifying");
    for e in &t.elements {
        let back = d.read(e.address, e.data.len(), &mut |_| {})?;
        if back.len() < e.data.len() || back[..e.data.len()] != e.data[..] {
            return Err(format!("Verify failed in the block at 0x{:08X}", e.address));
        }
    }
    progress("starting the firmware");
    d.leave()
}

/// USB facts that hosts depend on, as text lines; compared between firmwares.
pub fn usb_fingerprint(m: &Mode) -> Vec<(String, String)> {
    let mut v = Vec::new();
    match m {
        Mode::Candle(d) | Mode::Boot(d) => {
            v.push(("USB ID".into(), format!("{:04X}:{:04X}", d.vendor_id(), d.product_id())));
            v.push(("bcdDevice".into(), format!("{:04X}", d.device_version())));
            v.push(("Device class".into(), format!("{:02X}/{:02X}/{:02X}", d.class(), d.subclass(), d.protocol())));
            v.push(("Manufacturer".into(), d.manufacturer_string().unwrap_or("").into()));
            v.push(("Product".into(), d.product_string().unwrap_or("").into()));
            v.push(("Serial number".into(), d.serial_number().unwrap_or("").into()));
            for i in d.interfaces() {
                v.push((
                    format!("Interface {}", i.interface_number()),
                    format!("class {:02X}/{:02X}/{:02X} \"{}\"", i.class(), i.subclass(), i.protocol(), i.interface_string().unwrap_or("")),
                ));
            }
            if let Ok(dev) = open(d) {
                if let Ok(c) = dev.active_configuration() {
                    v.push(("Configuration descriptor".into(), hex(c.as_bytes())));
                }
            }
        }
        Mode::Slcan { port, product, serial } => {
            v.push(("Serial port".into(), port.clone()));
            v.push(("Product".into(), product.clone()));
            v.push(("Serial number".into(), serial.clone()));
            // the descriptors of the USB device behind the port
            if let Ok(list) = nusb::list_devices().wait() {
                for d in list.filter(|d| slcan::IDS.contains(&(d.vendor_id(), d.product_id())) && d.serial_number() == Some(serial.as_str())) {
                    v.push(("USB ID".into(), format!("{:04X}:{:04X}", d.vendor_id(), d.product_id())));
                    v.push(("bcdDevice".into(), format!("{:04X}", d.device_version())));
                    v.push(("Device class".into(), format!("{:02X}/{:02X}/{:02X}", d.class(), d.subclass(), d.protocol())));
                    v.push(("Manufacturer".into(), d.manufacturer_string().unwrap_or("").into()));
                    if let Ok(dev) = open(&d) {
                        if let Ok(c) = dev.active_configuration() {
                            v.push(("Configuration descriptor".into(), hex(c.as_bytes())));
                        }
                    }
                }
            }
        }
    }
    v
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02X}")).collect::<Vec<_>>().join(" ")
}
