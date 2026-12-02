# CANable 2.5 firmware – Slcan & Candlelight

Firmware for CANable-style USB-to-CAN adapters with STM32G4 and STM32G0 processors, with CAN FD.
It is the firmware [CAN Bench](https://github.com/clawntl/can-bench) is developed and tested with, and it
comes in two variants built from one code base:

- **Candlelight** — a native USB CAN device (gs_usb): SocketCAN `can0` on Linux, WinUSB on Windows
  with no driver to install. Binary protocol, high throughput. **The usual choice.**
- **Slcan** — a serial port (COM port, `/dev/ttyACM*`) with a text protocol. Simple to script.

Out of the box both behave like the classic CANable firmwares, so existing software (SocketCAN,
python-can, SavvyCAN, slcand, …) works unchanged. Software that asks for more gets the **extended
protocol**:

- CAN FD up to 10 Mbit/s, any bitrate and sample point, with the processor's limits reported
- error reports that say what is wrong, and feedback for every command
- confirmation when a frame was acknowledged on the bus, optional 1 µs timestamps
- up to 8 host filters; on multi-channel adapters, a CAN bridge between channels
- busload reports, user data in flash, identify, entering firmware update mode without a jumper
- about three times the USB throughput of the classic Candlelight protocol; tested at 100 % busload

## Quick start

1. Find your adapter in [Adapters](docs/adapters.md) and download its `.dfu` file from the
   **[latest release](../../releases/latest)**, for example `Candlelight2.5 - WeActStudioV2 - STM32G431.dfu`.
2. Flash it with [CAN Bench](https://github.com/clawntl/can-bench) (*Firmware Update* page: it downloads
   and selects the right file for you) or with `dfu-util`.
3. Connect: on Linux `sudo ip link set can0 up type can bitrate 500000`, on Windows use any
   Candlelight/WinUSB software.

Step by step: [Getting started](docs/getting-started.md).

## Supported adapters

| Board (in the file name) | Processor | Adapters |
|---|---|---|
| `WeActStudioV2` | STM32G431 | WeAct Studio USB2CANFD v2 |
| `WeActStudioV1` | STM32G0B1 | WeAct Studio USB2CANFD v1 |
| `Multiboard` | STM32G431, STM32G473 | MKS Makerbase, DSD Tech SH-C31, Walfront, Jhoinrch before 2026, … |
| `MakerbaseV25` | STM32G431 | MKS Makerbase V2.5 |
| `Jhoinrch` | STM32G431 | Jhoinrch RH02 Plus / Elite |
| `DsdTechC32A` | STM32G431 | DSD Tech SH-C32A |
| `OpenlightLabs` | STM32G431 | Openlight Labs CANable 2.0 |
| `OleksiiSolo`, `OleksiiDual` | STM32G431, STM32G473 | Oleksii CAN-Module Solo / Dual (2 channels) |
| `BigTreeTechU2C` | STM32G0B1 | BigTreeTech U2C v2 (classic CAN only) |

Quartz, transceiver, isolation, speed limits and per-adapter notes: [Adapters](docs/adapters.md).

## Documentation

| | |
|---|---|
| [Getting started](docs/getting-started.md) | Choose a firmware, flash it, connect, read the LEDs |
| [Adapters](docs/adapters.md) | Which file for which adapter, hardware notes, the BOOT0 problem |
| [CAN bus guide](docs/can-bus-guide.md) | Termination, bit timing and sample points, CAN FD, errors and bus states |
| [Features](docs/features.md) | Everything the extended protocol adds, and how to use it |
| [Slcan protocol](docs/slcan-protocol.md) | Command reference for the serial firmware |
| [Candlelight protocol](docs/candlelight-protocol.md) | USB reference for the Candlelight firmware |
| [Troubleshooting](docs/troubleshooting.md) | Adapter not found, drivers, flashing, bus errors |
| [Firmware development](docs/firmware-development.md) | Build, code structure, new boards, releases |

## Rust crate

[Rust/](Rust/) is the host side of the protocol as a Rust library (`canable25`): Candlelight and Slcan,
flashing through DFU, and what each board can do. [CAN Bench](https://github.com/clawntl/can-bench) is
built on it, and it changes together with the firmware. See [Rust/README.md](Rust/README.md).

**Testing on hardware:** [`canable-hwtest`](Rust/hwtest/README.md) flashes and tests firmware builds
automatically with one adapter, and compares them with the current release.

## Sample applications

[Samples/](Samples/) has Candlelight host classes and a demo (including a 100 % busload test) in
[C++](Samples/C++/) (Windows, Linux), [C#](Samples/C%23/) (Windows) and [Python](Samples/Python/)
(Windows, Linux).

## Building

```sh
sudo apt install gcc-arm-none-eabi libnewlib-arm-none-eabi make python3
./Build/build_all.sh        # every firmware for every board → Release/*.dfu
```

Details, Windows and releases: [Firmware development](docs/firmware-development.md). Changes:
[CHANGELOG.md](CHANGELOG.md).

## Repository layout

| Folder | Contents |
|---|---|
| `Firmware/` | Firmware source: common code, `Candlelight/`, `Slcan/` |
| `Build/` | Makefiles (one per firmware and board), `build_all.sh`, `bin2dfu.py`, `bump_version.py` |
| `STM32/` | CMSIS and STM32 HAL drivers |
| `Rust/` | Host library (Rust crate `canable25`), used by CAN Bench |
| `Samples/` | Host demo applications |
| `docs/` | Documentation, adapter photos and schematics, reference datasheets |

## Future plans

- **Replace the USB stack.** The firmware's USB code is derived from ST's USB device library, which
  is under ST's SLA0044 license (ST microcontrollers only). Today the firmware's AGPL license carries
  an exception for it. Replacing it with a stack under an open license (for example TinyUSB, MIT) would
  make the whole firmware plain AGPL.

## Credits and license

Based on the CANable 2.5 firmware by ElmüSoft, which builds on the Candlelight firmware (Hubert
Denkmair) and the CANable Slcan firmware (Normadotcom).

This repository is licensed under the **AGPL-3.0-or-later** ([LICENSE](LICENSE)). The firmware has an
additional permission to be combined with ST's USB library ([LICENSE-ST-EXCEPTION](LICENSE-ST-EXCEPTION)),
which keeps ST's SLA0044 license; the STM32 drivers keep their Apache / BSD licenses. The original MIT
and BSD notices are kept ([LICENSE-MIT](LICENSE-MIT), `Samples/*/Source/License.txt`). Details:
[LICENSES.md](LICENSES.md).
