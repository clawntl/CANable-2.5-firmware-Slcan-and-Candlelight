# CANable 2.5 firmware – Slcan & Candlelight

High-quality firmware for CANable USB-to-CAN adapters with STM32G4 / STM32G0 processors, written by
[ElmüSoft](https://github.com/Elmue/CANable-2.5-firmware-Slcan-and-Candlelight). It combines the two
classic CANable firmwares in one code base:

- **Candlelight** – a native USB device (gs_usb): SocketCAN `can0` on Linux, WinUSB on Windows, no driver to install.
- **Slcan** – a serial port (COM port / `/dev/ttyACM*`) with an ASCII protocol.

Both stay **100 % compatible with existing software**, and add the *ElmüSoft* extensions when the
host asks for them: CAN FD up to 10 Mbaud, error reporting that tells you what is wrong, busload
reports, transmit echo markers, precise timestamps, host filters, a CAN bridge between channels,
multi-channel adapters, and user data in flash. It has been tested at 100 % busload.

This is the fork used by **[CAN Bench](https://github.com/clawntl/can-bench)**, which downloads and
flashes these firmwares. It adds Linux builds, GitHub releases and Markdown documentation; the
firmware itself follows upstream.

## Download

Get the `.dfu` file for your board from the **[latest release](../../releases/latest)**:

`Candlelight2.5 - <Board> - <Processor>.dfu` or `Slcan2.5 - <Board> - <Processor>.dfu`

| Board | Processor | Quartz | Max. CAN FD | Adapters |
|---|---|---|---|---|
| Multiboard | STM32G431 | – (internal RC) | 10 Mbaud¹ | MKS Makerbase, Walfront, DSD Tech and other boards with the Tx LED on pin A0 |
| Multiboard | STM32G473 | – (internal RC) | 10 Mbaud¹ | the same boards with an STM32G473 |
| MakerbaseV25 | STM32G431 | 8 MHz | 10 Mbaud | MKS Makerbase V2.5 |
| Jhoinrch | STM32G431 | 25 MHz | 10 Mbaud | Jhoinrch RH02 Plus / Elite |
| DsdTechC32A | STM32G431 | 25 MHz | 5 Mbaud | DSD Tech SH-C32A |
| OpenlightLabs | STM32G431 | – (internal RC) | 5 Mbaud | Openlight Labs CANable 2.0 |
| OleksiiSolo | STM32G431 | 8 MHz | 5 Mbaud | Oleksii CAN-Module Solo |
| OleksiiDual | STM32G473 | 8 MHz | 5 Mbaud | Oleksii CAN-Module Dual (2 CAN channels) |
| WeActStudioV1 | STM32G0B1 | 16 MHz | 5 Mbaud | WeAct Studio USB2CANFD v1 |
| WeActStudioV2 | STM32G431 | 16 MHz | 5 Mbaud | WeAct Studio USB2CANFD v2 |
| BigTreeTechU2C | STM32G0B1 | 8 MHz | 1 Mbaud (classic CAN) | BigTreeTech U2C v2 |

¹ Limited by the CAN transceiver: MKS Makerbase 10 Mbaud, Walfront and DSD Tech 5 Mbaud.
Photos, schematics and the details of each adapter are in the [User Manual](docs/user-manual.md#Adapters).

**Which one?** Use **Candlelight** for anything fast or professional; **Slcan** if your software
only speaks Slcan. See the [firmware comparison](docs/user-manual.md#FirmwareComparison).

## Flash

1. Put the adapter into DFU mode (BOOT button / jumper while plugging in, or from software:
   [Enter DFU mode](docs/user-manual.md#Enter_DFU)).
2. Flash the `.dfu` file with one of:
   - [CAN Bench](https://github.com/clawntl/can-bench) – *Firmware Update* page → *Get latest from GitHub* → *Flash firmware* (Windows, Linux, macOS)
   - ElmüSoft's Firmware Programmer in [HUD ECU Hacker](https://netcult.ch/elmue/HUD%20ECU%20Hacker) (Windows)
   - `dfu-util` – see [Building and releasing](docs/building.md#building-on-linux)

The STM32 bootloader is in ROM, so a failed update can always be repeated.

## Documentation

| | |
|---|---|
| [User Manual](docs/user-manual.md) | Adapters, firmware comparison, flashing, LEDs, CAN settings, bus errors, timing, multi-channel, busload |
| [Slcan developer manual](docs/slcan.md) | The Slcan commands, responses and error reports |
| [Candlelight developer manual](docs/candlelight.md) | The Candlelight / ElmüSoft USB protocol, demo applications |
| [Firmware developer manual](docs/firmware-development.md) | Firmware internals, new boards, compiling, version history |
| [Building and releasing](docs/building.md) | Linux build, CI, releases of this fork |

All of it, plus the original HTML manual and reference datasheets: [docs/](docs/).

## Sample applications

[Samples/](Samples/) has ready-to-use Candlelight classes and a demo (including a 100 % busload demo)
in [C++](Samples/C++/) (Windows and Linux), [C#](Samples/C%23/) and [Python](Samples/Python/)
(Windows and Linux). See the [Candlelight developer manual](docs/candlelight.md#Demo_Application).

## Repository layout

| Folder | Contents |
|---|---|
| `Firmware/` | Firmware source: common code, `Candlelight/` and `Slcan/` |
| `Build/` | Makefiles (one per firmware and board), `build_all.sh`, `bin2dfu.py`, `bump_version.py` |
| `Build.cmd` | Interactive build on Windows |
| `STM32/` | CMSIS and STM32 HAL drivers (from ST) |
| `Samples/` | Demo applications in C++, C# and Python |
| `docs/` | Documentation, images, reference datasheets |

## Building

```sh
sudo apt install gcc-arm-none-eabi libnewlib-arm-none-eabi make python3
./Build/build_all.sh        # every firmware for every board → Release/*.dfu
```

More in [Building and releasing](docs/building.md); new releases are made from the Actions tab.
Changes in this fork: [CHANGELOG.md](CHANGELOG.md).

## Future plans

- **Replace the USB stack.** The firmware's USB code is derived from ST's USB device library, which
  is under ST's SLA0044 license (ST microcontrollers only, not compatible with the AGPL). Replacing
  it with a stack under an open license (for example TinyUSB, MIT) would let the whole firmware,
  binaries included, be licensed under the AGPL like the rest of this repository.

## Credits and license

Based on the CANable 2.5 firmware by ElmüSoft, which builds on the Candlelight firmware (Hubert
Denkmair) and the CANable Slcan firmware (Normadotcom).

This repository is licensed under the **AGPL-3.0-or-later** ([LICENSE](LICENSE)), except the firmware
itself: its source in `Firmware/` is MIT ([LICENSE-MIT](LICENSE-MIT)) apart from the USB stack (ST
SLA0044), and the STM32 drivers keep ST's licenses. Details per folder: [LICENSES.md](LICENSES.md).
