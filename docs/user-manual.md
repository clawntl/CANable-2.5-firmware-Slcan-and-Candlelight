# User Manual

> Converted from ElmüSoft's *User & Developer Manual* (original: [User & Developer Manual.htm](User%20%26%20Developer%20Manual.htm), online: <https://netcult.ch/elmue/CANable%20Firmware%20Update>) by `docs/convert_manual.py`. "I" in the text is ElmüSoft, the author of the firmware.

**Contents:**

- [Firmware Comparison](#FirmwareComparison)
- [CANable v1.0 Adapters](#Adapters)
- [CANable v2.0 Adapters](#canable-v20-adapters)
- [Multiboard Adapters](#Multiboard)
- [Jhoinrch RH02 Plus / Elite](#Jhoinrch)
- [DSD Tech SH-C31](#DSD-Tech)
- [WeActStudio USB2CANFD v1](#WeActStudioV1)
- [WeActStudio USB2CANFD v2](#WeActStudioV2)
- [Oleksii CAN-Module Dual](#Oleksii)
- [Hardware Misdesign](#Hardware)
- [Official Firmware for STM32G431](#WebUpdater)
- [Slcan Protocol](#Slcan_Protocol)
- [Candlelight Protocol](#Candlelight_Protocol)
- [USB Data Transfer Speed](#Speed_Comparison)
- [Legacy Candlelight Installation not working](#Legacy_Installation)
- [Microsoft OS Descriptor Request](#Ms_OS_Descriptor)
- [Zadig](#Zadig)
- [The new Firmware Programmer](#Firmware_Updater)
- [Meaning of the LED's](#Meaning_of_LEDs)
- [Cangaroo](#Cangaroo)
- [HUD ECU Hacker](#HUD_ECU_Hacker)
- [CAN bus Settings](#CAN_Settings)
- [Host Filter](#Filter)
- [CAN Bridge](#Bridge)
- [Samplepoint & Baudrate](#Sample_Baud)
- [CAN Hardware](#can-hardware)
- [CAN bus Errors](#CAN_Errors)
- [Transmit Timeout](#Transmit_Timeout)
- [Transmit Echo Markers](#Echo_Marker)
- [Timestamps](#Timestamps)
- [Timing - Round Trip Delay](#Timing)
- [Enter DFU mode](#Enter_DFU)
- [Multi-Channel Adapters](#Multi_Channel)
- [Read / Write Flash Memory](#RW_Flash)
- [Busload](#Busload)
- [Transceiver Delay](#transceiver-delay)
- [Bugfixes](#Bugfixes)

---

While I added support for CANable adapters to [HUD ECU Hacker](https://netcult.ch/elmue/HUD%20ECU%20Hacker) I found so **many issues** that I ended up writing a new firmware.

The official firmware that you find on Github and that comes with the adapters bought in China is of **low quality**.

Here you find the first CANable firmware that can be used for **professional** CAN bus applications.

This firmware can be used at least with all adapters that are listed in the [Table of CANable 2.5 firmware versions](#Firmware_Updater).

1.  I united 2 formerly separate firmware projects **Slcan** and **Candlelight** into one project with a **common code base**.
2.  The new CANable 2.5 firmware is **high quality** and **open-source**.
3.  If you noticed in the legacy firmware that CAN communication did not work you had **no chance** to find out why.
4.  Here you find the first CANable firmware with correctly implemented **error handling** telling you what is wrong.
5.  Although many new features were added, the new firmware is 100% **backward compatible** with legacy software.
6.  The firmware has been tested successfully with **CAN FD** baudrates up to **10 Mega baud**.
7.  The firmware has been tested with **100% busload**.
8.  The firmware has been designed to be **easily expandable** for future requirements.
9.  The firmware has been written by a software developer with 40+ years of programming, reverse engineering and electronic experience.

Additionally with [HUD ECU Hacker](#HUD_ECU_Hacker) you get a powerfull tool with lots of features, the **swiss knife** for CAN bus.

1.  With the [Firmware Programmer](#Firmware_Updater) you can upload the new firmware to your CANable with one click.
2.  Additionally you get a high speed [CAN Raw Terminal](#HUD_ECU_Hacker) that supports all the new features, but works also with legacy adapters.
3.  You can grab **logfiles** of CAN bus traffic.
4.  You can decode the CAN bus protocols **ISO 15765**, **J1939** and **NMEA 2000** that are used in motorbikes, cars, trucks and vessels.
5.  You can provide a **DBC file** that HUD ECU Hacker uses to decode CAN bus traffic.
6.  You can write ultra fast **macro scripts** that communicate with devices on CAN bus.

<a name="User_Manual"></a>

<a name="FirmwareComparison"></a>

## Firmware Comparison

The legacy firmware on Github had many bugs and the legacy Candlelight protocol had several **design errors**.

Therfore I have created a **new efficient protocol**: The **ElmüSoft protocol**.

By default the firmware 2.5 works in legacy mode and is **backward compatible** with all legacy software on Windows, Linux, MAC.

The **new features** are only available if the computer software switches the firmware into ElmüSoft mode.

<table class="DataTable" style="max-width:1000px;">
<colgroup>
<col style="width: 33%" />
<col style="width: 33%" />
<col style="width: 33%" />
</colgroup>
<thead>
<tr class="header">
<th>Feature</th>
<th>Legacy Firmware (Candlelight / Slcan)</th>
<th>ElmüSoft Firmware (Candlelight / Slcan)</th>
</tr>
</thead>
<tbody>
<tr class="odd">
<td>Quality</td>
<td>Many bugs. In the worst case resulting in a firmware crash.</td>
<td>All bugs have been fixed. See <a href="#Bugfixes">Bugfixes</a></td>
</tr>
<tr class="even">
<td>USB Driver</td>
<td>Slcan: No problem<br />
Candlelight: The legacy firmware is so buggy that Windows cannot install the WinUSB driver.</td>
<td>The WinUSB driver is installed automatically in less than a second. See <a href="#Ms_OS_Descriptor">MS OS Descriptor</a></td>
</tr>
<tr class="odd">
<td>CAN Bus Errors</td>
<td>Slcan: Errors are not reported<br />
Candlelight: Very basic error reports</td>
<td>The firmware sends detailed error and status messages to the computer. See <a href="#CAN_Errors">CAN bus Errors</a></td>
</tr>
<tr class="even">
<td>Command Feedback</td>
<td>Not implemented.<br />
You will never know why the adapter does not work.</td>
<td>If the firmware receives an invalid command (e.g. unsupported baurate) it responds with a feedback error code. See <a href="slcan.md#Slcan_Responses">Feedback Codes</a></td>
</tr>
<tr class="odd">
<td>Tx Echo</td>
<td>Slcan: Not available<br />
Candlelight: Geschwister Schneider send a useless <strong>Fake Echo</strong></td>
<td>The firmware can send a Tx echo marker which informs the computer when a CAN packet has been acknowledged on CAN bus. See <a href="#Echo_Marker">Echo Marker</a></td>
</tr>
<tr class="even">
<td>USB Transfer Speed</td>
<td>Candlelight uses the slow and misdesigned Geschwister Schneider protocol that sends always <strong>80 bytes</strong> over USB for any CAN FD packet no matter how many data bytes it has.</td>
<td>The ElmüSoft Candlelight protocol adds only a <strong>2 byte header</strong> to transfer a CAN packet as fast as possible over USB. Additionally multiple CAN packets are sent without USB overhead in one <strong>USB blob</strong>. ElmüSoft Candlelight is <strong>3 times faster</strong> than gs_usb. See <a href="#Speed_Comparison">Speed Comparison</a></td>
</tr>
<tr class="odd">
<td>Hardware CAN Filter</td>
<td>Not implemented.<br />
All received CAN packets are sent to the computer.</td>
<td>The user can define in up to 8 CAN filters which packets are sent over USB to the computer. See <a href="#Filter">Host Filter</a></td>
</tr>
<tr class="even">
<td>High Busload</td>
<td>A busload report is not implemented.<br />
The legacy Candlelight firmware crashes under high busload.</td>
<td>The firmware calculates and reports the current <a href="#Busload">Busload</a>.<br />
The C++, C# and Python <a href="candlelight.md#Busload_Demo">Demo Applications</a> can generate 100% busload.</td>
</tr>
<tr class="odd">
<td>Baudrate / Samplepoint</td>
<td>No feedback if your calculation of Prescaler, Segment 1 and Segment 2 are correct.</td>
<td>The firmware calculates and reports the actual <a href="#Sample_Baud">Baudrate and Samplepoint</a> from your settings and if nominal / data settings match correctly.</td>
</tr>
<tr class="even">
<td>Pin BOOT0</td>
<td>Wrongly designed hardware with legacy firmware lets the adapter go into Firmware Update (DFU) mode <strong>alone</strong> when rebooting the computer. This really sucks!</td>
<td>As a workaround the firmware allows to disable processor pin BOOT0, so the adapter never enters boot mode, except you want it. See <a href="#Hardware">Hardware Misdesign</a></td>
</tr>
<tr class="odd">
<td>Enter DFU mode</td>
<td>Slcan: Not implemented<br />
Candlelight: Wrong implementation. Does not work on Windows</td>
<td>The computer software can switch the adapter into Firmware Update mode by command. A boot mode jumper or hardware switch are not needed anymore. See <a href="#Enter_DFU">Enter DFU Mode</a></td>
</tr>
<tr class="even">
<td>Multi-Channel Adapters</td>
<td>Slcan: Not supported<br />
Candlelight: Supported, but limited by inefficient USB transfer speed</td>
<td>Full support of multi-channel adapters. Each channel creates it's own USB interface, so each channel can be opened independently by another application on Windows/Linux. See <a href="#Multi_Channel">Multi Channel Adapters</a></td>
</tr>
<tr class="odd">
<td>CAN Bridge</td>
<td>Not available</td>
<td>Adapters with multiple CAN channels can act as a CAN bridge that automatically forwards packets to another CAN channel configurable with 20 filters. See <a href="#Bridge">CAN Bridge</a></td>
</tr>
<tr class="even">
<td>Read / Write Flash Memory</td>
<td>Not available</td>
<td>The firmware occupies only a small part of the processor's flash memory. You can write your own data into the free space and read it back. See <a href="#RW_Flash">Read/Write Flash Memory</a></td>
</tr>
<tr class="odd">
<td>Future Expansions</td>
<td>Slcan: Possible<br />
Candlelight: Geschwister Schneider designed a totally inflexible protocol that makes future expansions impossible.</td>
<td>The ElmüSoft protocol has been designed to be flexible and expandable. New features can be added easily in the future (e.g. LIN bus).</td>
</tr>
<tr class="even">
<td>Software Support</td>
<td>Any legacy software: SavvyCAN, gs_usb, can-utils, ttyACM, SocketCAN, python-can, etc. Legacy software also works with the new ElmüSoft firmware in legacy mode.</td>
<td><a href="#HUD_ECU_Hacker">HUD ECU Hacker</a> and the C++, C# and Python <a href="candlelight.md#Demo_Application">Demo Applications</a> for Windows and Linux switch the adapter into ElmüSoft mode and fully support the new features.</td>
</tr>
<tr class="odd">
<td>Firmware Update</td>
<td>Extremely clumsy on Windows with the ugly ST Cube Programmer. Many legacy Github projects do not offer pre-compiled binary files for download.</td>
<td>Windows: Ultra easy firmware update with one click in the <a href="#Firmware_Updater">Firmware Programmer</a><br />
Linux: Easy with <code>dfu-util</code>. See <a href="firmware-development.md#Compiling">Firmware Upload</a></td>
</tr>
<tr class="even">
<td>Sourcecode</td>
<td>Sloppy code without comments.</td>
<td>You get very clean <a href="firmware-development.md#Source_Code">Firmware Sourcecode</a> and three <a href="candlelight.md#Demo_Application">ready-to-use classes</a> for host software in C++, C# and Python for Windows and Linux with plenty of detailed comments.</td>
</tr>
</tbody>
</table>

<a name="Adapters"></a>

## CANable v1.0 Adapters

The older CANable 1.0 adapters with STM32**F**xxx processors are not supported by this firmware.

They are obsolete. They do not support CAN FD.

You can buy a modern WeActStudio v2 adapter for \$9 US. There is no reason to struggle with legacy hardware.

## CANable v2.0 Adapters

The newer CANable 2.0 / CANable 2.0 Pro adapters with STM32**G**xxx processors support CAN FD with up to 5, 8 or 10 Mbaud.

The majority of adapters listed below completely isolate the CAN side from the USB side. Several adapters use these chips:

- The ADM3050E is an isolated CAN Transceiver ([Datasheet](images/Datasheet%20ADM3050E%20Isolated%20CAN%20Transceiver.pdf))
- The B05050S-1WR3 is an isolated DC-DC Converter ([Datasheet](images/Datasheet%20Hi-Link%20B05050S-1WR3%20Isolated%20DC-DC%20Converter.pdf)).

Most adapters have a **switch** that can connect a 120 Ω **termination resistor** to CAN bus. See chapter [CAN Hardware](#CAN_Hardware).

When you connect to the CAN bus of a **vehicle** you must turn this resistor **OFF**.

When you make tests between 2 adapters on your **desk** you must turn the resistors **ON** in both adapters.

<a name="Multiboard"></a>

## Multiboard Adapters

<table data-cellpadding="0" data-cellspacing="0">
<colgroup>
<col style="width: 20%" />
<col style="width: 20%" />
<col style="width: 20%" />
<col style="width: 20%" />
<col style="width: 20%" />
</colgroup>
<tbody>
<tr class="odd">
<td><table class="TblImage">
<tbody>
<tr class="odd">
<td style="text-align: center;"><strong>MKS Makerbase</strong></td>
</tr>
<tr class="even">
<td style="text-align: center;"><img src="images/Adapter%20MKS%20Makerbase.jpg" width="219" height="90" alt="CANable - MKS Makerbase, Openlight Labs Adapter" /></td>
</tr>
<tr class="odd">
<td class="Center" style="text-align: center;"><a href="images/Adapter%20MKS%20Makerbase.jpg">Show full size</a></td>
</tr>
</tbody>
</table></td>
<td> </td>
<td><table class="TblImage">
<tbody>
<tr class="odd">
<td style="text-align: center;"><strong>MKS Makerbase</strong></td>
</tr>
<tr class="even">
<td style="text-align: center;"><img src="images/Board%20MKS%20Makerbase.jpg" width="239" height="90" alt="CANable - MKS Makerbase CANable board" /></td>
</tr>
<tr class="odd">
<td class="Center" style="text-align: center;"><a href="images/Board%20MKS%20Makerbase.jpg">Show full size</a></td>
</tr>
</tbody>
</table></td>
<td> </td>
<td><table class="TblImage">
<tbody>
<tr class="odd">
<td style="text-align: center;"><strong>Walfront</strong></td>
</tr>
<tr class="even">
<td style="text-align: center;"><img src="images/Adapter%20Walfront.jpg" width="188" height="90" alt="CANable - Walfontboard" /></td>
</tr>
<tr class="odd">
<td class="Center" style="text-align: center;"><a href="images/Adapter%20Walfront.jpg">Show full size</a></td>
</tr>
</tbody>
</table></td>
</tr>
</tbody>
</table>

Several Chinese and Japanese companies sell different adapters like: [MKS Makerbase](https://www.aliexpress.com/w/wholesale-canable-makerbase.html),  [Walfront](https://www.amazon.com/stores/page/30F46664-11EA-472C-988F-83CF9CBF201D),  [DSD Tech](https://www.amazon.com/stores/page/3984B7CC-592B-422B-8F53-9C4C23C7AEC9).

These cheap boards have no quartz. The RC oscillator in the processor has only a precision of 1%.

The MKS Makerbase adapter (see [details](#Firmware_Updater)) supports CAN traffic up to **10 Mega baud**.

I asked **MKS Makerbase** to send me a diagram of their adapter, but they never answer on none of their email addresses.

<a name="Jhoinrch"></a>

## Jhoinrch RH02 Plus / Elite

<table>
<colgroup>
<col style="width: 33%" />
<col style="width: 33%" />
<col style="width: 33%" />
</colgroup>
<tbody>
<tr class="odd">
<td><table class="TblImage">
<tbody>
<tr class="odd">
<td style="text-align: center;"><strong>RH02 Plus</strong></td>
</tr>
<tr class="even">
<td style="text-align: center;"><img src="images/Adapter%20Jhoinrch%20RH02%20Plus.jpg" width="239" height="90" alt="CANable - Jhoinrch RH02" /></td>
</tr>
<tr class="odd">
<td class="Center" style="text-align: center;"><a href="images/Adapter%20Jhoinrch%20RH02%20Plus.jpg">Show full size</a></td>
</tr>
</tbody>
</table></td>
<td> </td>
<td><table class="TblImage">
<tbody>
<tr class="odd">
<td style="text-align: center;"><strong>RH02 Elite</strong></td>
</tr>
<tr class="even">
<td style="text-align: center;"><img src="images/Adapter%20Jhoinrch%20RH02%20Elite.jpg" width="239" height="90" alt="CANable - Jhoinrch RH02" /></td>
</tr>
<tr class="odd">
<td class="Center" style="text-align: center;"><a href="images/Adapter%20Jhoinrch%20RH02%20Elite.jpg">Show full size</a></td>
</tr>
</tbody>
</table></td>
</tr>
</tbody>
</table>

[Jhoinrch](https://jhoinrch.net) in China is the first company that uses my CANable 2.5 as stock firmware for their [RH02 adapters](https://www.amazon.com/stores/Jhoinrch/page/BEC6FB30-6DA6-421E-80B6-1904FA0C0783).

The **Plus** and the **Elite** adapters (see [details](#Firmware_Updater)) have a STM32G431 processor and since 2026 also a 25 MHz quartz.

Here you can download the [diagram](images/Diagram%20CANable%20Jhoinrch%20RH02%20Elite.pdf) of the RH02 Elite (PDF).

<a name="DSD-Tech"></a>

## DSD Tech SH-C31

<table>
<colgroup>
<col style="width: 33%" />
<col style="width: 33%" />
<col style="width: 33%" />
</colgroup>
<tbody>
<tr class="odd">
<td><table class="TblImage">
<tbody>
<tr class="odd">
<td style="text-align: center;"><strong>SH-C31A</strong></td>
</tr>
<tr class="even">
<td style="text-align: center;"><img src="images/Adapter%20DSD-Tech%2031A.jpg" width="189" height="90" alt="CANable - DSD-Tech" /></td>
</tr>
<tr class="odd">
<td class="Center" style="text-align: center;"><a href="images/Adapter%20DSD-Tech%2031A.jpg">Show full size</a></td>
</tr>
</tbody>
</table></td>
<td> </td>
<td><table class="TblImage">
<tbody>
<tr class="odd">
<td style="text-align: center;"><strong>SH-C31G</strong></td>
</tr>
<tr class="even">
<td style="text-align: center;"><img src="images/Adapter%20DSD-Tech%2031G.jpg" width="113" height="90" alt="CANable - DSD-Tech" /></td>
</tr>
<tr class="odd">
<td class="Center" style="text-align: center;"><a href="images/Adapter%20DSD-Tech%2031G.jpg">Show full size</a></td>
</tr>
</tbody>
</table></td>
</tr>
</tbody>
</table>

[DSD-Tech](https://www.amazon.com/stores/page/3984B7CC-592B-422B-8F53-9C4C23C7AEC9) in China uses my CANable 2.5 as stock firmware for their newer adapters (see [details](#Firmware_Updater)).

They publish the schematic, open source PCB layout, datasheet and a manual of all their adapters on [Github](https://github.com/dsdtech-official/can-adapters).

<a name="WeActStudioV1"></a>

## WeActStudio USB2CANFD v1

|                                                                                                        |
|--------------------------------------------------------------------------------------------------------|
| <img src="images/Adapter%20WeActStudioV1.jpg" width="155" height="90" alt="CANable - Jhoinrch RH02" /> |
| [Show full size](images/Adapter%20WeActStudioV1.jpg)                                                   |

The [WeActStudio](https://www.aliexpress.com/store/910567080) USB2CANFD v1 is a cheap (see [details](#Firmware_Updater)) and small (4 x 2 cm) adapter with STM32G0B1 processor.

They have published the [diagram](images/Diagram%20WeActStudio%20USB2CANFD%20v1.pdf) (PDF).

The hardware is OK, but the CAN clock is only 60 MHz, which limits the available [samplepoints](#Sample_Baud) for CAN FD.

Do not buy the v1 adapter. Buy the new v2 adapter instead.

WeActStudio installs a fix 'firmware updater' in the flash memory although the processor has a factory bootloader.

They force you to use their **proprietary software** for flashing, which is only for Windows.

You can only upload a firmware after using another proprietary software that converts it into an **FPK file**.

Additionally your firmware must be **compiled** to work with their proprietary 'firmware updater'.

They even prohibit to remove their 'firmware updater' because they have disabled the **bootloader pin**.

And on top of this they put a useless **write protection** and a **read protection** on this 'firmware updater'.

They programmed the processor to **erase** the entire flash memory when the read protection is turned off.

WeActStudio sells you a **crippled adapter**. They do not allow you to chose which firmware you want to use.

There is **no easy way** to remove their 'firmware updater' and the several protections and to enable pin BOOT0.

They force you to buy a **ST-Link adapter**, solder 4 pins to the board, install the STM **Cube Programmer**,

which is a monster of of 1.5 GB and manually manipulate the **option bytes** which is risky.

Cube Programmer is a garbage that mostly does not connect to the adapter without even showing an error message.

But you are lucky: The HUD ECU Hacker [Firmware Programmer](#Firmware_Updater) removes all this WeAct stuff with **one click**.

To achieve this I had to write a firmware that I upload with the **Y-Modem** protocol through their firmware updater.

My 'ElmüSoft Restore Adapter' firmware removes all this crap and leaves a clean and unprotected flash memory.

Just click the button **Enter DFU Mode**, then you can upload the CANable 2.5 firmware via DFU protocol.

<a name="WeActStudioV2"></a>

## WeActStudio USB2CANFD v2

|                                                                                                        |
|--------------------------------------------------------------------------------------------------------|
| <img src="images/Adapter%20WeActStudioV2.jpg" width="189" height="90" alt="CANable - Jhoinrch RH02" /> |
| [Show full size](images/Adapter%20WeActStudioV2.jpg)                                                   |

The successor USB2CANFD version 2 is cheap (see [details](#Firmware_Updater)) and has a STM32G431 processor.

It has a BOOT0 button and a correctly designed hardware. You will have no problems with this board.

WeActStudio has published the [diagram](images/Diagram%20WeActStudio%20USB2CANFD%20v2.pdf) (PDF).

<a name="Oleksii"></a>

## Oleksii CAN-Module Dual

<table>
<colgroup>
<col style="width: 33%" />
<col style="width: 33%" />
<col style="width: 33%" />
</colgroup>
<tbody>
<tr class="odd">
<td><table class="TblImage">
<tbody>
<tr class="odd">
<td style="text-align: center;"><strong>Solo</strong></td>
</tr>
<tr class="even">
<td style="text-align: center;"><img src="images/Adapter%20Oleksii%20Solo.jpg" width="216" height="90" alt="CANable - Jhoinrch RH02" /></td>
</tr>
<tr class="odd">
<td class="Center" style="text-align: center;"><a href="images/Adapter%20Oleksii%20Solo.jpg">Show full size</a></td>
</tr>
</tbody>
</table></td>
<td> </td>
<td><table class="TblImage">
<tbody>
<tr class="odd">
<td style="text-align: center;"><strong>Dual</strong></td>
</tr>
<tr class="even">
<td style="text-align: center;"><img src="images/Adapter%20Oleksii%20Dual.jpg" width="200" height="90" alt="CANable - Jhoinrch RH02" /></td>
</tr>
<tr class="odd">
<td class="Center" style="text-align: center;"><a href="images/Adapter%20Oleksii%20Dual.jpg">Show full size</a></td>
</tr>
</tbody>
</table></td>
</tr>
</tbody>
</table>

Can-Module from Oleksii in Ukraine uses my CANable 2.5 as stock firmware for the [Dual Channel Adapter](https://can-module.com/#dual).

It offers 2 CAN channels, has a STM32G473 processor and a 8 MHz quartz (see [details](#Firmware_Updater)).

It is a naked board without enclosure. Please read chapter [Multi Channel Aadpters](#Multi_Channel).

ATTENTION:

This adapter has a severe hardware **design error**. After updating the firmware it will always be in **DFU mode**.

Read the next chapter.

<a name="Hardware"></a>

## Hardware Misdesign

A correctly designed USB adapter should work immediately when you plug in the USB cable.

But some adapters with STM32**G4**xx processor may enter **DFU Mode** alone. Then you see in Control Panel:

<img src="images/STM%20Device%20in%20DFU%20Mode.png" class="Img" width="208" height="38" />

'ST Microelectronics Device in DFU (Device Firmware Upgrade) Mode' is also called **Bootloader Mode**.

In Boot Mode the processor runs it's internal factory bootloader and is ready to receive a **firmware update**.

In Boot Mode only the power LED is on.

To switch your adapter to **CAN bus mode** try to disconnect the USB cable, wait 5 seconds and reconnect.

If this does not work (Oleksii adapters) you must use the [Firmware Programmer](#Firmware_Updater) to disable pin BOOT0.

In a correctly designed hardware the boot mode should only be enabled when the Boot Mode **jumper** is set.

But the cheap version of the STM32G4xx processor (LQFP48) has only a limited amount of pins.

ST Microelectronics offers only 2 options for the CAN Rx and Tx pins, which are both not useful:

1.) Pins PA11 and PA12 could be configured for CAN bus, but they are already occupied with USB.

2.) So the only other option must be used: pins PB8 and PB9. But pin PB8 is also the **BOOT0** pin.

This is an extremely stupid processor design.

<table>
<colgroup>
<col style="width: 50%" />
<col style="width: 50%" />
</colgroup>
<tbody>
<tr class="odd">
<td><table class="TblImage">
<tbody>
<tr class="odd">
<td style="text-align: center;"><strong>Wrong Hardware</strong></td>
</tr>
<tr class="even">
<td style="text-align: center;"><img src="images/Hardware%20Design%20Wrong.png" width="147" height="90" alt="STM32G4xx Wrong Hardware Design" /></td>
</tr>
<tr class="odd">
<td class="Center" style="text-align: center;"><a href="images/Hardware%20Design%20Wrong.png">Show full size</a></td>
</tr>
</tbody>
</table></td>
<td><table class="TblImage">
<tbody>
<tr class="odd">
<td style="text-align: center;"><strong>Correct Hardware</strong></td>
</tr>
<tr class="even">
<td style="text-align: center;"><img src="images/Hardware%20Design%20Correct.png" width="118" height="90" alt="STM32G4xx Correct Hardware Design" /></td>
</tr>
<tr class="odd">
<td class="Center" style="text-align: center;"><a href="images/Hardware%20Design%20Correct.png">Show full size</a></td>
</tr>
</tbody>
</table></td>
</tr>
</tbody>
</table>

When the pin **BOOT0** is High during power ON the processor goes into **Bootloader Mode**.

To avoid this the hardware must assure that the CAN Rx pin is Low when the processor is reset.

Therefore some adapters use 2 transistors to delay the power supply for the CAN transceiver.

In the adapters from MKS Makerbase this delay is far to long.

The consequence is that short interruptions of the 5V USB power will immediately enter Boot Mode.

This happens when you merely move the USB plug a little bit or when you **reboot** the computer.

During a reboot the mainboard interrupts the USB power supply for a short time.

This misdesign **really sucks**. Therefore my CANable 2.5 firmware offers a solution: You can **disable** the pin BOOT0.

The adapters from **Oleksii** are the worst: If you don't disable pin BOOT0 you cannot use them at all.

The adapters from **Jhoinrch** and **WeActStudio** have a more intelligent hardware design, they don't have this problem.

<a name="WebUpdater"></a>

## Official Firmware for STM32G431

The CANable adpters use an **open source** firmware that was first developed by **Geschwister Schneider**.

Later it was adapted on **Github** to multiple processors and CAN FD support was added.

There are 2 versions: CANable 1.0 for older processors and version 2.0 with CAN FD support.

A big problem is the **low quality** and **low speed** of the officially available firmware.

Here you see the web updater on canable.io that offers 2 different firmware types.

<table>
<colgroup>
<col style="width: 100%" />
</colgroup>
<tbody>
<tr class="odd">
<td><table class="TblImage">
<tbody>
<tr class="odd">
<td style="text-align: center;"><strong>canable.io   Web Updater</strong></td>
</tr>
<tr class="even">
<td style="text-align: center;"><img src="images/Canable.io%20Firmware%20Update.png" width="335" height="120" alt="Official CANable firmware update" /></td>
</tr>
<tr class="odd">
<td class="Center" style="text-align: center;"><a href="images/Canable.io%20Firmware%20Update.png">Show full size</a></td>
</tr>
</tbody>
</table></td>
</tr>
</tbody>
</table>

This web updater works only in Chrome and requires that you install a driver which gives a website access to your USB devices.

I would never do that. This opens a security hole.

<a name="Slcan_Protocol"></a>

## Slcan Protocol

When you connect a CANable with Slcan firmware a **COM port** will appear on Windows.

The entire communcation with CAN bus is transferred as **ASCII** characters.

This is a highly **inefficient** way to transmit binary data over a USB cable.

For each byte that you send to CAN bus two bytes must be transferred over USB.

The USB speed is limited to 12 Mbit/s but CAN bus can reach speeds up to 10 Mbaud.

The only advantage of the Slcan protocol is that it is **simple**.

There are even people who send commands manually to the adapter in Teraterm.

Slcan is for people who play around with CAN bus at the **hobby** level.

But Slcan is **slow** and not recommended for any professional use.

<a name="Candlelight_Protocol"></a>

## Candlelight Protocol

The Candlelight protocol sends **binary** data over USB and could theoretically make the best use of the USB speed.

But the official firmware from canable.io does not even implement **CAN FD**.

A correctly working Candlelight firmware for the **STM32G431** processor did not exist nowhere.

I'am the first one who releases a functional Candlelight firmware for the STM32G431.

And my Candlelight 2.5 firmware implements a new protocol that **optimizes USB data transfer** to the maximum.

However, my firmware is still 100% backward compatible with the legacy protocol.

<a name="Speed_Comparison"></a>

## USB Data Transfer Speed

**1.) Protocol Overhead:**

The following table compares the efficiency of different firmware versions receiving a CAN FD packet.

The payload in this example consists of a 29 bit CAN ID + 16 data bytes + flags = 21 byte.

|                                                                      |
|----------------------------------------------------------------------|
| 19F50C02: 00 01 02 03 04 05 06 07 08 09 0A 0B 0C 0D 0E 0F (FDF, BRS) |

| Firmware                    | Payload | Transferred over USB      | Efficiency         |
|-----------------------------|---------|---------------------------|--------------------|
| Legacy Official Slcan       | 21 byte | Payload x 2 + 2 = 44 byte | **48 %** (21 / 44) |
| ElmüSoft Slcan 2.5          | 21 byte | Payload x 2 + 2 = 44 byte | **48 %** (21 / 44) |
| Legacy Official Candlelight | 21 byte | CAN FD not implemented    | **0 %**            |
| ElmüSoft Candlelight 2.5    | 21 byte | Payload + 2 = 23 byte     | **91 %** (21 / 23) |

As you see the ElmüSoft Candlelight protocol has been highly optimized for the highest USB throughput.

**2.) USB Overhead:**

|                                                                                                                     |
|:-------------------------------------------------------------------------------------------------------------------:|
|                                             **USB Full Speed Transfer**                                             |
| <img src="images/USB%20FS%20Oscilloscope.png" width="252" height="100" alt="USB Full Speed Oscilloscope Capture" /> |
|                                [Show full size](images/USB%20FS%20Oscilloscope.png)                                 |

This oscilloscope capture and analysis has been created with the open source [Oszi Waveform Analyzer](https://netcult.ch/elmue/Oszi-Waveform-Analyzer).

USB requires sending an overhead of SYNC, DATA1, CRC, EOP, an ACK packet and 2 x inter-packet gap.

This USB overhead must always be sent, no matter how many payload data bytes the USB packet transfers.

| USB Payload       | USB Overhead | Transferred over USB | Efficiency         |
|-------------------|--------------|----------------------|--------------------|
| 1 byte  =   8 bit | 60 bits      | 68 bits (8 + 60)     | **11%** (8 / 68)   |
| 4 bytes = 32 bit  | 60 bits      | 92 bits (32 + 60)    | **34%** (32 / 92)  |
| 8 bytes = 64 bit  | 60 bits      | 124 bits (64 + 60)   | **51%** (64 / 124) |

The larger the payload, the better becomes the USB troughput.

The ElmüSoft protocol improves USB speed by sending as much as possible frames in one **BLOB** (Binary Large Object).

The new Candlelight protocol can pack up to 250 frames with up to 2048 byte into one USB blob.

Blobs are only sent at very high CAN speeds if there are multiple frames waiting in the USB FIFO.

Speed Tests show that the ElmüSoft Candlelight protocol transfers **3 times more CAN traffic** than legacy Candlelight.

You can use the [Busload Demo](candlelight.md#Busload_Demo) in C++, C# or Python that generates 100% busload and maximum USB traffic.

<a name="Legacy_Installation"></a>

## Legacy Candlelight Installation not working

When you connect a CANable with Candlelight firmware, Windows should install the **WinUSB** driver automatically.

This works only if the firmware responds correctly to the **Microsoft OS descriptor** request.

Windows asks the firmware which driver it needs and the firmware tells Windows that it needs a WinUSB driver.

As simple as this is, you will not find any official firmware where this is implemented 100% correctly.

And the official firmware from canable.io is even such a **crap** that no driver is installed at all.

[Many people have complained](https://github.com/HubertD/cangaroo/issues/11) about this problem, but nobody ever cared to fix the many **ugly bugs** during six years.

This was another reason why I had to write a new firmware.

When you upload the new Candlelight 2.5 firmware from ElmüSoft, Windows will **instantly** install 2 drivers.

This happens so fast that you don't even notice it. There will be no window telling you that a driver is installed.

Windows installs the driver invisibly in the background in one second.

<a name="Ms_OS_Descriptor"></a>

## Microsoft OS Descriptor Request

My new Candlelight 2.5 firmware is the first Candlelight firmware that **works 100% correctly** on Windows.

Now you can test this on your own: Open your adapter with HUD ECU Hacker and you see all details in the Trace pane.

HUD ECU Hacker sends the Microsoft OS descriptor requests to the adapter and **shows the adapter responses**.

There are 3 requests that the adapter must answer correctly for 2 interfaces.

**1.)**

Here you see the correct response of the CANable 2.5 firmware:

|                                                                                                                       |
|-----------------------------------------------------------------------------------------------------------------------|
| String ID: 0xEE, Signature: "MSFT100", VendorCode: 0x20                                                               |
| Interface: 0, Version: 1.00, MS Compatible ID: "USB\MS_COMP_WINUSB"                                                   |
| Interface: 1, Version: 1.00, MS Compatible ID: "USB\MS_COMP_WINUSB"                                                   |
| Interface: 0, Property: "DeviceInterfaceGUIDs", Type: MultiString, Data: "{c15b4308-04d3-11e6-b3ea-6057189e6443}\0\0" |
| Interface: 1, Property: "DeviceInterfaceGUIDs", Type: MultiString, Data: "{c25b4308-04d3-11e6-b3ea-6057189e6443}\0\0" |

**Interface 0** is the Candlelight interface and **Interface 1** is the DFU Firmware Update interface.

Both interfaces need a unique identifier (GUID) so Windows can install a driver for each interface.

**2.)**

This is the response of a legacy Candlelight 1.0 firmware that does not have a version number:

|                                                                                                                        |
|------------------------------------------------------------------------------------------------------------------------|
| String ID: 0xEE, Signature: "MSFT100", VendorCode: 0x20                                                                |
| Interface: 0, Version: 1.00, MS Compatible ID: "USB\MS_COMP_WINUSB"                                                    |
| Interface: 1, Version: 1.00, MS Compatible ID: "USB\MS_COMP_WINUSB"                                                    |
| Interface: 0, Property: "DeviceInterfaceGUIDs", Type: MultiString, Data: "{c15b4308-04d3-11e6-b3ea-6057189e6443}\0\0"  |
| Interface: 1, Error requesting MS OS Extended Properties descriptor.                                                   |
| The device has a buggy firmware. The driver for the firmware update (DFU) interface cannot be installed automatically. |

**3.)**

And the worst is the Candlelight firmware **ba6b1dd** from the canable.io [Web Updater](#WebUpdater).

No driver is installed at all because the firmware does not respond to the MS OS descriptor request. This firmware is **garbage**.

<a name="Zadig"></a>

## Zadig

The consequence using this buggy canable.io firmware is that Windows cannot install the WinUSB driver.

In internet people were told to use Zadig as a workaround to force a driver installation for this buggy firmware.

But Zadig is **garbage** software, that installs the driver with a totally wrong random GUID into the registry.

If the adapter is not installed with the correct Candlelight GUID `c15b4308-04d3-11e6-b3ea-6057189e6443` it will not be found.

Any CAN software will tell you that no adapter is connected if it is installed with a wrong GUID.

If you have corrupted your registry by using Zadig, HUD ECU Hacker can help you: Start the **Firmware Programmer**.

It will check all registry entries of connected Candlelight devices and it will **fix registry errors** automatically.

|                                                                                                         |
|:-------------------------------------------------------------------------------------------------------:|
|                                     **Driver Registry Correction**                                      |
| <img src="images/Zadig%20Error.png" width="189" height="100" alt="Zadig creates regsitry corruption" /> |
|                               [Show full size](images/Zadig%20Error.png)                                |

**Never** use Zadig! It will screw up your registry.

With the new Candlelight firmware 2.5 Windows will install the WinUSB driver automatically and correctly.

<a name="Firmware_Updater"></a>

## The new Firmware Programmer

[HUD ECU Hacker](https://netcult.ch/elmue/HUD%20ECU%20Hacker) has a built-in **Firmware Programmer** for all STM32 processors, also for legacy CANable 1.0

<table>
<colgroup>
<col style="width: 33%" />
<col style="width: 33%" />
<col style="width: 33%" />
</colgroup>
<tbody>
<tr class="odd">
<td><table class="TblImage">
<tbody>
<tr class="odd">
<td style="text-align: center;"><strong>HUD ECU Hacker</strong></td>
</tr>
<tr class="even">
<td style="text-align: center;"><img src="images/HudEcuHacker%20Update%20CANable%20Firmware.png" width="178" height="150" alt="HUD ECU Hacker - CANAble Firmware Update" /></td>
</tr>
<tr class="odd">
<td class="Center" style="text-align: center;"><a href="images/HudEcuHacker%20Update%20CANable%20Firmware.png">Show full size</a></td>
</tr>
</tbody>
</table></td>
<td> </td>
<td><table class="TblImage">
<tbody>
<tr class="odd">
<td style="text-align: center;"><strong>Firmware Programmer</strong></td>
</tr>
<tr class="even">
<td style="text-align: center;"><img src="images/CANable%20STM32%20Firmware%20Updater.png" width="178" height="150" alt="HUD ECU Hacker - CANAble Firmware Update" /></td>
</tr>
<tr class="odd">
<td class="Center" style="text-align: center;"><a href="images/CANable%20STM32%20Firmware%20Updater.png">Show full size</a></td>
</tr>
</tbody>
</table></td>
</tr>
</tbody>
</table>

<a name="FirmwareVersions"></a>

After installing HUD ECU Hacker you can chose between the following CANable 2.5 firmware versions.

**IMPORTANT:** If you don't find your adapter in this table but you find an identical photo, then try this firmware.

Some adapters (e.g. Walfront) are sold by many companies under **different brand names**.

<table class="DataTable FirmwareTable" style="width:100%;">
<colgroup>
<col style="width: 10%" />
<col style="width: 10%" />
<col style="width: 10%" />
<col style="width: 10%" />
<col style="width: 10%" />
<col style="width: 10%" />
<col style="width: 10%" />
<col style="width: 10%" />
<col style="width: 10%" />
<col style="width: 10%" />
</colgroup>
<thead>
<tr class="header">
<th>Adapter</th>
<th>Photo</th>
<th>Quartz</th>
<th>CAN<br />
Clock</th>
<th>CAN<br />
Channels</th>
<th>LED<br />
Pins</th>
<th>BOOT0<br />
Pin</th>
<th>CAN Chip</th>
<th>Price</th>
<th>Firmware File Names</th>
</tr>
</thead>
<tbody>
<tr class="odd">
<td rowspan="2"><a href="https://weactstudio.aliexpress.com/store/910567080/pages/all-items.html?SearchText=can+bus+analyzer">WeAct Sudio</a><br />
USB2CANFD v1<br />
<strong>deprecated</strong></td>
<td rowspan="2"><a href="images/Adapter%20WeActStudioV2.jpg">📷</a></td>
<td rowspan="2">16 MHz</td>
<td rowspan="2" class="Red">60 MHz</td>
<td rowspan="2">Single</td>
<td rowspan="2">A1,A0</td>
<td rowspan="2">OK</td>
<td rowspan="2">SIT 1044<br />
5 Mbaud<br />
isolated</td>
<td rowspan="2">$9</td>
<td>STM32G<strong>0B1</strong>-Slcan2.5-WeActSudioV1.dfu</td>
</tr>
<tr class="even">
<td>STM32G<strong>0B1</strong>-Candlelight2.5-WeActSudioV1.dfu</td>
</tr>
<tr class="odd">
<td rowspan="2"><a href="https://weactstudio.aliexpress.com/store/910567080/pages/all-items.html?SearchText=can+bus+analyzer">WeAct Sudio</a><br />
USB2CANFD v2</td>
<td rowspan="2"><a href="images/Adapter%20WeActStudioV2.jpg">📷</a></td>
<td rowspan="2">16 MHz</td>
<td rowspan="2">160 MHz</td>
<td rowspan="2">Single</td>
<td rowspan="2">A1,A0</td>
<td rowspan="2">OK</td>
<td rowspan="2">CA-IS2062<br />
5 Mbaud<br />
isolated</td>
<td rowspan="2">$9</td>
<td>STM32G431-Slcan2.5-WeActSudioV2.dfu</td>
</tr>
<tr class="even">
<td>STM32G431-Candlelight2.5-WeActSudioV2.dfu</td>
</tr>
<tr class="odd">
<td rowspan="2"><a href="https://www.aliexpress.com/w/wholesale-canable-makerbase.html">MKS<br />
Makerbase</a></td>
<td rowspan="2"><a href="images/Adapter%20MKS%20Makerbase.jpg">📷</a></td>
<td rowspan="2" class="Red">None</td>
<td rowspan="2">160 MHz</td>
<td rowspan="2">Single</td>
<td rowspan="2">A0,A15</td>
<td rowspan="2">Bad</td>
<td rowspan="2">ADM 3050<br />
10 Mbaud<br />
isolated</td>
<td rowspan="2">$12</td>
<td>STM32G431-Slcan2.5-Multiboard.dfu</td>
</tr>
<tr class="even">
<td>STM32G431-Candlelight2.5-Multiboard.dfu</td>
</tr>
<tr class="odd">
<td rowspan="2"><a href="https://www.amazon.com/stores/page/3984B7CC-592B-422B-8F53-9C4C23C7AEC9">DSD Tech</a><br />
SH-C31A<br />
SH-C31B</td>
<td rowspan="2"><a href="images/Adapter%20DSD-Tech%2031A.jpg">📷</a></td>
<td rowspan="2" class="Red">None</td>
<td rowspan="2">160 MHz</td>
<td rowspan="2">Single</td>
<td rowspan="2">A0,A15</td>
<td rowspan="2">Bad</td>
<td rowspan="2">TJA 1051<br />
5 Mbaud<br />
<strong>not isolated</strong></td>
<td rowspan="2">$17</td>
<td>STM32G431-Slcan2.5-Multiboard.dfu</td>
</tr>
<tr class="even">
<td>STM32G431-Candlelight2.5-Multiboard.dfu</td>
</tr>
<tr class="odd">
<td rowspan="2"><a href="https://www.amazon.com/stores/page/3984B7CC-592B-422B-8F53-9C4C23C7AEC9">DSD Tech</a><br />
SH-C31G</td>
<td rowspan="2"><a href="images/Adapter%20DSD-Tech%2031G.jpg">📷</a></td>
<td rowspan="2" class="Red">None</td>
<td rowspan="2">160 MHz</td>
<td rowspan="2">Single</td>
<td rowspan="2">A0,A15</td>
<td rowspan="2" class="Red">Worst</td>
<td rowspan="2">TJA 1051<br />
5 Mbaud<br />
isolated</td>
<td rowspan="2">$25</td>
<td>STM32G431-Slcan2.5-Multiboard.dfu</td>
</tr>
<tr class="even">
<td>STM32G431-Candlelight2.5-Multiboard.dfu</td>
</tr>
<tr class="odd">
<td rowspan="2"><a href="https://www.amazon.com/stores/Jhoinrch/page/BEC6FB30-6DA6-421E-80B6-1904FA0C0783">Jhoinrch</a><br />
RH02 Plus</td>
<td rowspan="2"><a href="images/Adapter%20Jhoinrch%20RH02%20Plus.jpg">📷</a></td>
<td rowspan="2">25 MHz<br />
since 2026</td>
<td rowspan="2">160 MHz</td>
<td rowspan="2">Single</td>
<td rowspan="2">A0,A15</td>
<td rowspan="2">OK</td>
<td rowspan="2">SIT 1051<br />
5 Mbaud<br />
<strong>not isolated</strong></td>
<td rowspan="2">$20</td>
<td>STM32G431-Slcan2.5-Jhoinrch.dfu</td>
</tr>
<tr class="even">
<td>STM32G431-Candlelight2.5-Jhoinrch.dfu</td>
</tr>
<tr class="odd">
<td rowspan="2"><a href="https://www.amazon.com/stores/Jhoinrch/page/BEC6FB30-6DA6-421E-80B6-1904FA0C0783">Jhoinrch</a><br />
RH02 Elite</td>
<td rowspan="2"><a href="images/Adapter%20Jhoinrch%20RH02%20Elite.jpg">📷</a></td>
<td rowspan="2">25 MHz<br />
since 2026</td>
<td rowspan="2">160 MHz</td>
<td rowspan="2">Single</td>
<td rowspan="2">A0,A15</td>
<td rowspan="2">OK</td>
<td rowspan="2">ADM 3050<br />
10 Mbaud<br />
isolated</td>
<td rowspan="2">$28</td>
<td>STM32G431-Slcan2.5-Jhoinrch.dfu</td>
</tr>
<tr class="even">
<td>STM32G431-Candlelight2.5-Jhoinrch.dfu</td>
</tr>
<tr class="odd">
<td rowspan="2"><a href="https://www.amazon.com/stores/page/30F46664-11EA-472C-988F-83CF9CBF201D">Walfront</a> with<br />
431 processor<br />
<strong>naked board</strong></td>
<td rowspan="2"><a href="images/Adapter%20Walfront.jpg">📷</a></td>
<td rowspan="2" class="Red">None</td>
<td rowspan="2">160 MHz</td>
<td rowspan="2">Single</td>
<td rowspan="2">A0,A15</td>
<td rowspan="2">Bad</td>
<td rowspan="2">TJA 1051<br />
5 Mbaud<br />
<strong>not isolated</strong></td>
<td rowspan="2">$12</td>
<td>STM32G431-Slcan2.5-Multiboard.dfu</td>
</tr>
<tr class="even">
<td>STM32G431-Candlelight2.5-Multiboard.dfu</td>
</tr>
<tr class="odd">
<td rowspan="2"><a href="https://www.amazon.com/stores/page/30F46664-11EA-472C-988F-83CF9CBF201D">Walfront</a> with<br />
473 processor<br />
<strong>naked board</strong></td>
<td rowspan="2"><a href="images/Adapter%20Walfront.jpg">📷</a></td>
<td rowspan="2"><strong>None</strong></td>
<td rowspan="2">160 MHz</td>
<td rowspan="2">Single</td>
<td rowspan="2">A0,A15</td>
<td rowspan="2">Bad</td>
<td rowspan="2">TJA 1051<br />
5 Mbaud<br />
<strong>not isolated</strong></td>
<td rowspan="2">$12</td>
<td>STM32G473-Slcan2.5-Multiboard.dfu</td>
</tr>
<tr class="even">
<td>STM32G473-Candlelight2.5-Multiboard.dfu</td>
</tr>
<tr class="odd">
<td rowspan="2"><a href="https://can-module.com/#solo">Oleksii Solo</a><br />
<strong>naked board</strong></td>
<td rowspan="2"><a href="images/Adapter%20Oleksii%20Solo.jpg">📷</a></td>
<td rowspan="2">8 MHz</td>
<td rowspan="2">160 MHz</td>
<td rowspan="2">Single</td>
<td rowspan="2">A5,A6</td>
<td rowspan="2" class="Red">Worst</td>
<td rowspan="2">TJA 1044<br />
5 Mbaud<br />
isolated</td>
<td rowspan="2">$20</td>
<td>STM32G431-Slcan2.5-OleksiiSolo.dfu</td>
</tr>
<tr class="even">
<td>STM32G431-Candlelight2.5-OleksiiSolo.dfu</td>
</tr>
<tr class="odd">
<td rowspan="2"><a href="https://can-module.com/#dual">Oleksii Dual</a><br />
<strong>naked board</strong></td>
<td rowspan="2"><a href="images/Adapter%20Oleksii%20Dual.jpg">📷</a></td>
<td rowspan="2">8 MHz</td>
<td rowspan="2">160 MHz</td>
<td rowspan="2">Dual</td>
<td rowspan="2">A5,A6<br />
A3,A4</td>
<td rowspan="2" class="Red">Worst</td>
<td rowspan="2">TJA 1044<br />
5 Mbaud<br />
isolated</td>
<td rowspan="2">$25</td>
<td>STM32G473-Slcan2.5-OleksiiDual.dfu</td>
</tr>
<tr class="even">
<td>STM32G473-Candlelight2.5-OleksiiDual.dfu</td>
</tr>
<tr class="odd">
<td rowspan="2"><a href="https://openlightlabs.com/collections/frontpage/products/canable-2-0">Openlight Labs</a><br />
<strong>sold out</strong></td>
<td rowspan="2"><a href="images/Adapter%20Openlightlabs.jpg">📷</a></td>
<td rowspan="2" class="Red">None</td>
<td rowspan="2">160 MHz</td>
<td rowspan="2">Single</td>
<td rowspan="2">B11,A15</td>
<td rowspan="2">Bad</td>
<td rowspan="2">TJA 1051<br />
5 Mbaud<br />
<strong>not isolated</strong></td>
<td rowspan="2" class="Red">$35</td>
<td>STM32G431-Slcan2.5-OpenlightLabs.dfu</td>
</tr>
<tr class="even">
<td>STM32G431-Candlelight2.5-OpenlightLabs.dfu</td>
</tr>
<tr class="odd">
<td rowspan="2"><a href="https://www.amazon.com/BIGTREETECH-Supports-Connection-Interface-Raspberry/dp/B0BVQQ82SP">Bigtreetech</a><br />
U2C v2<br />
for 3D printer</td>
<td rowspan="2"><a href="images/Adapter%20BigTreeTech%20U2C.jpg">📷</a></td>
<td rowspan="2">8 MHz</td>
<td rowspan="2" class="Red">60 MHz</td>
<td rowspan="2">Single</td>
<td rowspan="2" class="Red">No Rx,<br />
Tx LED's</td>
<td rowspan="2">OK</td>
<td rowspan="2">TJA 1050<br />
<strong>1 Mbaud<br />
not isolated</strong></td>
<td rowspan="2">$25</td>
<td>STM32G<strong>0B1</strong>-Slcan2.5-BigTreeTechU2C.dfu</td>
</tr>
<tr class="even">
<td>STM32G<strong>0B1</strong>-Candlelight2.5-BigTreeTechU2C.dfu</td>
</tr>
</tbody>
</table>

**BOOT0 Pin = OK** means that the hardware design does not require to disable pin BOOT0.

**BOOT0 Pin = Bad** means [wrong hardware design](#Hardware): pin BOOT0 must be disabled to avoid that the board goes into boot mode alone.

**BOOT0 Pin = Worst** means worst design: the board does not work at all if pin BOOT0 is not disabled by firmware.

**IMPORTANT:** All firmware DFU files are different.

Only one Slcan firmware and only one Candlelight firmware file matches your adapter.

If you upload the **wrong firmware** the adapter will work only partially or not at all.

The firmware is ready for the STM32G4xx serie and the STM32G0xx serie. It can be extended for other processors.

<table class="WarningTable" data-cellpadding="0" data-cellspacing="0">
<colgroup>
<col style="width: 100%" />
</colgroup>
<tbody>
<tr class="odd">
<td>The HUD ECU Hacker Firmware Programmer can flash any STM32 processor, also in older CANable 1.0 adapters.
Flashing the CANable is no risk. The processor has a hard-coded bootloader that cannot be destroyed.
When after connecting the USB cable the LED's are not blinking alternatingly, the firmware is not working.
This may happen after uploading the wrong firmware. In this case you can simply flash it again.
Therefore it is recommended to backup the stock firmware to disk before flashing.
With the button 'Download' you can store the current firmware into a DFU file.
This allows you to always revert the adapter to it's factory default.</td>
</tr>
</tbody>
</table>

The firmware programmer works with the [DfuSe file format](https://github.com/Elmue/CANable-2.5-firmware-Slcan-and-Candlelight/blob/main/Documentation/ST%20-%20UM0391%20-%20DfuSe%20File%20Format.pdf) that has been developed by ST Microelectronics.

Apart from the binary flash data the DFU file contains additional information like name, target, version, memory address,...

If you have other firmware formats, like **BIN**, **HEX** or **S19** you can copy them into the subfolder 'Firmware'.

The firmware programmer will convert the files automatically into DFU files that match the currently selected device.

The firmware programmer can also write the Option Bytes and the One Time Programmable memory. But this is only for experts.

When you click the button **Identify** the LED's on the CANable will blink, and with the next click they stop blinking.

This allows to distinguish with which adapter you are communicating if multiple adapters are connected at the same time.

The button **Disable pin Boot0** is a workaround for the annoying [hardware misdesign](#Hardware) of the STM32**G4**xx processors.

The processor will ignore the pin Boot0 and not enter bootloader mode alone when you only reboot the computer.

But this means that the processor will also NOT enter bootloader mode when you set the **Boot Mode jumper**.

You can easily revert this by clicking the button **Enter DFU mode**.

The firmware will first activate the pin Boot0 again before you can upload any other firmware.

The new CANable 2.5 firmware has a command to enter the **bootloader**.

This means with the new firmware you just click a button and don't need to put a jumper on the board.

<a name="Meaning_of_LEDs"></a>

## Meaning of the LED's

The **red Power LED** is connected to 5 Volt from USB. It cannot be controlled by the firmware. It is always On.

This table is for the MKS Makerbase adapter. Other companies may use different LED colors.

<table class="DataTable">
<colgroup>
<col style="width: 25%" />
<col style="width: 25%" />
<col style="width: 25%" />
<col style="width: 25%" />
</colgroup>
<thead>
<tr class="header">
<th>LED's</th>
<th>Meaning</th>
<th>LED's</th>
<th>Meaning</th>
</tr>
</thead>
<tbody>
<tr class="odd">
<td><img src="images/LED%20RG.gif" width="101" height="54" /></td>
<td>The adapter is ready and closed.</td>
<td><img src="images/LED%20R.gif" width="101" height="54" /></td>
<td>1.) The adapter is open: No CAN bus traffic.
2.) The adapter is in Firmware Update mode.
3.) The USB bus is suspended in sleep mode.</td>
</tr>
<tr class="even">
<td><img src="images/LED%20RxTraffic.gif" width="101" height="34" /></td>
<td>1.) The adapter is open: RX CAN bus traffic.
2.) The adapter is closed: USB command received.</td>
<td><img src="images/LED%20RGB.gif" width="101" height="34" /></td>
<td>The adapter is blocked after a severe error
buffer overflow or bus off.</td>
</tr>
<tr class="odd">
<td><img src="images/LED%20TxTraffic.gif" width="101" height="34" /></td>
<td>The adapter is open: TX CAN bus traffic.</td>
<td><img src="images/LED%20Blink.gif" width="101" height="34" /></td>
<td>1.) After Power-On both LED's flash alternatingly.
2.) Also when you click the button 'Identify'.</td>
</tr>
<tr class="even">
<td><img src="images/LED%20RxTxTraffic.gif" width="101" height="34" /></td>
<td>The adapter is open: RX+TX CAN bus traffic.</td>
<td colspan="2"></td>
</tr>
</tbody>
</table>

**NOTE:** The behaviour of the LED's has been fixed by ElmüSoft.

The legacy Slcan firmware did not show TX CAN bus traffic at all.

The legacy Candlelight firmware flashed the TX LED even if there was an error and the packet was never sent.

With the new CANable 2.5 firmware both LED's show exactly what is happening on CAN bus.

The **green TX LED** will only flash if a CAN packet has been sent **successfully** and acknowledged by the recipient.

The **blue RX LED** will always flash when a CAN packet was received even if the packet is blocked by a filter.

<a name="Cangaroo"></a>

## Cangaroo

People are told to use the Cangaroo software to connect to their CANable.

But the developer of Cangaroo was not able to **calculate** the settings for any given baudrate / samplepoint combination.

Instead he implemented hard-coded tables only for processors with 16 Mhz, 48 MHz and 170 MHz **clock**.

Cangaroo gives you very **few options** for CAN bus baudrates and much less options for the samplepoint.

When you connect an adapter with any other clock (for example 160 MHz) you cannot select any baudrate.

Cangaroo is not even able to show you an error message. It simply **does not work** and you don't know why you see nothing.

Cangaroo uses WinUSB in the **wrong way** which may result in wrong packet order at a high busload.

Cangaroo may suddenly hang eternally and even **crash**.

Cangaroo is **low quality** software, as many projects on Github that have never been finished and that have bugs that never get fixed.

<a name="HUD_ECU_Hacker"></a>

## HUD ECU Hacker

The good news is that now you can use your CANable with [HUD ECU Hacker](https://netcult.ch/elmue/HUD%20ECU%20Hacker), a **high quality** software.

HUD ECU Hacker is [charityware](https://netcult.ch/elmue/HUD%20ECU%20Hacker#Charityware), which means that the author does not earn any money with it.

If you like the software the author asks you to give a donation to a charity organization of your choice.

<table>
<colgroup>
<col style="width: 20%" />
<col style="width: 20%" />
<col style="width: 20%" />
<col style="width: 20%" />
<col style="width: 20%" />
</colgroup>
<tbody>
<tr class="odd">
<td data-valign="top"><table class="TblImage">
<tbody>
<tr class="odd">
<td style="text-align: center;"><strong>CAN Raw Terminal</strong></td>
</tr>
<tr class="even">
<td style="text-align: center;"><img src="images/CAN%20Raw%20Terminal.png" width="180" height="150" alt="HUD ECU Hacker - CAN Raw Terminal" /></td>
</tr>
<tr class="odd">
<td class="Center" style="text-align: center;"><a href="images/CAN%20Raw%20Terminal.png">Show full size</a></td>
</tr>
</tbody>
</table></td>
<td> </td>
<td data-valign="top"><table class="TblImage">
<tbody>
<tr class="odd">
<td style="text-align: center;"><strong>J1939 Protocol</strong></td>
</tr>
<tr class="even">
<td style="text-align: center;"><img src="images/J1939%20Protocol.png" width="154" height="150" alt="HUD ECU Hacker - J1939 Protocol" /></td>
</tr>
<tr class="odd">
<td class="Center" style="text-align: center;"><a href="images/J1939%20Protocol.png">Show full size</a></td>
</tr>
</tbody>
</table></td>
<td> </td>
<td data-valign="top"><table class="TblImage">
<tbody>
<tr class="odd">
<td style="text-align: center;"><strong>NMEA 2000 Protocol</strong></td>
</tr>
<tr class="even">
<td style="text-align: center;"><img src="images/NMEA%202000%20Protocol.png" width="93" height="150" alt="HUD ECU Hacker - J1939 Protocol" /></td>
</tr>
<tr class="odd">
<td class="Center" style="text-align: center;"><a href="images/NMEA%202000%20Protocol.png">Show full size</a></td>
</tr>
</tbody>
</table></td>
</tr>
</tbody>
</table>

HUD ECU Hacker is a powerful tool with lots of features, like the **swiss knife** for CAN bus and ECU's.

The **CAN Raw Terminal** allows you to see CAN bus traffic and send packets manually.

You can open multiple Terminal windows at once, one for each adapter.

You can also write [macro scripts](https://netcult.ch/elmue/HUD%20ECU%20Hacker#Macros) that receive packets and send responses and **simulate** any CAN controller.

You can grab **logfiles** from CAN bus traffic.

You can send all packets in a logfile to CAN bus.

The CAN Raw Terminal is designed to communicate with a device on CAN bus.

There is another Terminal, the **Sniff Terminal** which allows to sniff CAN bus traffic silently without interference.

In the Sniff Terminal packets are normally not ACKnowledged, the adapter works in **Silent Mode**.

But HUD ECU Hacker would not be very useful if it would only show the **raw packets** that are transferred over CAN bus.

HUD ECU Hacker can **decode** the protocols [ISO 15765](https://netcult.ch/elmue/HUD%20ECU%20Hacker#ISO_15765), **J1939** and **NMEA 2000**.

The [J1939 protocol](https://netcult.ch/elmue/HUD%20ECU%20Hacker#J1939) is used in on-highway, construction, agriculture and forestry vehicles.

The [NMEA 2000 protocol](https://netcult.ch/elmue/HUD%20ECU%20Hacker#NMEA_2000) is used in yachts, sailing boats, fisher boats and vessels.

And if you provide a [DBC file](https://netcult.ch/elmue/HUD%20ECU%20Hacker#DBC_Files) HUD ECU Hacker can decode the CAN packets of any vehicle, like for example from your car.

<a name="CAN_Settings"></a>

## CAN bus Settings

Here you can configure how HUD ECU Hacker connects to CAN bus.

<table>
<colgroup>
<col style="width: 33%" />
<col style="width: 33%" />
<col style="width: 33%" />
</colgroup>
<tbody>
<tr class="odd">
<td><img src="images/CAN%20Connection%20Settings.png" width="363" height="454" alt="CAN bus - Connection Settings" /></td>
<td> </td>
<td data-valign="top"><strong>Send always 8 data bytes</strong>
If you send classic packets with less than 8 bytes they are padded to 8 bytes,
while CAN FD packets are always padded to the next possible data length.
<strong>Show all packets on the bus</strong>
This checkbox turns off all filters and also the combobox "ID Length" is ignored.
No matter if you selected '11 Bit' or '29 Bit', you will see all packets on the bus.
<strong>Automatic Retransmission if no ACK received</strong>
If this checkbox is <strong>On</strong> the processor tries to send a packet until it is achnowledged.
After trying it 128 times in vain the processor goes into error state <strong>Bus Passive</strong>.
If the checkbox is <strong>Off</strong> the processor sends the packet in <strong>One shot mode</strong>.
If the packet is not acknowledged the processor does not send it again.
<strong>Show sent packets in Trace if ACK received</strong>
When a packet was acknowledeged you see the <strong>'echo' of the Tx packet</strong> in olive color.
You see the exact timestamp when the packet has been acknowledged.
If the packet is not acknowledged you will not see any echo and the Tx LED does not flash.
This allows you to verify that a packet has been sent and received successfully.
The CANable 2.5 firmware is the first firmware where this is implemented correctly.
The legacy Slcan firmware did not implement this feature.
The legacy Candlelight firmware showed a <strong>fake echo</strong>, also for not acknowledged packets.
<strong>Suppress repeating identical CAN bus packets</strong>
CAN bus traffic is often very repetitive.
Here you can hide all packets that have already been shown with the same ID and data bytes.
You see each unique packet only once.</td>
</tr>
</tbody>
</table>

<a name="Filter"></a>

## Host Filter

Filters are a new feature that was missing in the legacy firmware.

Host filters can drastically reduce the traffic over USB.

This is important because the USB speed is limited to 12 Mbit/s while CAN data may come with up to 10 Mbaud.

Only CAN IDs that match the filter will be sent over USB to the host.

The screenshot above shows a filter that lets only pass the CAN IDs **from 18EE0000 to 18EEFFFF**.

Please read the chapter about [CAN filters](https://netcult.ch/elmue/HUD%20ECU%20Hacker#CAN_Filter) in the HUD ECU Hacker manual.

**NOTE:** The **Rx LED** flashes when a CAN packet is received. It also flashes for packets that are blocked by the filters.

This means that the Rx and Tx LEDs always show the entire CAN bus traffic, even if your filter blocks everything.

The STM32 processor does not allow to modify the host filters after the adapter has been opened.

The only exception is that a single filter can be replaced by another filter of the same type (11 / 29 bit).

<a name="Bridge"></a>

## CAN Bridge

<img src="images/Bridge%20Filter.png" width="514" height="222" alt="CAN Bridge" />

An adapter with multiple CAN channels can be configured as CAN bridge.

From each CAN channel you can forward specific or all CAN IDs to another CAN channel.

The **Host Filters** (green) define which CAN IDs are sent over USB to the computer.

The **Bridge Filters** (red) define which CAN IDs are forwarded to another CAN channel.

The **Bridge Pass Filters** define a mask filter for CAN IDs to be forwarded.

The **Bridge Block Filters** define a mask filter for CAN IDs to be blocked.

Block filters have priority over pass filters.

You can define up to 20 bridge filters per channel (pass / block and 11 bit / 29 bit mixed).

Each bridge filter defines a destination channel.

It is allowed to modifiy bridge filters after opening the CAN channel.

Each bridge filter must be accessed individually by it's index between 0 and 19.

You must assign a different index to each filter that you set, otherwise you overwrite an existing filter.

<u>**Example 1:**</u>

A pass filter with Filter = 7E0 and Mask = 7F0 forwards all CAN IDs from 7E0 ... 7EF.

An additional block filter with Filter = 7E5 and Mask = 7FF blocks the single CAN ID 7E5.

Both filters combined forward the CAN IDs 7E0 ... 7E4 and 7E6 ... 7EF.

<u>**Example 2:**</u>

You want to forward all 11 bit CAN IDs from channel 0 to channel 1, except 7E8.

You define a pass-ALL filter for channel 0 with Filter = 000 and Mask = 000 and Destination Channel = 1.

You define a block filter for channel 0 with Filter = 7E8 and Mask = 7FF and Destination Channel = 1.

It is also possible to forward a received CAN packet to multiple other CAN channels simultaneously.

If no pass filters are defined the bridge mode is turned off.

If you want to **reverse engineer** an ECU that responds on CAN ID 7E8,

you connect the ECU to one channel and CAN bus to the other channel of a multi-channel adapter.

- You set a bridge pass filter for all 11 bit CAN IDs.
- You set a bridge block filter for the ECU's response ID 7E8.
- You set a host filter for ID 7E8.
- All ECU responses on ID 7E8 will now be sent to the computer instead of CAN bus.
- In HUD ECU Hacker you write a **macro script** that manipulates the ECU response.
- Finally the macro script sends your **fake response** back to CAN bus.

<u>**ATTENTION:**</u>

The origin channel and the destination channel must both be open.

Forwarded packets are sent to the host as Rx packets on the origin CAN channel on which they were received.

Forwarded packets do not generate a Tx echo on the destination CAN channel to which they are sent.

You can only forward from a CAN channel with higher baudrate to a slower channel if the traffic is not too high.

Only CAN FD packets with max. 8 data bytes are forwarded to a classic CAN channel.

<a name="Sample_Baud"></a>

## Samplepoint & Baudrate

The samplepoint is not really important for classic CAN.

But if you plan to use **CAN FD** you must enter the correct samplepoints, otherwise you get bus errors

because on a CAN bus many controllers must **synchronize** to each other using the exactly same settings.

The correct samplepoints are absolutely **crucial** to connect to a CAN FD bus.

<img src="images/CanFdSamplepoint.png" width="662" height="158" alt="CAN Samplepoint" />

One bit of a CAN packet is sub-divided into multiple **Time Quantums**, in this example sixteen.

The samplepoint is the exact moment when the processor measures the state of the CAN bus: High or Low.

The samplepoint must be a fraction of 2 integers:

1/2 = **50%**, 3/5 = **60%**, 5/8 = **62.5%**, 2/3 = **66.7%**, 3/4 = **75%**, 4/5 = **80%**, 7/8 = **87.5%**

A later samplepoint has the advantage that it allows longer cables, to compensate for the delay of distant controllers.

An earlier samplepoint has the advantage that it is more robust against cheap, unprecise oscillators and jitter.

But the major problem is that CAN FD **switches the baudrate** exactly at the samplepoint of the BRS bit.

If you did not enter the two samplepoints correctly you will not be able to communicate with a CAN FD bus.

You find a more detailed description with an oscilloscope screenshot in my [Oszi Waveform Analyzer manual](https://netcult.ch/elmue/Oszi-Waveform-Analyzer#DecodeCAN).

The processor needs 3 settings to configure baudrate and samplepoint:

1.  **BitRate Prescaler** (BRP): the CAN clock is divided by the prescaler which gives the clock for one Time Quantum.
2.  **Segment1** (Seg1): defines the count of time quantums before the samplepoint (in the above example = 11).
3.  **Segment2** (Seg2): defines the count of time quantums after the samplepoint (in the above example = 4).

The STM32 processors treat the Synchronization segment separately. Therefore you must add 1 to Segment 1.

Example: CAN Clock = 160 MHz, Baudrate = 500 kBaud, Samplepoint = 75%, Time Quantums (TQ) per bit = 16.

This can be achieved by passing the following settings to the processor: Prescaler = 20, Segment1 = 11, Segment2 = 4.

Baudrate = 160 MHz / 20 / (1 + 11 + 4) = 500 kbaud

Samplepoint =   (1 + 11) / (1 + 11 + 4) = 0.75 = 75%

The legacy Slcan firmware gives poor options for the CAN FD baudrates: only 2 and 5 Mega baud.

The legacy Candlelight firmware can theoretically set any baudrate that is possible.

But for the calculation the host application must know the limits for the settings Prescaler, Segment1 and Segment2.

Every processor has a different range for these values.

The legacy Candlelight firmware reports **wrong limits** and so a correct calculation is impossible.

Summary: With none of the legacy firmware's can you set a precise baudrate/samplepoint as needed.

My firmware gives you all the information that you need: the CAN clock and the maximum values for BRP, Seg1, Seg2.

See Slcan [command 'V'](slcan.md#Slcan_Version_Info) and the Candlelight structs `kCapabilityClassic` and `kCapabilityFD`.

Another wrong design in the legacy firmware is to use a CAN clock of **170 Mhz**.

It is not possible to derive baudrates like 2, 4, 5 or 8 Mbaud with 50%, 62.5%, 75% or 87.5% samplepoint from 170 Mhz.

Therefore the new CANable 2.5 firmware changes the CAN clock to **160 MHz**.

It is **recommended** by ST Microelectronics that the nominal and the data baudrate use the **same prescaler**.

The baudrate is switched exactly at the samplepoint of the BRS bit.

If the baudrates do not use the same prescaler, a **phase shift** will be the consequence which may corrupt the timing.

Another recommendation is that the **prescaler** should be as low as possible.

This results in a shorter TQ and allows finer adjustement to phase shifts.

CAN controllers synchronize on received edges from recessive to dominant.

The **SJW** defines the maximum deviation of a signal edge that the processor still allows for re-synchronization.

The **TQ** defines the minimum step at which the processor can adjust to the incoming signal edge.

And it is recommended that the **Synchronization Jump Width** should be: SJW = min(Segment1, Segment2).

For more details read the PDF documents in subfolder [Documentation](https://github.com/Elmue/CANable-2.5-firmware-Slcan-and-Candlelight/tree/main/Documentation).

All this baudrate / samplepoint stuff is really complicated and I have found many bugs in legacy code, so I implemented a check.

The host application sends the values for Prescaler, Segment 1 + 2 for the nominal and the data baudrate to the firmware.

And the firmware calculates the exact values and reports them in a debug message back to the host application.

When you open the adapter you see this debug message from the firmware:

|                                                                     |
|---------------------------------------------------------------------|
| Nominal: 500k baud, 87.5%; Data: 2M baud, 75.0%; Perfect match: Yes |

When you see **Perfect Match: Yes**, this means that Nominal and Data use the same prescaler as recommended.

ATTENTION:

To achieve the above settings multiple calculations are possible, for example:

1.  Nominal = \[Prescaler:2, Seg1:139, Seg2:20, SJW:20\] and Data = \[Prescaler:2, Seg1:29, Seg2:10, SJW:10\]
2.  Nominal = \[Prescaler:10, Seg1:27, Seg2:4, SJW:4\] and Data = \[Prescaler:10, Seg1:5, Seg2:2, SJW:2\]

With both examples you get the same baudrates and samplpoints.

But the first example works while the second produces **Bus Off** errors when sending packets with BRS!

Always chose the smallest possible prescaler which gives a finer **granularity** for resynchronization.

You don't have to care about this math stuff if you let HUD ECU Hacker find the best values for you.

HUD ECU Hacker implements a complex **algorithm** that calculates these values automatically.

You simply enter baudrates and samplepoints and click 'Save' (see [screenshot](#CAN_Settings)).

If a samplepoint cannot be matched exactly, it shows a **warning** and uses the nearest value that is possible.

If a baudrate cannot be matched it shows an **error**.

<a name="Arbitration"></a>

<img src="images/CAN%20FD%20Arbitration.png" width="746" height="209" alt="CAN FD Arbitration / Data phase" /> <a name="CAN_Hardware"></a>

## CAN Hardware

CAN bus uses 2 wires, **CAN Hi** and **CAN Lo** which transmit the opposite voltage.

The receiver calculates the difference between both wires which eliminates superimposed electrical interferences.

To both ends of a CAN bus cable there must be a 120 Ohm **termination resistor** connected to avoid reflections.

The neutral voltage on CAN bus is 2.5 Volt, which is the **recessive** state.

The transceiver chip pulls CAN Hi up and CAN Lo down over 2 transistors to transmit the **dominant** state.

In the dominant state CAN Lo has approx. 1.5 Volt and CAN Hi has 3.5 Volt.

To see how dominant and recessive states look, study this [oscilloscope capture](https://netcult.ch/elmue/Oszi-Waveform-Analyzer/#DecodeCAN).

<table>
<colgroup>
<col style="width: 50%" />
<col style="width: 50%" />
</colgroup>
<tbody>
<tr class="odd">
<td><table class="TblImage NoTopMargin">
<tbody>
<tr class="odd">
<td style="text-align: center;"><strong>Termination</strong></td>
</tr>
<tr class="even">
<td style="text-align: center;"><img src="images/CAN%20Bus%20Termination.png" width="229" height="100" alt="CAN Bus termination" /></td>
</tr>
<tr class="odd">
<td class="Center" style="text-align: center;"><a href="images/CAN%20Bus%20Termination.png">Show full size</a></td>
</tr>
</tbody>
</table></td>
<td><table class="TblImage NoTopMargin">
<tbody>
<tr class="odd">
<td style="text-align: center;"><strong>Transceiver Chip</strong></td>
</tr>
<tr class="even">
<td style="text-align: center;"><img src="images/CAN%20Transceiver.png" width="165" height="100" alt="CAN Bus transceiver MCP2551" /></td>
</tr>
<tr class="odd">
<td class="Center" style="text-align: center;"><a href="images/CAN%20Transceiver.png">Show full size</a></td>
</tr>
</tbody>
</table></td>
</tr>
</tbody>
</table>

<a name="CAN_Errors"></a>

## CAN bus Errors

There are 2 types of CAN bus errors:

1.  <u>**No ACK Received**</u>
    When a packet is sent to CAN bus it must be acknowledged by at least one other controller on the bus.
    At the end of a packet there is the **ACK bit** that the receiver sets to dominant if the packet was received correctly.
    The receiving processor calculates the [CRC](https://en.wikipedia.org/wiki/Cyclic_redundancy_check) of all bits and compares it with the CRC in the packet.
    If there is no error it will set the ACK bit to inform the sender that the packet was received successfully.
    As calculating the CRC and setting the ACK bit must happen within a few nanoseconds, this must be implemented in **hardware**.
    If a packet is sent to a CAN bus with multiple controllers they will all set the ACK bit at the same time.
    It is **important** to understand that setting the ACK bit does not depend on the CAN ID or the packet content.
    Even if a controller is not interested in the received packet, it will set the ACK bit anyway.
    On a correctly working CAN bus **all** packets will **always** be acknowledged by **all** receivers at the same time.
    But if there is electrical **interference** (like a spike) on the CAN cable that disturbs one or more bits, the packet is not acknowledged.
    In this case the transmitting CAN controller detects that the ACK bit was not set and it has to send the packet again.
2.  <u>**Data Corruption**</u>
    While a CAN controller is transmitting a packet, it permanently monitors the voltage of each bit on the bus.
    If the sender tries to send a recessive bit, but detects a dominant state on the bus, it has detected data collision.
    This means that another controller is sending at the same time. The transmission will be aborted immediately.
    If this happens in the **arbitration phase** it is not an error.
    The CAN ID with the higher priority will win the arbitration and the other controller must send the packet later again.
    But if this happens in the **data phase** it is a severe error because only one controller can send data at the same time.
    This may happen if a controller is configured for a wrong baudrate or a wrong CAN FD samplepoint.
    If the sending controller detects such a severe error it goes into **Bus Off** state, it turns off it's transmitter permanently.
    Also on the receiving side data corruption can be detected if bits that must always be High or Low have the wrong state.
    The receiver may also detect invalid **stuff bits** that are inserted into the data stream after 4 or 5 consecutive bits of the same value.
    All this error detection is implemented in **hardware**, this avoids that a buggy firmware can corrupt the entire CAN communcation.

The legacy **Slcan** firmware had no error reporting at all.

When you have sent a packet to the legacy firmware you had **no idea** if the packet was really sent to the bus or not.

After sending an invalid parameter, for example when setting the baudrate, you had no idea why you could not connect to CAN bus.

And the legacy **Candlelight** firmware had an error reporting, but only for CAN bus errors and there were many issues.

The legacy firmware was written by sloppy programmers.

I fixed this and implemented a **proper error reporting** for CAN bus errors and also for command errors.

With the new firmware it will never again happen that something does not work and you have no idea why.

1.  The first CAN bus error is always reported immediately.
2.  A second error is only reported after **100 ms** have elapsed and only if the second error is different from the
    previously reported. This is important to avoid flooding the host with thousands of errors as the legacy firmware did.
3.  If the same error stays present for a long time, it is reported again in intervals of **3 seconds**.

|                                                                                                   |
|---------------------------------------------------------------------------------------------------|
| 21:20:14.788Send Packet                                                                           |
| 21:20:14.78818EEFF01: 01 02 03 04 05 06 07 08 \<—— this packet was sent successfully              |
| 21:20:14.79018EEFF01: 01 02 03 04 05 06 07 08 \<—— this is the Tx echo                            |
| 21:20:18.119Send Packet \<—— send with auto-retransmission ON                                     |
| 21:20:18.11914A90022: 01 02 03 04 05 06 07 08 \<—— this packet was not acknowledged               |
| 21:20:18.120Bus Active, Tx Errors: 8 \<—— first error immediately                                 |
| 21:20:18.220Bus Passive, No ACK received, Tx Errors: 128 \<—— second error after 100 ms           |
| 21:20:18.738Send Packet                                                                           |
| 21:20:18.73814A90022: 01 02 03 04 05 06 07 08 \<—— this packet was not acknowledged               |
| 21:20:21.216Bus Passive, No ACK received, Tx Errors: 128                                          |
| 21:20:24.212Bus Passive, No ACK received, Tx Errors: 128 \<—— same error reported every 3 seconds |
| 21:20:27.208Bus Passive, No ACK received, Tx Errors: 128                                          |

All controllers on CAN bus share the same two data wires.

If only one controller has a bug and breaks the rules of CAN bus, it will screw up the traffic of all the others.

Thefore it is **fundamentally** important that a controller turns off it's transmitter, when it has detected a problem.

This error detection **must be implemented in hardware**. It must be immediate and bullet proof.

Therefore all processors that have a CAN bus controller distinguish these 4 states:

1.  **Bus Actice** (no errors or less than 96 errors)
2.  **Warning Level** (between 96 and 128 errors, if no ACK received)
3.  **Bus Passive** (between 128 and 248 errors, if no ACK received)
4.  **Bus Off** (more than 248 errors, if data collision detected)

In the [arbitration phase](#Arbitration) it is allowed that multiple controllers send at the same time. One of them will win the arbitration.

But in the [data phase](#Arbitration) there must be only one controller sending data.

If the processor detects a case of a severe data corruption it immediately stops transmitting and goes into **Bus Off** state.

Bus Off is a severe error that you can create by sending packets between two adapters configured for different baudrates.

|                                                                                                          |
|----------------------------------------------------------------------------------------------------------|
| 22:21:24.187Send Packet                                                                                  |
| 22:21:24.187170AA3CB: 01 02 03 04 05 06 07 08                                                            |
| 22:21:24.623Bus Passive, Bit stuffing error,  Tx Errors: 128, Rx Errors: 8 \<—— corruption while sending |
| 22:21:27.618Bus Passive, Recessive bit error, Tx Errors: 128, Rx Errors: 8                               |
| 22:21:30.367Bus Off, Frame format error, Tx Errors: 248, Rx Errors: 127 \<—— corrupt packet received     |

With a little experience you can deduce what is wrong on CAN bus by understanding what these errors mean.

**<u>NOTE</u>:** If the CAN bus is not **terminated** with at least one 120 Ohm resistor you will get Bus Off errors.

If there is a severe error like Bus Off of Buffer Overflow, the **Rx and Tx LED's** are permanently On.

The ElmüSoft firmware reports the following 5 errors additionally to the legacy errors:

<table class="DataTable">
<colgroup>
<col style="width: 50%" />
<col style="width: 50%" />
</colgroup>
<thead>
<tr class="header">
<th>Error</th>
<th>Meaning</th>
</tr>
</thead>
<tbody>
<tr class="odd">
<td>Tx Timeout</td>
<td>The processor has tried for 500 ms in vain to send a packet to CAN bus.
This may either happen if there is no adapter that acknowledes the packet
or it may happen at a very high busload when arbitration was lost serveral times.
See next chapter.</td>
</tr>
<tr class="even">
<td>CAN Tx Overflow</td>
<td>The firmware buffer for 64 CAN packets is full, but
the software on the host computer tries to send more CAN packets.
This is a programming error. Study the <a href="candlelight.md#Demo_Application">demo applications</a> how to avoid this.</td>
</tr>
<tr class="odd">
<td>USB IN Overflow</td>
<td>The CAN traffic is faster than the USB throughput (12 Mbit/s).
The firmware cannot send CAN packets to the host. USB IN transfer is saturated.
This will only happen at a very high busload.</td>
</tr>
<tr class="even">
<td>Rx Failed<br />
Tx Failed</td>
<td>The processor reports a Rx FIFO / Tx Event FIFO overflow.
The firmware was not fast enough to read the hardware FIFO buffers.
On the fast processors running with 160 MHz clock you will never see these errors.</td>
</tr>
</tbody>
</table>

<a name="Transmit_Timeout"></a>

## Transmit Timeout

If automatic retransmission is enabled and the processor does not receive an ACK it goes into **Tx Bus Passive** state.

In this state the processor re-transmits the first packet in the Tx FIFO **eternally** creating **95% busload**.

The name '**Bus Passive**' is totally **misleading**. The bus is not passive. In the opposite it is flooded with traffic.

On the [oscilloscope](https://netcult.ch/elmue/Oszi-Waveform-Analyzer) you see the same packet retransmitted with nearly no pauses in between.

<img src="images/Oszi%20BusPassive.png" width="685" height="124" alt="CAN traffic duringh Bus Passive" />

Therefore I implemented a Tx timeout. Pending Tx requests are cancelled after **500 ms**.

You see an error report:

|                                                          |
|----------------------------------------------------------|
| Bus Passive, Tx Timeout, No ACK received, Tx Errors: 128 |

The error counter stops counting at 128, but without a timeout there may be **thousands** of failed transmit attempts.

<a name="Echo_Marker"></a>

## Transmit Echo Markers

The legacy Slcan firmware never gave you any feedback if a packet was sent or not.

The legacy Candlelight firmware had a wrongly designed feedback mechanism for Tx packets:

When the firmware received a Tx packet it has sent the entire Tx packet in a **fake echo event** back to the host.

This feedback was immediate, no matter if the packet was really sent to CAN bus or not.

For a CAN FD packet with 8 data bytes the firmware sent a fake event of **80 bytes** over USB back to the host.

These fake events produced a lot of **useless USB traffic**, could not be turned off and the timestamps were wrong.

<img src="images/TxMarker.png" width="728" height="263" alt="CAN Tx Event Marker" />

The new firmware can receive an **8 bit marker** with each transmit packet from the host application.

When the packet has been sent successfully to CAN bus the processor fires a **Tx Event** that contains the marker.

The host application must store the last sent packets in an internal array (study the code of the [Demo Application](candlelight.md#Demo_Application)).

The maximum count of packets that can be stored in the adapter is 64 + 3 = 67.

The 8 bit marker can have values from 0x01 to 0xFF which is more than enough to give each Tx packet a unique marker.

The advantage is that the user has a **reliable feedback** which packets have really been sent.

In **One-Shot mode** (no re-transmission) this is the only way to know if a packet has been acknowledged or not.

The user also gets the **exact timestamp** when the packet has been dispatched to CAN bus.

By using markers **only one byte** is transferred back to the host, rather than the entire packet (See [example](slcan.md#Marker_Example)).

You can also decide on a per-packet basis if you want to receive an echo or not.

You will receive **no echo event** if you send a packet with a marker value of 0x00.

<a name="Timestamps"></a>

## Timestamps

I have seen **Slcan** firmware that sends timestamps over USB to the host application.

A 32 bit timestamp is sent as **8 ASCII characters** with each received packet.

Using an ASCII protocol is already inefficient. See [Comparison](#Speed_Comparison).

But making USB traffic even slower by inflating each packet with 8 additional bytes is a bad idea.

The CANable 2.5 firmware is **speed optimized** to the maximum that is possible.

Therefore timestamps are not implemented for **Slcan**, by purpose.

The **Candlelight** 2.5 firmware supports timestamps with 1 µs precision.

These occupy only 4 bytes and can be turned off.

However, I recommend to use timestamps created by the [performance counter](https://learn.microsoft.com/en-us/windows/win32/api/profileapi/nf-profileapi-queryperformancecounter) in the computer CPU.

This 64 bit counter has a precision of nanoseconds.

When a packet arrives over USB you attach a timestamp to it.

The [Demo Applications](candlelight.md#Demo_Application) show both: How to use timestamps from firmware and from performance counter.

<a name="Timing"></a>

## Timing - Round Trip Delay

The timing depends on many factors like computer speed, operating system, CPU load, CAN baudrate,

CAN or CAN FD protocol, 11 or 29 bit ID, amount of data bytes, ElmüSoft or legacy protocol.

The following is an example for CAN classic, 500 kBaud, 11 bit ID, 8 data bytes, ElmüSoft protocol:

|                                                                                                  |
|--------------------------------------------------------------------------------------------------|
| <img src="images/Timing%20Diagram.png" width="148" height="90" alt="CANable CAN / USB Timing" /> |
| [Show full size](images/Timing%20Diagram.png)                                                    |

Sending a packet from sender to receiver takes approx. 80 + 35 + 10 + 240 + 10 + 35 + 80 = 490 µs.

The sender receives it's echo at the same time as the receiver gets the Rx packet.

<a name="Enter_DFU"></a>

## Enter DFU mode

The new Slcan and the new Candlelight firmware have a new **command** to enter DFU mode.

The boot mode jumper will not be required anymore.

Before entering boot mode the firmware enables the **pin BOOT0** if it was disabled.

If the pin BOOT0 was disabled the processor will not enter boot mode before it receives a **hardware reset**.

This means the user must **reconnect the USB cable**. This is only required if the pin BOOT0 was disabled before.

Other than the legacy firmware, the new firmware waits a **delay** of 300 ms before entering boot mode.

This guarantees that always a feedback is sent back to the host telling if the command was successful or not.

<a name="Multi_Channel"></a>

## Multi-Channel Adapters

The new **CANable 2.5** firmware supports multiple CAN channels provided for example by the STM32G**473** processor.

A firmware version is available for the [Dual Channel Adapter](https://can-module.com/#dual) from Oleksii.

The new **ElmüSoft** Candlelight protocol transfers each CAN channel over a separate USB interface.

In Device Manager you see one Candlelight USB interface per CAN channel.

For compatibility with legacy software the DFU interface must stay the second interface.

<img src="images/Multi%20Channel%20Interfaces.png" class="Img" width="471" height="97" />

The operating system treats each CAN channel in the multi-channel adapter as if it was a separate adapter.

On **Windows** you can open each interface individually, even from different applications.

On **Linux** you access each SocketCAN device `can0`, `can1`,... individually.

The **legacy** Geschwister Schneider protocol uses only the first USB interface and ignores the others.

Instead it addresses the CAN channel via `kHostFrameLegacy.channel`.

On endpoint 0 the channel number is transmitted in `Setup.wValue`.

<table class="DataNarrow" data-cellspacing="1">
<colgroup>
<col style="width: 25%" />
<col style="width: 25%" />
<col style="width: 25%" />
<col style="width: 25%" />
</colgroup>
<thead>
<tr class="header">
<th>CAN channel</th>
<th>Control Requests</th>
<th>Packets via ElmüSoft</th>
<th>Packets via Legacy</th>
</tr>
</thead>
<tbody>
<tr class="odd">
<td>1</td>
<td>Setup.wValue = 0</td>
<td>USB interface 0<br />
Endpoints 81 (IN), 02 (OUT)</td>
<td>USB interface 0<br />
kHostFrameLegacy.channel = 0</td>
</tr>
<tr class="even">
<td>2</td>
<td>Setup.wValue = 1</td>
<td>USB interface 2<br />
Endpoints 83 (IN), 04 (OUT)</td>
<td>USB interface 0<br />
kHostFrameLegacy.channel = 1</td>
</tr>
<tr class="odd">
<td>3</td>
<td>Setup.wValue = 2</td>
<td>USB interface 3<br />
Endpoints 85 (IN), 06 (OUT)</td>
<td>USB interface 0<br />
kHostFrameLegacy.channel = 2</td>
</tr>
</tbody>
</table>

The **Slcan** firmware prepends a '&' character before each command/response for CAN channel 2 and a '\$' for channel 3.

**ATTENTION:**

The **Full Speed** USB transfer with 12 Mbit/s is the **bottleneck** of the CANable adapter.

If you have a busy CAN FD bus with a high baudrate you may already get buffer overflows while using only one CAN channel.

Transferring multiple CAN channels over one USB cable is only possible for CAN busses with low traffic / low baudrates.

It is recommended to transfer 2 high-traffic CAN busses over 2 single-channel adapters instead of one dual-channel adapter.

<a name="RW_Flash"></a>

## Read / Write Flash Memory

You can permanently store your own data in the flash memory of the processor.

Behind the firmware there is a lot of unused space available.

The STM32Gxxx processors have flash memory sizes between 32 kB and 512 kB organized in sectors of 2 kB.

To see details about the memory switch your adapter into DFU mode in the [Firmware Programmer](#Firmware_Updater):

<img src="images/FlashMemorySize.png" width="577" height="127" alt="STM32G431 flash memory size" />

Each 2 kB flash sector (0x800 bytes) can be erased and written individually. This takes 22 ms.

In each unused sector you can store any binary data from 1 byte up to 2000 bytes.

The firmware stores also the length of your data, so when reading you get back exactly what you have written before.

While the firmware is at the begin of the flash memory, the user data is stored at the end in descending order.

User Data Segment 00 is in the last flash memoy sector.

This avoids that the user data gets corrupted when you update to a bigger firmware some day.

Example for 4 user segments stored in a 128 kB flash memory:

<table class="DataNarrow" data-cellspacing="1">
<colgroup>
<col style="width: 20%" />
<col style="width: 20%" />
<col style="width: 20%" />
<col style="width: 20%" />
<col style="width: 20%" />
</colgroup>
<thead>
<tr class="header">
<th>Sector</th>
<th>Start Address</th>
<th>End Address</th>
<th>Size</th>
<th style="text-align: center;">Content</th>
</tr>
</thead>
<tbody>
<tr class="odd">
<td>0</td>
<td>0x08000000</td>
<td>0x080007FF</td>
<td>2kB</td>
<td rowspan="3" style="text-align: center;">Firmware<br />
35 kB</td>
</tr>
<tr class="even">
<td colspan="4">etc...</td>
</tr>
<tr class="odd">
<td>17</td>
<td>0x08008800</td>
<td>0x08008FFF</td>
<td>2kB</td>
</tr>
<tr class="even">
<td colspan="5" style="border-bottom: 1px solid black"></td>
</tr>
<tr class="odd">
<td>18</td>
<td>0x08009000</td>
<td>0x080097FF</td>
<td>2kB</td>
<td rowspan="3" style="text-align: center;">unused<br />
empty</td>
</tr>
<tr class="even">
<td colspan="4">etc...</td>
</tr>
<tr class="odd">
<td>59</td>
<td>0x0801D800</td>
<td>0x0801DFFF</td>
<td>2kB</td>
</tr>
<tr class="even">
<td colspan="5" style="border-bottom: 1px solid black"></td>
</tr>
<tr class="odd">
<td>60</td>
<td>0x0801E000</td>
<td>0x0801E7FF</td>
<td>2kB</td>
<td style="text-align: center;">User Data Segment 03</td>
</tr>
<tr class="even">
<td>61</td>
<td>0x0801E800</td>
<td>0x0801EFFF</td>
<td>2kB</td>
<td style="text-align: center;">User Data Segment 02</td>
</tr>
<tr class="odd">
<td>62</td>
<td>0x0801F000</td>
<td>0x0801F7FF</td>
<td>2kB</td>
<td style="text-align: center;">User Data Segment 01</td>
</tr>
<tr class="even">
<td>63</td>
<td>0x0801F800</td>
<td>0x0801FFFF</td>
<td>2kB</td>
<td style="text-align: center;">User Data Segment 00</td>
</tr>
</tbody>
</table>

If the processor has 128 kB flash and the firmware occupies 35 kB you have 46 flash segments available.

When you write to a flash segment the firmware first checks if the segment already contains identical data.

Only if you write different data the segment is erased and the new data is written.

This avoids that the flash memory is wearing off when your application writes the same data over and over again.

The firmware also prevents that you can accidentally overwrite a sector that is occupied by firmware.

**Candlelight**: The [C++ and C# Demo Projects](candlelight.md#Demo_Application) show how to read/write flash data.

**Slcan**: Use commands "\*Flash:XX=Data" and "\*Flash:XX?"

<a name="Busload"></a>

## Busload

The new firmware can **calculate the busload**. It is displayed in percent in an interval that the user can define.

If the interval is for example 5 seconds, the busload is calculated as the average of 5 seconds.

HUD ECU Hacker shows the busload above in the CAN Raw Terminal and once per second in the Trace pane, if it is not zero.

The calculation is not precise because stuffing bits are only estimated. It may deviate by +/- 10%.

You can use the [Busload Demo](candlelight.md#Busload_Demo) in C++, C# or Python that generates 100% busload.

## Transceiver Delay

The delay of the CAN bus transceiver chip is relevant for baudrates above 1 Mega baud.

The processor automatically **measures the delay** and the firmware reports it.

You see a debug message after the first CAN FD packet that you send with the **BRS** flag set:

|                                                          |
|----------------------------------------------------------|
| 23:32:21.06919858A01: 0C 00 00 00 F0 18 51 0E (FDF, BRS) |
| 23:32:21.073Measured transceiver chip delay: 131 ns      |
| 23:32:21.07319858A01: 0C 00 00 00 F0 18 51 0E (FDF, BRS) |

Normally transceiver chips have a delay around 50 ns.

But the isolated chip in the MKS Makerbase that you see here is slower. ([Datasheet](images/Datasheet%20ADM3050E%20Isolated%20CAN%20Transceiver.pdf)).

This delay is no problem at all because the processor measures and compensates it automatically.

<a name="Bugfixes"></a>

## Bugfixes

I fixed several bugs in the legacy firmware:

1.  The Candlelight firmware could crash completely after a buffer overflow.
2.  Candlelight had a severe misdesign: it used only one buffer for CAN Rx and Tx.
    The consequence was that after a CAN buffer overflow it could not even send the error status to the host.
3.  Candlelight did not send USB traffic correctly. USB Packets with exactly 64 bytes arrived crippled.
4.  These are only 3 examples of the worst bugs. All bugfixes are documented in the sourcecode.
