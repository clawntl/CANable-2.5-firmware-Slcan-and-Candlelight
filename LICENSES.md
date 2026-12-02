# Licenses

This repository — the firmware, the build and release scripts, the sample applications, the host
code and the documentation — is licensed under the **GNU Affero General Public License v3.0 or
later** ([LICENSE](LICENSE)). The third-party code it includes keeps its own (AGPL-compatible) license,
as listed below.

The firmware's USB stack is TinyUSB (MIT). It replaced code derived from ST's USB device library, whose
SLA0044 license is not open source; that code and the additional permission the firmware needed for it
are gone.

| Path | License |
|---|---|
| Everything not listed below | AGPL-3.0-or-later |
| `Firmware/`, makefiles in `Build/` | AGPL-3.0-or-later. Based on code under the MIT License; the original copyright notice and license text are kept in the file headers and in [LICENSE-MIT](LICENSE-MIT) |
| `TinyUSB/` — USB device stack | MIT, a copy of [TinyUSB](https://github.com/hathach/tinyusb) ([TinyUSB/LICENSE](TinyUSB/LICENSE)) with a small local patch, also MIT ([TinyUSB/README.md](TinyUSB/README.md)) |
| `STM32/` — CMSIS and STM32 HAL drivers | Apache-2.0 / BSD-3-Clause, as stated in each file |
| `Samples/` | AGPL-3.0-or-later. Based on samples under the BSD 3-Clause License; their notices are kept in `Samples/*/Source/License.txt` |
| `docs/reference/` — datasheets and specifications | owned by their publishers (Bosch, CiA, ST, USB-IF, chip makers), included for reference |
| `docs/images/adapters/` — adapter photos and schematics | owned by the adapter makers, included to help identify adapters |

The firmware is based on the CANable 2.5 firmware by ElmüSoft, which builds on the Candlelight
firmware (Hubert Denkmair) and the CANable Slcan firmware (Normadotcom). Their copyright notices are
kept, as their licenses require.
