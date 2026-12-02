// SPDX-License-Identifier: AGPL-3.0-or-later
//! Host side of the CANable 2.5 firmware in this repository: talking to the two firmwares, flashing
//! them, and what each board can do. It lives next to the firmware so that a protocol change and the
//! host code that speaks it are made, reviewed and released together.
//!
//! - [`candle`]: Candlelight firmware over USB (gs_usb plus the extended protocol, CAN FD)
//! - [`slcan`]: Slcan firmware over a serial port (CANable 2.5 dialect, classic fallback)
//! - [`dfu`], [`dfufile`]: flashing through the STM32 ROM bootloader, DfuSe `.dfu` files
//! - [`boards`]: per-board capabilities (mirrors `Firmware/settings.h`), board from the USB product string
//! - [`fwmatch`]: which release file fits an adapter, adapter identity across DFU mode
//! - [`can`], [`timing`]: CAN frames and filters, bit timing calculation
//!
//! Used by [CAN Bench](https://github.com/clawntl/can-bench). See `Rust/README.md`.

pub mod boards;
pub mod can;
pub mod candle;
pub mod dfu;
pub mod dfufile;
pub mod fwmatch;
pub mod slcan;
pub mod timing;
