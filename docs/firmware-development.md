# Firmware Developer Manual

> Converted from ElmüSoft's *User & Developer Manual* (original: [User & Developer Manual.htm](User%20%26%20Developer%20Manual.htm), online: <https://netcult.ch/elmue/CANable%20Firmware%20Update>) by `docs/convert_manual.py`. "I" in the text is ElmüSoft, the author of the firmware.

**Contents:**

- [Caveat](#caveat)
- [Adding new boards](#adding-new-boards)
- [Adding new processors](#adding-new-processors)
- [Adding new quartz crystals](#adding-new-quartz-crystals)
- [USB Interface](#usb-interface)
- [Firmware Upload on Linux](#Compiling)
- [Firmware Upload on Windows](#firmware-upload-on-windows)
- [Compiling Firmware on Linux](#compiling-firmware-on-linux)
- [Compiling Firmware on Windows](#compiling-firmware-on-windows)
- [Source Code Versions](#Source_Code)
- [Slcan Versions](#Slcan_Versions)

---

<a name="Firmware_Manual"></a>

This is the first project that unites two firmware's, written by different persons, into one project.

The new CANable 2.5 firmware uses the **same code base** to compile Slcan and Candlelight.

The CAN interface, error handling, LED control, entering DFU mode, etc... use common code.

Only the USB interface and the command executer are implemented individually.

Each project has an own **Makefile** that inculdes the corresponding subfolder: Slcan or Candlelight.

## Caveat

The code in this project is not for beginners.

You need several years of embedded C programming experience and hardware knowledge.

## Adding new boards

In the file **settings.h** you find the definitions for the boards.

Currently there are the pin definitions for the boards from MKS Makerbase and Openlight Labs.

The new board must be defined in a new Make file as `TARGET_BOARD`

## Adding new processors

Also in **settings.h** are the includes of the HAL files (Hardware Abtraction Layer) from ST Microelectronics.

For another processor serie the required HAL files must be added into a new subfolder.

The new processor must be defined in a new Make file as `TARGET_MCU`

## Adding new quartz crystals

The cheap adapters have no quartz on board. They use the unprecise RC oscillator in the processor.

The Jhoinrch firmware is configured to use a 25 MHz quartz.

For another quartz frequency, create a new make file, set `QUARTZ_FREQU` and adapt `system.c`

## USB Interface

The USB interface is by far the most complicated code in the firmware.

ST Microelectronics gives us a HAL that is scatterd over eleven files calling from one file into another.

All the USB stuff is called from multiple interrupt handlers.

If you don't know what is a **SETUP request**, what is an **OUT endpoint** or what **stalling** an endpoint means,

I recommend that you read the exellent **USB tutorial** in subfolder [Documentation](https://github.com/Elmue/CANable-2.5-firmware-Slcan-and-Candlelight/tree/main/Documentation).

<a name="Compiling"></a>

## Firmware Upload on Linux

Install the DFU Util: `sudo apt install dfu-util `

Download the correct [DFU file](https://github.com/Elmue/CANable-2.5-firmware-Slcan-and-Candlelight/blob/main/Binary%20Files/) for your adapter. (See [explanation](user-manual.md#Firmware_Updater) of DFU files)

Flash the new firmware: `sudo dfu-util -w -c 1 -i 0 -a 0 -D "STM32G431 - Candlelight2.5 - Multiboard.dfu"`

**ATTENTION:** On Linux it is not possible to upload the new firmware to a factory default **WeActStudio v1** adapter.

You must use the HUD ECU Hacker Firmware Programmer to [remove the preinstalled crap](user-manual.md#WeActStudioV1) from this adapter.

## Firmware Upload on Windows

When you install the latest **HUD ECU Hacker** you always get the latest DFU firmware files.

If HUD ECU Hacker is already installed you can also download the correct [DFU file](https://github.com/Elmue/CANable-2.5-firmware-Slcan-and-Candlelight/blob/main/Binary%20Files/) and save it to

C:\Program Files (x86)\HUD ECU Hacker\Driver\CANable Firmware Update\Firmware

Read chapter [The new Firmware Programmer](user-manual.md#Firmware_Updater) how to flash the new firmware into your CANable with one click.

## Compiling Firmware on Linux

Install the ARM compiler: `sudo apt install build-essential gcc-arm-none-eabi`

You can use GNU tools for STM32 version 10.3.1 or higher.

To compile the firmware, type at the root directory level: `make -s -f Build/Make_G431_Candle_Multiboard`

The compiler generates a BIN, HEX and ELF file.

The make file contains a command (**dfu-util**) that automatically uploads the compiled firmware to the CANable.

## Compiling Firmware on Windows

You find a lot of instructions in internet how to compile the firmware on Linux.

But there is nothing for Windows developers, although it is quite simple.

**<u>Cube Programmer</u>**

If you think that you can install the **STM32 Cube Programmer** from ST Microelectronics

and you will get a comfortable developer environment, you are completely wrong!

After installing this monster of 2 Gigabyte you will find a **very badly designed** user interface,

an **eternally slow** Java software and you notice that it is not able to compile a Make file.

Several menu items are greyed out without an understandable reason and the help file is no help.

So don't **waste your time** with this low quality software.

ST Microelectronics has only hardware engineers, they are not able to write user friendly desktop software.

**<u>Intallation</u>**

So we use the Cube CLT (Command Line Tools) instead.

Normally you would have to download the **STM32 Cube CLT** and **MinGW** which would occupy 1 Gigabyte on your disk.

Then you would have to rename mkdir.exe into mmkdir.exe and add 2 folders to your PATH variable.

But you are lucky. I made it much simpler for you:

1.  **Download** the file [STM32-Compiler-with-MingW.zip](https://netcult.ch/elmue/Download.php?Action=Download&Program=STM32-Compiler-with-MingW) from my homepage.
    This ZIP file contains the STM32 Command Line Compiler and the MingW files `make.exe` and `mmkdir.exe`
    This ZIP file has only **40 MegaByte** instead of 1 GigaByte because I removed folders full of stuff that is not needed.
2.  **IMPORTANT:** Right click the ZIP file → menu 'Properties' and click the button **Unblock**.
3.  **Extract** the ZIP file into it's destination folder on your disk.
4.  I merged the executables from the compiler with MingW so you have to add only one path to the environment variable.
    Go to Control Panel → System → Advanced System Settings → Environment Variables and double click the **PATH variable**.
    Add the path to your subfolder `bin`.
    If you extracted the ZIP to `D:\MakeSTM32` you must add `D:\MakeSTM32\bin` to the PATH variable:
    <img src="images/PathVariable.png" style="padding-top:5px; padding-bottom:5px;" width="527" height="145" />
    Close all open Console windows, otherwise they will still use the old PATH variable.
5.  Now double click the file **Build.cmd** in my project and select the firmware to compile:
    <img src="images/Compile%20Build%20Script.png" style="padding-top:5px; padding-bottom:5px;" width="742" height="382" />
    This script copies the compiled **BIN files** automatically into the Firmware folder of HUD ECU Hacker.
6.  The [Firmware Programmer](user-manual.md#Firmware_Updater) will convert the BIN files automatically into **DFU files** that you can flash with one click:
    <img src="images/Flash%20DFU%20Files.png" style="padding-top:5px; padding-bottom:5px;" width="577" height="316" />

<a name="Source_Code"></a>

## Source Code Versions

- **14.Sep.2025**: Initial firmware release.
- **23.Oct.2025**: New firmware allows to modify one [filter](user-manual.md#Filter) after the adapter is already open.
- **16.Nov.2025**: New firmware supports remote frames, Bugfix [Slcan](slcan.md#Slcan_Manual) command `Y0`, Report error when sending FD packet in classic mode.
- **18.Nov.2025**: New firmware fixes calculation of all [Slcan](slcan.md#Slcan_Manual) baudrates for commands `S` and `Y`. Fix of legacy Candlelight packet size.
- **21.Nov.2025**: Many improvements in [C++ demo](candlelight.md#Demo_Application), added new [C# demo](candlelight.md#Demo_Application).
- **26.Nov.2025**: New firmware changes [Slcan](slcan.md#Slcan_Manual) command `S` to use samplepoint 75% instead of 87.5% which is more robust.
- **28.Nov.2025**: New firmware uses HAL 1.2.5 with improved double buffering, fixes lost Tx packets under Linux. (thanks to Marc)
- **29.Dec.2025**: Added HAL files for [STM32G473](user-manual.md#Oleksii)
- **02.Jan.2026**: [Jhoinrch](user-manual.md#Jhoinrch) is the first company that sells their CANable adpter with the new Elmüsoft 2.5 firmware.
- **08.Jan.2026**: Added support for boards with [quartz crystal](user-manual.md#Firmware_Updater). New firmware for Jhoinrch adapter with 25 MHz quartz.
- **13.Jan.2026**: Hardware [timestamps](user-manual.md#Timestamps) use precise 16 bit time from processor.
- **04.Mar.2026**: Support for adapters with [multiple CAN channels](user-manual.md#Multi_Channel). Candlelight: Added `eBoardFlags`.
- **16.Apr.2026**: User data can be stored in [flash memory](user-manual.md#RW_Flash).
- **17.May.2026**: Support for STM32G0B1 processor and new firmware for [WeActStudio v1](user-manual.md#WeActStudioV1) adapter.
- **25.May.2026**: Added [CAN Bridge](user-manual.md#Bridge) mode. [Marker 00](user-manual.md#Echo_Marker) sends no echo.
- **28.May.2026**: Improved [USB Speed](user-manual.md#Speed_Comparison) by packing multiple frames into one blob. Added `ELM_DevFlagSendUsbBlobs`.
- **29.May.2026**: No new feature. But **breaking change** in Candlelight `eDeviceFlags`. See [Issue 28](https://github.com/Elmue/CANable-2.5-firmware-Slcan-and-Candlelight/issues/28).
- **31.May.2026**: Support for [WeActStudio v2](user-manual.md#WeActStudioV2) adapter.
- **06.Jun.2026**: Legacy Slcan [feedback](slcan.md#Slcan_Responses) sent by default: CR / BEL character.
- **18.Jun.2026**: Added support for Candlelight `GS_ReqGetErrorState`.
- **03.Aug.2026**: Bugfix for fake echo ID in Candlelight legacy mode. Added compiled **binary** DFU files. Simplified **Linux** C++ demo.
- **14.Sep.2026**: **Anniversary Release** Bugfix: Hardware timestamps were sometimes jumping backwards. Added [Python demo](candlelight.md#Demo_Application).
- **01.Oct.2026**: Improved buffer in firmware. New [Busload Demo](candlelight.md#Busload_Demo) generates 100% busload in C++, C# and Python.
- **19.Nov.2026**: Fixed tiny bugs that happen only if the host sends invalid data (thanks to rako233).
- Any future versions will be listed here.

You find the source code on [Github](https://github.com/Elmue/CANable-2.5-firmware-Slcan-and-Candlelight).

<a name="Slcan_Versions"></a>

## Slcan Versions

The first version created by ElmüSoft was Slcan 100.

Slcan 101 (since 04.Mar.2026) adds support for adapters with [multiple CAN channels](user-manual.md#Multi_Channel).

Slcan 102 (since 16.Apr.2026) allows to read/write user data from/to the [flash memory](user-manual.md#RW_Flash) and returns the serial number.

Slcan 103 (since 17.May.2026) adds more Slcan baudrates, reports HAL version.

Slcan 104 (since 25.May.2026) adds bridge filters.

Slcan 105 (since 06.Jun.2026) legacy Slcan feedback added: CR / BEL character.
