# Documentation

| Document | For |
|---|---|
| [User Manual](user-manual.md) | Everyone: supported adapters, Slcan vs. Candlelight, flashing, LEDs, CAN settings, bus errors, timing, multi-channel adapters, busload |
| [Slcan – Application Developer Manual](slcan.md) | Writing software for the Slcan firmware (serial port): commands, responses, version info, packets, error reports |
| [Candlelight – Application Developer Manual](candlelight.md) | Writing software for the Candlelight firmware (USB / gs_usb): demo applications in C++, C# and Python, 100 % busload demo, DFU mode |
| [Firmware Developer Manual](firmware-development.md) | Changing the firmware: new boards, processors and quartz crystals, USB interface, uploading, compiling, version history |
| [Building and releasing](building.md) | This fork: Linux build script, GitHub Actions, releases |

The first four are ElmüSoft's *User & Developer Manual*, converted to Markdown by
[`convert_manual.py`](convert_manual.py). The original page is kept next to them as
[User & Developer Manual.htm](User%20%26%20Developer%20Manual.htm) (open it in a browser), and the
latest version is online at <https://netcult.ch/elmue/CANable%20Firmware%20Update>.
Images and adapter schematics are in [images/](images/).

[reference/](reference/) holds the datasheets and specifications the firmware is based on:
ST's FDCAN and USB chapters and application notes (AN5348, AN3156, UM0391), the DFU functional
descriptor, Bosch's CAN FD timing requirements and CiA's bit timing recommendations.
