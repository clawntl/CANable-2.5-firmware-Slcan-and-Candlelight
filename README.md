# CANable-2.5-firmware-Slcan-and-Candlelight
Two new high quality, speed optimized firmwares for CANable adapters with lots of new features.

![CANable Adapter](https://github.com/user-attachments/assets/061f60ba-14a2-4896-866f-6226fc9123f6)


This is the first project that combines the two CANable firmware's Slcan and Candlelight into one code base.
Dozens of bugs have been fixed.
Dozens of new features have been added.
This is the first Candlelight firmware for the STM32Gxxx processor family that supports CAN FD and works without bugs.
However the new firmware is still 100% backward compatible with the legacy Slcan / Candlelight firmware.
The firmware has been tested on the STM32G431 on the isolated adapters from MKS Makerbase and Jhoinrch up to 10 Mbaud.
It works also on the STM32G473 dual CAN channel board from Oleksii.
The WeActStudio v1 firmware is compiled for the STM32G0B1 processor.
The firmware has been designed to be easily expandable for future processors and boards.
Precompiled binary firmware files (also attached to every [GitHub Release](../../releases/latest) of this fork) can be uploaded to the CANable with the new Firmware Updater.
You can write your own CAN Application based on the ready-to-use classes in the C++, C# and Python demo projects for Windows or Linux.

<img width="577" height="484" alt="CANable STM32 Firmware Updater" src="https://github.com/user-attachments/assets/1364398f-fcd4-430e-aa8b-06cde32ce895" />


Please read the detailed 
- User Manual
- Slcan Developer Manual
- Candlelight Developer Manual
- Firmware Developer Manual

https://netcult.ch/elmue/CANable%20Firmware%20Update

Latest Updates:

https://netcult.ch/elmue/CANable%20Firmware%20Update#Source_Code

IMPORTANT:
If you get blocked by the firewall on netcult.ch, you can also read the "User & Developer Manual.htm" after downloading this Github repository.

## This fork

This fork is the firmware source used by [CAN Bench](https://github.com/clawntl/can-bench).
GitHub Actions builds every board on each push ([Build](.github/workflows/build.yml)); releases are
published from the Actions tab, and CAN Bench's *Get latest from GitHub* downloads their `.dfu` files.

- Build locally on Linux: `./Build/build_all.sh` (needs `arm-none-eabi-gcc`, newlib, `make`, `python3`;
  uses `ccache` if installed) — the `.dfu` files land in `Release/`.
- New release: write the changes under *Unreleased* in [CHANGELOG.md](CHANGELOG.md), then Actions →
  **Release** → *Run workflow*. It sets `FIRMWARE_VERSION` in `Build/GCC_Rules.mk` to today's date
  (e.g. `0x261201` → tag `v26.12.01`), commits it and publishes the release.
