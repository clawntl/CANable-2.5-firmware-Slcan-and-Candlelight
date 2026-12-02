# Application Developer Manual – Candlelight

> Converted from ElmüSoft's *User & Developer Manual* (original: [User & Developer Manual.htm](User%20%26%20Developer%20Manual.htm), online: <https://netcult.ch/elmue/CANable%20Firmware%20Update>) by `docs/convert_manual.py`. "I" in the text is ElmüSoft, the author of the firmware.

**Contents:**

- [Demo Applications](#Demo_Application)
- [100% Busload Demo](#Busload_Demo)
- [Enter DFU mode](#Candle_DFU)

---

<a name="Candlelight_Manual"></a>

The Candlelight firmware generates one CAN FD interface for each CAN channel and a DFU firmware update interface.

<img src="images/Multi%20Channel%20Interfaces.png" class="Img" width="471" height="97" />

Windows installs the WinUSB driver automatically. On Linux the device appears as SocketCAN: `can0, can1,..`.

The Candlelight 2.5 firmware can be used to build **professional high speed** CAN FD applications.

Controlling the Candlelight firmware is more complex than the Slcan firmware.

There are lots of structures and enums. Explaining them all here would explode this manual.

<a name="Demo_Application"></a>

## Demo Applications

Therefore I wrote several open-source demo applications:

| OS      | Demo App | USB Library   | Comment                           |
|---------|----------|---------------|-----------------------------------|
| Windows | C#       | WinUSB        | Tested on Windows 7 to 11         |
| Windows | C++      | WinUSB        | Tested on Windows 7 to 11         |
| Windows | Python   | WinUSB        | Tested on Windows with Python 3.8 |
| Linux   | C++      | libusb 1.0.30 | Tested on Fedora 44               |
| Linux   | Python   | libusb 1.0.30 | Tested on Fedora with Python 3.14 |

These contain **ready-to-use Candlelight classes** that you copy to easily write your own CAN bus software.

They implement and demonstrate all firmware features of the new **ElmüSoft Candlelight protocol**:

- Detect and enumerate all connected Candlelight devices
- Obtain details about the connected device: USB descriptor, board, processor, version numbers,.....
- Set baudrate and samplepoint
- Set host filters / set bridge filters
- Open / Close / Start / Reset / Identify / Busload Reports
- Send packet / Send blob / Receive packet / Receive blob / Process Tx echo marker
- Decode and display CAN bus errors
- Use of multiple CAN channels
- Disable pin BOOT0 / Enter DFU mode
- Write and read user data to the flash memory
- Generate 100% busload

The [source code](https://github.com/Elmue/CANable-2.5-firmware-Slcan-and-Candlelight/tree/main/SampleApplication%20C%2B%2B) is full of **detailed comments** so you can easily understand how it works.

The Windows code also shows how to use **WinUSB** correctly which is more complex than it seems at the first look.

For example in Cangaroo and in Candle.NET they use WinUSB wrongly which results in packet loss or wrong packet order.

WinUSB requires an unusal programming that is not documented by Microsoft.

The output of the C++ and C# and Python demo applications looks identical:

<img src="images/Candlelight%20Cpp%20demo.png" width="733" height="935" alt="Candlelight demo project" />

This screenshot uses **timestamps** from the computer CPU with 1 µs precision.

When you set the flag `GS_DevFlagTimestamp` the demo switches to **firmware timestamps** generated in the adapter.

They have no advantage at all. They produce more USB traffic and you will see several lines with **"No Timestamp"**.

The reason is that firmware timestamps are only available for events **received from** the firmware.

But when you **send a packet to** the firmware you don't get a timestamp.

<a name="Busload_Demo"></a>

## 100% Busload Demo

The C++, C# and Python demos can generate 100% busload on CAN bus.

<img src="images/Busload%20Demo.png" width="634" height="232" alt="Candlelight busload demo" />

<a name="Candle_DFU"></a>

## Enter DFU mode

A **SETUP** request with `DFU_Detach` to interface 1 (DFU) enables boot mode.

Then immediately send a SETUP request with `DFU_GetStatus` to check if execution was successful.

If the state is `DfuState_AppIdle` the adapter will enter boot mode 300 ms later.

If the state is `DfuState_AppDetach` you must show a message to the user to reconnect the USB cable.

The USB reconnection is only required if the pin BOOT0 was disabled before.

The demo application shows the entire procedure.

See **DFU Functional Descriptor 1.1.pdf** and **ST - AN3156 - DFU Bootloader Requests.pdf** in subfolder [Documentation](https://github.com/Elmue/CANable-2.5-firmware-Slcan-and-Candlelight/tree/main/Documentation).
