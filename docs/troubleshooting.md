# Troubleshooting

- [The adapter is not found](#the-adapter-is-not-found)
- [Linux: permission denied](#linux-permission-denied)
- [Zadig](#zadig)
- [Flashing fails](#flashing-fails)
- [The adapter starts in DFU mode by itself](#the-adapter-starts-in-dfu-mode-by-itself)
- [The adapter does nothing after flashing](#the-adapter-does-nothing-after-flashing)
- [Frames are not acknowledged / bus errors](#frames-are-not-acknowledged--bus-errors)
- [Frames get lost at high traffic](#frames-get-lost-at-high-traffic)

## The adapter is not found

1. **Look at the LEDs** ([meaning](getting-started.md#6-what-the-leds-mean)). Only the power LED: the
   adapter is in DFU mode. Nothing at all: no power — try another cable (some USB cables are
   charge-only) or port.
2. **Check what the computer sees**: Windows Device Manager, `lsusb` on Linux, System Information →
   USB on macOS.

   | USB ID | What it is |
   |---|---|
   | `1D50:606F` | Candlelight firmware |
   | `16D0:117E` | Slcan firmware |
   | `0483:DF11` | STM32 bootloader (DFU mode) |
   | other | Another firmware (for example the vendor's, or a classic CANable firmware) |

3. **Candlelight on Windows**: the device should appear with the WinUSB driver and no warning sign.
   If it has a yellow mark or an unexpected driver, see [Zadig](#zadig).
4. **Slcan**: is the serial port there (COM port / `/dev/ttyACM*`)? Is another program using it?
5. **Linux**: see [permission denied](#linux-permission-denied). A Candlelight adapter in use as
   SocketCAN (`can0` up) is owned by the kernel; programs that open it over USB must detach the driver
   (CAN Bench does).

## Linux: permission denied

Opening the adapter (or the bootloader) as a normal user needs a udev rule. CAN Bench's
[60-can-bench.rules](https://github.com/clawntl/can-bench/blob/main/packaging/linux/60-can-bench.rules)
covers all three USB IDs; the Arch package installs it. By hand:

```sh
sudo cp 60-can-bench.rules /etc/udev/rules.d/
sudo udevadm control --reload && sudo udevadm trigger
```

then unplug and replug the adapter. The file name must sort **before** `73-seat-late.rules`
(that is where systemd grants device access to the logged-in user); a rule named `99-…` has no effect.

## Zadig

[Zadig](https://zadig.akeo.ie) installs a USB driver for a device by hand.

- **For the STM32 bootloader** (`0483:DF11`, "STM32 BOOTLOADER") on Windows it is the easy way to get
  the WinUSB driver that flashing tools need. Fine to use.
- **For the Candlelight firmware** it should not be needed: the firmware makes Windows install WinUSB
  by itself ([how](candlelight-protocol.md#windows-driver-installation)). Zadig registers the device
  with its own interface GUID instead of the Candlelight GUID, so programs that look for Candlelight
  devices by GUID will not find it. Programs that look for the USB ID (like CAN Bench) still work.

To undo a driver installed with Zadig: Device Manager → the device → *Uninstall device*, tick *Delete
the driver software for this device* if offered, then replug. With this firmware Windows then installs
the right driver by itself.

## Flashing fails

- **"Cannot open the STM32 bootloader"** on Windows: the bootloader needs the WinUSB driver once;
  install it with [Zadig](#zadig) for "STM32 BOOTLOADER", or with STM32CubeProgrammer.
- **Linux**: run the flasher with `sudo` or install the [udev rule](#linux-permission-denied).
- **Bootloader errors during erase or write**: flash again. Nothing can damage the bootloader, and
  the adapter stays in DFU mode until a flash succeeds. If it keeps failing at the same address, note
  the error and the address: the flash may be read-protected (see the WeAct v1 note in
  [Adapters](adapters.md#weact-studio-usb2canfd-v1)).
- **The adapter does not enter DFU mode from software**: if BOOT0 was disabled, unplug and replug once
  after the command. Firmwares that are not this one may not support the command: use the BOOT button.

## The adapter starts in DFU mode by itself

Typical for adapters with the [BOOT0 problem](adapters.md#the-boot0-problem), often after rebooting the
computer or touching the plug. Unplug, wait a few seconds, plug in again; then **disable BOOT0** (CAN
Bench: *Disable pin BOOT0*; Slcan `*Boot0:Off`) so it cannot happen again. Oleksii and DSD Tech SH-C31G
adapters need this right after flashing.

## The adapter does nothing after flashing

No alternating blink at power-up means the firmware does not start, usually because the file was for
another board or processor. Put the adapter into DFU mode with the BOOT button and flash the right file
([Adapters](adapters.md#which-file-for-which-adapter)). If it starts but CAN does not work (no frames, no
acknowledge), check the same: boards differ in which pins carry CAN.

## Frames are not acknowledged / bus errors

- **"No ACK received"**: no other node on the bus, wrong bitrate, or no connection. One adapter alone
  can never get an acknowledge. Two adapters on a desk: connect CAN_H–CAN_H, CAN_L–CAN_L, GND–GND, same
  bitrate, termination on in both.
- **Bit stuffing, frame format, bit errors, bus off**: different bitrate or sample point than the rest
  of the bus, missing termination, CAN_H and CAN_L swapped, or a cable that is too long for the bitrate.
- **CAN FD works without BRS but not with it**: the data-phase sample point or bitrate does not match
  the bus; set it exactly (Slcan `y`, not `Y`). See the [CAN bus guide](can-bus-guide.md#can-fd-two-bitrates).
- **"Bus passive" while sending**: the adapter keeps retrying a frame nobody acknowledges; after 500 ms
  the firmware gives up (*Tx timeout*). Fix the cause above, or switch off automatic retransmission.

What each error means: [CAN bus guide](can-bus-guide.md#bus-errors).

## Frames get lost at high traffic

- **Rx failed / Tx failed**: frames (or confirmations) arrived faster than the firmware could take them from
  the CAN controller, which holds only three of each. Short frames at full bus load are the hardest case, most
  of all on the STM32G0B1. Update the firmware, set host filters, or use Candlelight or an STM32G4 adapter.
  A lost confirmation could also end in a false *Tx timeout* in firmware v26.12.01.
- **USB IN overflow**: the bus carries more than USB full speed can deliver. Use the Candlelight
  firmware in extended mode with blobs, set host filters, or give each busy bus its own adapter.
- **Tx buffer overflow**: your program sends faster than the bus takes frames. Wait for transmit
  confirmations before sending more ([how](features.md#transmit-confirmations-echo-markers)).
- **Frames missing or out of order on Windows** with your own program: see the
  [WinUSB note](candlelight-protocol.md#windows-driver-installation).
