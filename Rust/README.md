# canable25 — host crate for the CANable 2.5 firmware

The host side of this firmware as a Rust library. [CAN Bench](https://github.com/clawntl/can-bench) is
built on it. It lives in the firmware repository so that a protocol change is made in one place:
firmware, host code, documentation and tests together.

| Module | What it does |
|---|---|
| `candle` | Candlelight firmware over USB (nusb): gs_usb, the extended protocol, CAN FD, error reports, entering DFU mode |
| `slcan` | Slcan firmware over a serial port: the CANable 2.5 command set, with fallback to classic Slcan firmwares |
| `dfu`, `dfufile` | Flashing, verifying and reading back through the STM32 ROM bootloader; DfuSe `.dfu` files |
| `boards` | What each board can do (mirrors `Firmware/settings.h`), the board from a USB product string |
| `fwmatch` | Which release file fits an adapter; recognising an adapter again in DFU mode by its serial number |
| `can`, `timing` | CAN frames and host filters; bit timing for a bitrate and sample point |

The protocol itself is described in [docs/candlelight-protocol.md](../docs/candlelight-protocol.md) and
[docs/slcan-protocol.md](../docs/slcan-protocol.md).

## Using it

As a git dependency (it is not on crates.io):

```toml
[dependencies]
canable25 = { git = "https://github.com/clawntl/CANable-2.5-firmware-Slcan-and-Candlelight" }
```

```rust
// "Candlelight 2.5 - WeAct Studio v2" is the USB product string of a WeAct v2 with this firmware
if let Some((kind, board)) = canable25::boards::from_product("Candlelight 2.5 - WeAct Studio v2") {
    let caps = canable25::boards::caps_of(&board).unwrap();
    println!("{kind} on {board}: CAN FD {}, up to {} bit/s", caps.can_fd, caps.max_bitrate);
}
```

Cargo pins the commit in `Cargo.lock`; `cargo update -p canable25` moves to the newest one.
CAN Bench pins a commit on `main` with `rev` instead, so its builds don't depend on a branch.

Working on the crate and CAN Bench at the same time: with both repositories side by side, put this
in CAN Bench's `app/.cargo/config.toml` (not committed) to build against your checkout:

```toml
[patch."https://github.com/clawntl/CANable-2.5-firmware-Slcan-and-Candlelight"]
canable25 = { path = "../../CANable-2.5-firmware-Slcan-and-Candlelight/Rust" }
```

## Building and testing

```sh
cd Rust
cargo test
```

Linux needs `libudev-dev` and `pkg-config` (serial port listing). CI runs the tests on Linux, Windows
and macOS; a firmware release waits for them.

## Changing the protocol or adding a board

- A new command, request or structure: implement it in the firmware and here in the same change,
  and update the protocol reference in `docs/`.
- A new board: add it to `boards::caps_of` and the board lists in the tests; add an alias to
  `fwmatch::board_key` if its `ADAPTER_NAME` and `TARGET_BOARD` differ by more than spaces and case.
- Keep older firmwares working where it is cheap: CAN Bench users may not have updated their adapter.

License: AGPL-3.0-or-later.
