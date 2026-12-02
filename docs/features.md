# Features

What the firmware does beyond the classic Slcan and Candlelight firmwares, why it matters, and how to
use each feature from both protocols. The exact formats are in the [Slcan protocol](slcan-protocol.md)
and [Candlelight protocol](candlelight-protocol.md) references.

- [Legacy and extended mode](#legacy-and-extended-mode)
- [Command feedback](#command-feedback)
- [Error reports](#error-reports)
- [Transmit confirmations (echo markers)](#transmit-confirmations-echo-markers)
- [Timestamps](#timestamps)
- [Host filters](#host-filters)
- [Multi-channel adapters](#multi-channel-adapters)
- [CAN bridge](#can-bridge)
- [Busload](#busload)
- [User data in flash](#user-data-in-flash)
- [Adapter information](#adapter-information)
- [Identify](#identify)
- [BOOT0](#boot0)
- [Entering DFU mode](#entering-dfu-mode)
- [USB throughput](#usb-throughput)

## Legacy and extended mode

After power-up the firmware behaves like the classic firmwares, so existing software keeps working.
New features are used only when the host asks for them:

- **Candlelight**: setting the flag `EXT_DevFlagProtocolExt` when starting a channel switches to the
  extended frame format (and debug messages). Requests numbered 20 and up (`EXT_Req…`) need it too.
  It stays on for all channels until every channel is closed.
- **Slcan**: there is no single switch; each feature has its own command (`MF`, `ME`, `MM`, …), and
  `C` resets everything to legacy behaviour.

Software can tell this firmware from a classic one: Slcan's `V` returns at least 7 tab-separated
fields; Candlelight's capabilities contain the `EXT_DevFlagProtocolExt` bit.

| Feature | Slcan | Candlelight |
|---|---|---|
| Command feedback | `MF` | `EXT_ReqGetLastError` after any request |
| Error reports | `ME` | always on |
| Transmit confirmations | `MM` + marker per frame | marker per frame (extended mode) |
| Timestamps | — | `GS_DevFlagTimestamp` |
| Host filters | `F…` / `f` | `EXT_ReqSetFilter` |
| Multi-channel | `&` / `$` prefix | one USB interface per channel |
| CAN bridge | `F:P…` / `F:B…` / `f:…` | `EXT_ReqSetFilter` (bridge operations) |
| Busload | `Lnn` | `EXT_ReqSetBusLoadReport` |
| User data in flash | `*Flash:…` | `EXT_ReqWriteFlash` / `EXT_ReqReadFlash` |
| Adapter information | `V` | `EXT_ReqGetBoardInfo`, `GS_ReqGetDeviceVersion`, capabilities |
| Identify | `MI` / `Mi` | `GS_ReqIdentify` |
| BOOT0 | `*Boot0:Off` / `*Boot0:?` | `EXT_ReqSetPinStatus` / `EXT_ReqGetPinStatus` |
| Enter DFU mode | `*DFU` | `DFU_DETACH` on the DFU interface |
| Debug messages | `MD` | in extended mode |
| ESI flag of received frames | `MS` | always in the frame flags |
| One-shot (no retransmission) | `A0` / `Ma` | `GS_DevFlagOneShot` |

## Command feedback

The classic firmwares accepted wrong commands silently (an unsupported bitrate, opening without a
bitrate), and you were left guessing. Now every command can report success or a reason:
invalid command, invalid parameter, out of range, adapter must be open / closed, not supported by this
board, transmit buffer full, bus off, no sending in silent mode, bitrate not set, reconnect USB
required, HAL error.

- **Slcan**: after `MF`, each command is answered with `#` (success) or `#` plus a code. Without `MF`,
  the classic `\r` / BEL answers are sent. See [feedback codes](slcan-protocol.md#feedback).
- **Candlelight**: after any control request, `EXT_ReqGetLastError` returns the code of the last one.
  It also works in legacy mode.

## Error reports

The firmware reports bus state changes, protocol errors, its own error flags (transmit timeout,
buffer overflows) and both error counters, limited to one report per 100 ms for changes and every
3 s while an error lasts. What the errors mean: [CAN bus guide](can-bus-guide.md#bus-errors).

- **Slcan**: `ME` → `Exxxxxxxx` reports. See [error reports](slcan-protocol.md#error-reports).
- **Candlelight**: always on; error frames in the classic format, with the firmware's flags added in a
  byte that was unused before. See [errors](candlelight-protocol.md#error-frames).

Whatever the host enables, a frame that waits **500 ms** without acknowledge is dropped and all
pending transmissions are cancelled (*Tx timeout*). Without that, an unacknowledged frame would be
retransmitted forever at nearly full bus load.

## Transmit confirmations (echo markers)

Sending a frame to the adapter does not mean it reached the bus. Classic Slcan said nothing;
classic Candlelight sent the whole frame back immediately — before it was sent, whether or not it was
ever acknowledged, and 80 bytes per frame.

Here the host attaches an 8-bit **marker** (1…255) to each frame it sends. When the frame has been
sent and acknowledged on the bus, the adapter returns just that marker (and a timestamp if enabled).
Marker 0 means "no confirmation for this frame". The host keeps a small table marker → frame.

- Without retransmission (one-shot mode), the confirmation is the only way to know whether a frame
  was acknowledged.
- The adapter holds up to 67 frames (64 in the firmware's buffer + 3 in the hardware). Waiting for
  confirmations before sending more avoids *Tx buffer overflow*.
- The Tx LED flickers only for acknowledged frames.

**Slcan**: enable with `MM`, append two hex digits to each transmit command, get `Mxx` back.
**Candlelight**: `kTxFrameExt.marker` → `MSG_TxEcho`. In legacy mode the classic full-frame echo is kept.

## Timestamps

**Candlelight** can add a 1 µs timestamp from the adapter to received frames, confirmations and
errors (`GS_DevFlagTimestamp`). It is a 32-bit counter that wraps after about 71 minutes, so the host
must detect the wrap. Frames the host *sends* get no timestamp. Often the host's own high-resolution
clock (for example `QueryPerformanceCounter` on Windows) is the better choice: no extra USB traffic,
one time base for everything. The [samples](../Samples/) show both.

**Slcan** has no timestamps on purpose: as text they would add 8 characters to every frame.

## Host filters

Up to **8** acceptance filters decide which received frames are sent to the host over USB; 11-bit and
29-bit filters can be mixed. Each filter is an ID and a mask: a frame passes if
`(frame ID & mask) == (filter & mask)`. With no filter, everything passes. Filters reduce USB load
when the bus is faster than USB can carry. The Rx LED still shows *all* received frames.

Filters are set while the channel is closed. After opening, a single filter can be replaced by another
of the same ID length.

**Slcan**: `F7E8,7FF` (one), `F7E0,7F0;720,7F0` (several), `f` (clear all).
**Candlelight**: `EXT_ReqSetFilter` with `FIL_HostPass_11` / `FIL_HostPass_29` / `FIL_HostClear`.

## Multi-channel adapters

On adapters with more than one CAN channel (Oleksii Dual), each channel is opened, configured and used
independently.

- **Candlelight**: each channel has its own USB interface, so the operating system sees separate
  devices: separate SocketCAN interfaces (`can0`, `can1`) on Linux, and on Windows two programs can
  each open one channel. Software that only knows the classic protocol uses the first interface and
  selects the channel in the frame. See [USB layout](candlelight-protocol.md#usb-layout).
- **Slcan**: one serial port; prefix a command or frame with `&` for channel 2 or `$` for channel 3.
  Replies and received frames carry the same prefix.

USB full speed (12 Mbit/s) is shared by all channels. Two busy high-speed buses are better served by
two single-channel adapters.

## CAN bridge

A multi-channel adapter can forward frames from one channel to another by itself, filtered:

- **Pass filters** (ID + mask + destination channel) select what is forwarded.
- **Block filters** exclude IDs from forwarding; they win over pass filters.
- Up to **20** per channel, each with an index 0…19 (setting an index again replaces that filter).
  Without any pass filter, the bridge is off. Bridge filters can be changed while the channel is open.
- Both channels must be open. Forwarded frames are reported to the host as received on their source
  channel; they produce no confirmation on the destination. CAN FD frames with more than 8 bytes are
  not forwarded to a classic CAN channel, and forwarding from a fast to a slow bus works only while
  traffic fits.

Example: forward all 11-bit IDs from the first channel to the second except `7E8`: pass `000` / `000`,
block `7E8` / `7FF`, both with destination 1.
Add a host filter for `7E8` and the host receives the ECU's answers instead of the bus, and can send
its own — a man-in-the-middle setup for analysing a device.

**Slcan**: `F:P0A=7E0,7F0>1` (pass filter at index 0x0A, forward to the second channel — the
destination counts from 0), `F:B12=7E5,7FF>1` (block), `f:07` (clear one), `f:FF` (clear all). **Candlelight**: `EXT_ReqSetFilter` with the `FIL_Bridge…` operations.

## Busload

The firmware estimates how busy the bus is and reports it in percent every *n* × 100 ms
(n = 1…100). Zero is not reported. Accuracy about ±10 % (stuff bits are estimated).
**Slcan**: `L10` (every second), `L0` (off) → reports `Lnn`. **Candlelight**: `EXT_ReqSetBusLoadReport`
→ `MSG_Busload`.

## User data in flash

The firmware uses only the beginning of the flash; the rest can hold your own data, for example a
name or calibration for the adapter. Data is stored in **segments** of one flash page (2 KB), up to
2000 bytes each, counted from the **end** of the flash (segment 0 is the last page), so a larger
future firmware does not overwrite it. The length is stored too, so a read returns exactly what was
written. Writing identical data again does not erase the page (saves flash wear). Segments that would
overlap the firmware are refused. Writing takes about 22 ms.

**Slcan**: `*Flash:00=48656C6C6F` writes "Hello" to segment 0; `*Flash:00?` returns `+48656C6C6F`.
**Candlelight**: `EXT_ReqWriteFlash` / `EXT_ReqReadFlash`, segment in `wValue`.

## Adapter information

The firmware reports what it was built for and what it runs on: board name, processor and its
device ID, firmware version (a date, e.g. `0x261201` = 2026-12-01), CAN clock, channel count, whether a
quartz is used, the processor's bit timing limits, HAL version and the processor's unique serial number.
The board and processor are what the *file* was built for — if a wrong file was flashed, they say so
while the device ID shows the real processor family (`0x468` = STM32G431/441, `0x469` = G47x/G48x,
`0x479` = G491/G4A1).

**Slcan**: `V`. **Candlelight**: `EXT_ReqGetBoardInfo`, `GS_ReqGetDeviceVersion`,
`GS_ReqGetCapabilities` / `…FD`. The USB descriptors also name the adapter: manufacturer = the
adapter's maker, product = firmware type and adapter (`Candlelight 2.5 - WeAct Studio v2`).

## Identify

Blinks the Rx/Tx LEDs of one channel so you can find it among several adapters; stops when the
channel is opened. **Slcan**: `MI` / `Mi`. **Candlelight**: `GS_ReqIdentify`.

## BOOT0

On adapters that fall into DFU mode by themselves (see [Adapters](adapters.md#the-boot0-problem)), the
firmware can disable the BOOT0 pin in the processor's option bytes, and report its state.
**Slcan**: `*Boot0:Off`, `*Boot0:?` (`+1` enabled, `+0` disabled). **Candlelight**: `EXT_ReqSetPinStatus`
with `PINOP_Disable` / `PINID_BOOT0`, `EXT_ReqGetPinStatus` with `wValue = PINID_BOOT0`.

## Entering DFU mode

The host can switch the adapter into the bootloader for a firmware update; no button or jumper
needed. The firmware answers first and switches 300 ms later, so the host always gets the result.
If BOOT0 had been disabled, the firmware enables it again, but the change needs a real reset: the
answer is then "reconnect the USB cable".

**Slcan**: `*DFU` → success, or `#<` = reconnect USB. **Candlelight**: `DFU_DETACH` to the DFU
interface, then `DFU_GETSTATUS`: state *appIDLE* = switching now, *appDETACH* = reconnect USB,
*dfuERROR* = failed (the feedback code is in the `iString` byte).

## USB throughput

The adapter talks to the computer at USB full speed (12 Mbit/s), while CAN FD can run at up to
10 Mbit/s in the data phase, so USB efficiency matters:

| For a CAN FD frame with a 29-bit ID and 16 data bytes (21 bytes of content) | Bytes over USB |
|---|---|
| Slcan (text) | 44 |
| Classic Candlelight (fixed 80-byte frame) | 80 |
| Extended Candlelight (2-byte header + content, no timestamp) | 23 |

USB also has a fixed overhead per transfer (sync, CRC, handshake: about 60 bits), so many small
transfers waste most of the bandwidth. With `EXT_DevFlagSendUsbBlobs`, frames waiting in the adapter
are packed into one transfer (a *blob*, up to 2048 bytes); the host can always send blobs.
In tests the extended Candlelight protocol carries about three times the traffic of the classic one.

How many frames per second the adapters reach: [measurements](firmware-development.md#testing). The STM32G0B1 is
slower than the STM32G4.
