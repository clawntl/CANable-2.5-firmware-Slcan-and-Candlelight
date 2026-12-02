# Licenses

This repository — the firmware, the build and release scripts, the sample applications, the host
code and the documentation — is licensed under the **GNU Affero General Public License v3.0 or
later** ([LICENSE](LICENSE)).

The **firmware** additionally carries a permission ([LICENSE-ST-EXCEPTION](LICENSE-ST-EXCEPTION))
that allows it to be combined with ST's USB device library and distributed as binaries, because that
library is under ST's own license. Replacing the USB stack (see "Future plans" in the README) would
make the exception unnecessary.

| Path | License |
|---|---|
| Everything not listed below | AGPL-3.0-or-later |
| `Firmware/`, makefiles in `Build/` | AGPL-3.0-or-later with the ST exception. Based on code under the MIT License; the original copyright notice and license text are kept in the file headers and in [LICENSE-MIT](LICENSE-MIT) |
| USB stack in `Firmware/`: `usb_core.*`, `usb_ctrlreq.*`, `usb_ioreq.*`, `usb_def.h`, `usb_lowlevel.c`, `Slcan/usb_class.*`, `Slcan/usb_interface.c` | ST Ultimate Liberty license SLA0044 (www.st.com/SLA0044), as stated in each file; not under the AGPL |
| `STM32/` — CMSIS and STM32 HAL drivers | Apache-2.0 / BSD-3-Clause, as stated in each file |
| `Samples/` | AGPL-3.0-or-later. Based on samples under the BSD 3-Clause License; their notices are kept in `Samples/*/Source/License.txt` |
| `docs/reference/` — datasheets and specifications | owned by their publishers (Bosch, CiA, ST, USB-IF, chip makers), included for reference |
| `docs/images/adapters/` — adapter photos and schematics | owned by the adapter makers, included to help identify adapters |

The firmware is based on the CANable 2.5 firmware by ElmüSoft, which builds on the Candlelight
firmware (Hubert Denkmair) and the CANable Slcan firmware (Normadotcom). Their copyright notices are
kept, as their licenses require.
