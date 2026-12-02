# Getting started

This page takes you from an adapter in your hand to a working CAN connection: pick a firmware, flash
it, connect, and read the LEDs.

- [1. Slcan or Candlelight?](#1-slcan-or-candlelight)
- [2. Download the firmware file](#2-download-the-firmware-file)
- [3. Put the adapter into firmware update (DFU) mode](#3-put-the-adapter-into-firmware-update-dfu-mode)
- [4. Flash](#4-flash)
- [5. Connect](#5-connect)
- [6. What the LEDs mean](#6-what-the-leds-mean)

## 1. Slcan or Candlelight?

The firmware comes in two variants built from the same code. Both support CAN FD, both stay fully
compatible with software written for the classic CANable firmwares, and both offer the extended
features when the host software asks for them.

| | **Candlelight** | **Slcan** |
|---|---|---|
| Appears as | A native USB CAN device (gs_usb) | A serial port (COM port / `/dev/ttyACM*`) |
| Data on USB | Binary: a CAN FD frame with 21 bytes of content takes 23 bytes | ASCII text: every byte is sent as two hex characters, about twice as much |
| Throughput | High: frames can be packed together in one USB transfer | Limited by the text encoding |
| Linux | SocketCAN `can0` out of the box (kernel driver `gs_usb`) | `slcand` turns it into `can0`, or open the serial port directly |
| Windows | WinUSB driver installs itself, no setup | COM port, no driver |
| Timestamps from the adapter | Yes (1 µs) | No |
| Good for | Anything with real traffic, logging, high bitrates, several channels | Simple scripts, terminals, software that only speaks Slcan |

**When in doubt, use Candlelight.** You can switch at any time by flashing the other file.

## 2. Download the firmware file

Download the file for your adapter from the
[latest release](https://github.com/clawntl/CANable-2.5-firmware-Slcan-and-Candlelight/releases/latest).
The names follow one pattern:

```
Candlelight2.5 - <Board> - <Processor>.dfu
Slcan2.5 - <Board> - <Processor>.dfu
```

[Adapters](adapters.md) lists which board name belongs to which adapter. Every file is built for one
board and one processor. A file for another board may start but use the wrong pins (LEDs, CAN, quartz),
so pick carefully. If you flash a wrong one, nothing is damaged: flash the right one.

[CAN Bench](https://github.com/clawntl/can-bench) downloads these files for you and pre-selects the
right one for an adapter that already runs this firmware.

## 3. Put the adapter into firmware update (DFU) mode

Every STM32 processor has a bootloader in read-only memory that accepts new firmware over USB. In
this mode the adapter appears as **"STM32 BOOTLOADER"** (USB ID `0483:DF11`) and only the power LED is on.

- **From software** (adapter already runs this firmware): click *Enter DFU mode* in CAN Bench, or send
  the command yourself (Slcan `*DFU`, Candlelight `DFU_DETACH`; see [Features](features.md#entering-dfu-mode)).
  No jumper needed.
- **By hand** (any firmware, or a new adapter): hold the **BOOT** button, or set the BOOT jumper,
  while plugging in the USB cable. Some adapters have no button; their schematics in
  [images/adapters](images/adapters/) show the BOOT0 pin.

The bootloader cannot be overwritten, so a failed or interrupted update can always be repeated.

## 4. Flash

**With CAN Bench** (Windows, Linux, macOS): *Firmware Update* page → pick the adapter →
*Enter DFU mode* → *Get latest from GitHub* (the matching file is selected) → *Flash firmware*.
It erases, writes and verifies, then restarts the adapter.

**With dfu-util** (Linux, macOS, Windows):

```sh
sudo dfu-util -d 0483:df11 -a 0 -s :leave -D "Candlelight2.5 - WeActStudioV2 - STM32G431.dfu"
```

`-s :leave` starts the new firmware afterwards; the address comes from the `.dfu` file.

**Windows** needs the WinUSB driver for the bootloader once: if the flasher reports that it cannot open
"STM32 BOOTLOADER", install WinUSB for that device with [Zadig](https://zadig.akeo.ie) (only for the
bootloader, `0483:DF11`; see [Troubleshooting](troubleshooting.md#zadig)) or with ST's STM32CubeProgrammer.

**Linux** needs permission to open the bootloader as a normal user: CAN Bench's udev rules include it,
or run the flasher with `sudo`.

**WeAct Studio USB2CANFD v1** adapters ship with a locked vendor bootloader and cannot be flashed this
way without preparation; see [Adapters](adapters.md#weact-studio-usb2canfd-v1).

## 5. Connect

### Candlelight

- **Windows**: the adapter installs its WinUSB driver by itself within a second. Use software that
  speaks Candlelight / gs_usb over WinUSB, for example CAN Bench.
- **Linux**: the kernel's `gs_usb` driver creates a SocketCAN interface:

  ```sh
  sudo ip link set can0 up type can bitrate 500000 sample-point 0.875
  # CAN FD, 500 kbit/s arbitration and 2 Mbit/s data:
  sudo ip link set can0 up type can bitrate 500000 sample-point 0.875 dbitrate 2000000 dsample-point 0.75 fd on
  candump can0
  ```

  Software that talks to the adapter directly over USB (CAN Bench, the samples) needs a udev rule to
  run without root; CAN Bench detaches `gs_usb` while it uses the adapter.
- **macOS**: no driver needed; use software that opens the USB device directly, such as CAN Bench.

### Slcan

- **Windows**: a COM port appears. The baud rate you set on the COM port does not matter; USB always
  runs at full speed.
- **Linux**: `/dev/ttyACM0` (you need to be in the `dialout` / `uucp` group, or use a udev rule).
  To get a SocketCAN interface:

  ```sh
  sudo slcand -o -c -s6 /dev/ttyACM0 can0   # -s6 = 500 kbit/s
  sudo ip link set can0 up
  ```
- **macOS**: `/dev/cu.usbmodem…`.

To use the extended features from your own program, see the [Slcan protocol](slcan-protocol.md) or
the [Candlelight protocol](candlelight-protocol.md).

## 6. What the LEDs mean

Most adapters have a power LED plus two LEDs per CAN channel, called **Rx** and **Tx** here. Their
colours differ between makers.

| LEDs | Meaning |
|---|---|
| Rx and Tx blink in turn after plugging in | The firmware has started |
| Only the power LED | DFU mode (bootloader), or the computer has suspended USB |
| Tx on, Rx off | Ready, CAN channel closed. Rx flickers when a command arrives |
| Both off | CAN channel open, no traffic |
| Rx flickers | A frame was received (also frames that your filters block) |
| Tx flickers | A frame was sent **and acknowledged** by another node. No flicker = nobody acknowledged it |
| Both on permanently | Bus off, or a firmware error such as a buffer overflow or transmit timeout. See [CAN bus guide](can-bus-guide.md#bus-errors) |
| Rx and Tx blink in turn while open or closed | *Identify*: the host asked the adapter to show itself |

The BigTreeTech U2C has no Rx/Tx LEDs.
