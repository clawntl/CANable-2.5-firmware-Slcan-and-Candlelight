# Licenses

This repository is licensed under the **GNU Affero General Public License v3.0 or later**
([LICENSE](LICENSE)), **except the firmware itself**, which keeps the licenses it came with so that
the firmware binaries can be used and shared under them.

| Path | License |
|---|---|
| Everything not listed below: build and release scripts in `Build/` (`build_all.sh`, `bin2dfu.py`, `bump_version.py`), the Rust host library, documentation, CI workflows, and this repository's changes to the samples | AGPL-3.0-or-later — [LICENSE](LICENSE) |
| `Firmware/` and the makefiles in `Build/` (`GCC_Rules.mk`, `Make_*`, `Build.cmd`) — the source of the firmware binaries, including this repository's changes to it | MIT — [LICENSE-MIT](LICENSE-MIT); each file names its authors in its header |
| The USB stack in `Firmware/`, derived from ST's USB device library: `usb_core.*`, `usb_ctrlreq.*`, `usb_ioreq.*`, `usb_def.h`, `usb_lowlevel.c`, `Slcan/usb_class.*`, `Slcan/usb_interface.c` | ST Ultimate Liberty license SLA0044 (www.st.com/SLA0044), as stated in each file. It allows use only with ST microcontrollers and is not compatible with the AGPL; see "Future plans" in the README |
| `STM32/` — CMSIS and STM32 HAL drivers | Apache-2.0 / BSD-3-Clause, as stated in each file |
| `Samples/` — the original sample applications | BSD-3-Clause — `Samples/*/Source/License.txt`; this repository's changes to them are AGPL-3.0-or-later |
| `docs/reference/` — datasheets and specifications | owned by their publishers (Bosch, CiA, ST, USB-IF), included for reference |

The firmware is based on the CANable 2.5 firmware by ElmüSoft, which builds on the Candlelight
firmware (Hubert Denkmair) and the CANable Slcan firmware (Normadotcom). Their copyright notices are
kept in the source files and in [LICENSE-MIT](LICENSE-MIT), as their licenses require.
