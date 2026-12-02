# Candlelight protocol

Reference for software that talks to the **Candlelight** firmware over USB. It is compatible with the
gs_usb protocol (Linux kernel driver `gs_usb`, classic candleLight firmware) and adds an extended
protocol on top. What the features are for: [Features](features.md). Complete, commented
implementations in C++, C# and Python are in [Samples](../Samples/); the authoritative definitions are
in [`Firmware/Candlelight/candlelight_def.h`](../Firmware/Candlelight/candlelight_def.h).

- [USB layout](#usb-layout)
- [Control requests](#control-requests)
- [Opening a channel](#opening-a-channel)
- [Device flags](#device-flags)
- [Structures for requests](#structures-for-requests)
- [Frames: legacy format](#frames-legacy-format)
- [Frames: extended format](#frames-extended-format)
- [Error frames](#error-frames)
- [Filters](#filters)
- [Entering DFU mode](#entering-dfu-mode)
- [Windows driver installation](#windows-driver-installation)

All multi-byte values are **little endian**; structures are packed.

## USB layout

| | USB ID | Interfaces |
|---|---|---|
| Candlelight firmware | `1D50:606F` | 0 = CAN channel 1, 1 = DFU, 2 = CAN channel 2, 3 = CAN channel 3 |
| STM32 bootloader (DFU mode) | `0483:DF11` | 0 = DFU |

The DFU interface stays at number 1 so that classic software finds it where it expects it.

| CAN channel | Interface | Bulk IN | Bulk OUT | Control requests (`wValue`) | Legacy frames |
|---|---|---|---|---|---|
| 1 | 0 | `0x81` | `0x02` | 0 | interface 0, `channel = 0` |
| 2 | 2 | `0x83` | `0x04` | 1 | interface 0, `channel = 1` |
| 3 | 3 | `0x85` | `0x06` | 2 | interface 0, `channel = 2` |

In **extended** mode each channel's frames use that channel's own interface and endpoints, so the
operating system can hand each channel to a different program. In **legacy** mode all frames go
through interface 0 and the frame's `channel` field selects the channel.

## Control requests

Vendor requests to the interface: `bmRequestType` = `0x41` (host → device) / `0xC1`
(device → host), `wIndex` = interface number, `wValue` = channel index (0-based) unless noted.

| # | Name | Dir | Data | Meaning |
|---|---|---|---|---|
| 0 | `GS_ReqSetHostFormat` | out | u32 | Byte order: send `0x0000BEEF`; only little endian is supported |
| 1 | `GS_ReqSetBitTiming` | out | `kBitTiming` | Nominal (arbitration) bit timing |
| 2 | `GS_ReqSetDeviceMode` | out | `kDeviceMode` | Start / reset a channel, with [device flags](#device-flags) |
| 4 | `GS_ReqGetCapabilities` | in | `kCapabilityClassic` (40) | Supported flags, CAN clock, nominal timing limits |
| 5 | `GS_ReqGetDeviceVersion` | in | `kDeviceVersion` (12) | HAL version, number of channels − 1, firmware version (BCD date) |
| 6 | `GS_ReqGetTimestamp` | in | u32 | Current adapter time, 1 µs |
| 7 | `GS_ReqIdentify` | out | u32 | 1 = blink LEDs, 0 = stop |
| 10 | `GS_ReqSetBitTimingFD` | out | `kBitTiming` | Data bit timing (CAN FD) |
| 11 | `GS_ReqGetCapabilitiesFD` | in | `kCapabilityFD` (72) | Flags, CAN clock, nominal and data timing limits |
| 12 | `GS_ReqSetTermination` | out | u32 | Termination resistor — no current board supports it |
| 13 | `GS_ReqGetTermination` | in | u32 | |
| 14 | `GS_ReqGetErrorState` | in | `kErrorState` | Poll the bus state and counters (only for old software; errors are sent as frames) |
| 20 | `EXT_ReqGetBoardInfo` | in | `kBoardInfo` (56) | Board, processor, device ID, board flags |
| 21 | `EXT_ReqSetFilter` | out | `kFilter` (17) | Host and bridge [filters](#filters) |
| 22 | `EXT_ReqGetLastError` | in | u8 | Result of the previous request (works in legacy mode too) |
| 23 | `EXT_ReqSetBusLoadReport` | out | u8 | Busload report every n × 100 ms (0 = off, max 100) |
| 24 | `EXT_ReqSetPinStatus` | out | `kPinStatus` (12) | Disable BOOT0 |
| 25 | `EXT_ReqGetPinStatus` | in | u16 | `wValue` = pin ID (1 = BOOT0) instead of channel. Bit 0 = high, bit 1 = enabled |
| 26 | `EXT_ReqReadFlash` | in | ≤ 2000 bytes | `wValue` = flash segment; returns the data written |
| 27 | `EXT_ReqWriteFlash` | out | ≤ 2000 bytes | `wValue` = flash segment |

Requests 3, 8 and 9 exist in gs_usb but are not implemented. Requests 20 and up need the extended
protocol to be supported (capabilities bit `EXT_DevFlagProtocolExt`). Requests 0, 5, 6, 20, 24 are
per device; for them `wValue` is ignored.

**Result codes** from `EXT_ReqGetLastError`: `2` = success, otherwise the same characters as Slcan's
[feedback](slcan-protocol.md#feedback) (`'1'` invalid command … `'='` out of range). Requests with an
invalid channel, segment or length are stalled; others are accepted and the result is kept for
`EXT_ReqGetLastError`. Ask after every request that matters.

## Opening a channel

1. `GS_ReqSetDeviceMode` {mode 0 = reset, flags `EXT_DevFlagProtocolExt`} — closes the channel and
   resets its settings.
2. `GS_ReqGetCapabilities`; if the `GS_DevFlagBitTimingFD` bit is set, `GS_ReqGetCapabilitiesFD`.
   The `EXT_DevFlagProtocolExt` bit tells you whether this is the extended firmware.
3. `GS_ReqGetDeviceVersion`, `EXT_ReqGetBoardInfo` (optional).
4. `GS_ReqSetBitTiming`, and for CAN FD `GS_ReqSetBitTimingFD`. Setting a data bit timing enables CAN FD.
5. `EXT_ReqSetFilter` (optional).
6. `GS_ReqSetDeviceMode` {mode 1 = start, flags}: for example `EXT_DevFlagProtocolExt |
   EXT_DevFlagSendUsbBlobs`, plus `GS_DevFlagOneShot`, `GS_DevFlagListenOnly`, … as needed.
7. Read the bulk IN endpoint continuously (see [frames](#frames-extended-format)); in extended mode,
   debug messages arrive right away (for example the bit timing that was set).

To close: `GS_ReqSetDeviceMode` {mode 0}.

## Device flags

Used in `kDeviceMode.flags`, and reported as features in the capabilities.

| Bit | Value | Name | Meaning |
|---|---|---|---|
| 0 | `0x00001` | `GS_DevFlagListenOnly` | Silent mode: no ACK, no sending |
| 1 | `0x00002` | `GS_DevFlagLoopback` | External loopback; with ListenOnly: internal loopback |
| 3 | `0x00008` | `GS_DevFlagOneShot` | No automatic retransmission |
| 4 | `0x00010` | `GS_DevFlagTimestamp` | Add 1 µs timestamps to frames sent to the host |
| 5 | `0x00020` | `GS_DevFlagIdentify` | Identify supported (capability) |
| 8 | `0x00100` | `GS_DevFlagCAN_FD` | CAN FD supported (capability) |
| 10 | `0x00400` | `GS_DevFlagBitTimingFD` | Requests 10 / 11 supported (capability) |
| 11 | `0x00800` | `GS_DevFlagTermination` | Termination switchable (capability) |
| 13 | `0x02000` | `GS_DevFlagGetErrorState` | Request 14 supported (capability) |
| 14 | `0x04000` | `EXT_DevFlagProtocolExt` | Use the extended frame format and debug messages. Applies to all channels until all are closed |
| 15 | `0x08000` | `EXT_DevFlagSendUsbBlobs` | Pack waiting received frames into blobs |

Bit 15 was `EXT_DevFlagDisableTxEcho` in firmware before 29 May 2026; a frame's echo is now switched
off with marker 0 instead.

## Structures for requests

```c
struct kBitTiming          { u32 prop, seg1, seg2, sjw, brp; };   // prop is added to seg1; use 0
struct kDeviceMode         { u32 mode, flags; };                  // mode 0 = reset, 1 = start
struct kTimeMinMax         { u32 seg1_min, seg1_max, seg2_min, seg2_max, sjw_max, brp_min, brp_max, brp_inc; };
struct kCapabilityClassic  { u32 feature, fclk_can; kTimeMinMax time; };                    // 40 bytes
struct kCapabilityFD       { u32 feature, fclk_can; kTimeMinMax time_nom, time_data; };     // 72 bytes
struct kDeviceVersion      { u8 hal_major, hal_minor, hal_patch, channels_minus_1; u32 sw_version_bcd, hw_version_bcd; };
struct kBoardInfo          { u16 mcu_device_id; char mcu_name[25], board_name[25]; u32 board_flags; };  // 56 bytes
struct kFilter             { u8 operation; u32 filter, mask; u8 index, dest_channel, reserved[6]; };    // 17 bytes
struct kPinStatus          { u16 operation, pin_id; u32 reserved[2]; };                     // 12 bytes
struct kErrorState         { u32 state, rx_err, tx_err; };
```

`fclk_can` is the CAN clock in Hz (160 000 000 or 60 000 000); bit timing formulas:
[CAN bus guide](can-bus-guide.md#bit-timing-and-sample-point). `board_flags`: `0x1` = quartz in use.
`mcu_name` / `board_name` describe the flashed file, `mcu_device_id` the real processor.
`kPinStatus` to disable BOOT0: operation 5 (`PINOP_Disable`), pin 1 (`PINID_BOOT0`).

## Frames: legacy format

Without `EXT_DevFlagProtocolExt`, frames in both directions are `kHostFrameLegacy` (gs_usb), all on
interface 0:

```c
struct kHostFrameLegacy {
    u32 echo_id;     // host → device: any value except 0xFFFFFFFF; device → host: 0xFFFFFFFF = received frame,
                     //                otherwise the echo of a frame the host sent
    u32 can_id;      // ID | 0x80000000 (29-bit) | 0x40000000 (remote) | 0x20000000 (error frame)
    u8  can_dlc;     // 0…15
    u8  channel;     // 0-based
    u8  flags;       // 0x02 FDF, 0x04 BRS, 0x08 ESI
    u8  reserved;
    u8  data[8 or 64];
    u32 timestamp_us;  // only with GS_DevFlagTimestamp
};
```

Classic frames carry 8 data bytes, CAN FD frames always 64 — a CAN FD frame is 80 bytes on USB however
short it is. Every frame the host sends comes back as an echo immediately, acknowledged or not. This is
the format the Linux `gs_usb` driver uses; the firmware supports it for compatibility.

## Frames: extended format

With `EXT_DevFlagProtocolExt`, every message on the bulk endpoints starts with a 2-byte header:

```c
struct kHeader { u8 size; u8 msg_type; };   // size = whole message including header
```

| Type | Name | Direction | Content after the header |
|---|---|---|---|
| `0x0A` | `MSG_TxFrame` | host → device | `u8 flags, u32 can_id, u8 marker`, data |
| `0x0B` | `MSG_TxEcho` | device → host | `u8 marker` [, `u32 timestamp`] |
| `0x0C` | `MSG_RxFrame` | device → host | `u8 flags, u32 can_id` [, `u32 timestamp`], data |
| `0x0D` | `MSG_Error` | device → host | `u32 err_id, u8 err_data[8]` [, `u32 timestamp`] — see [error frames](#error-frames) |
| `0x0E` | `MSG_String` | device → host | ASCII text (debug message) |
| `0x0F` | `MSG_Busload` | device → host | `u8 percent` |
| `0x10` | `MSG_TxBlob` | host → device | blob of `MSG_TxFrame`s |
| `0x11` | `MSG_RxBlob` | device → host | blob of `MSG_RxFrame`s |

- There is no DLC: the number of data bytes is `size` minus the fixed part (8 for `MSG_TxFrame`;
  7 for `MSG_RxFrame`, 11 with timestamp). It must be a valid CAN length: 0…8 for classic frames;
  0…8, 12, 16, 20, 24, 32, 48 or 64 for CAN FD. Other lengths are rejected.
- `can_id` and `flags` are the same bits as in the legacy format.
- Remote requests: the DLC travels in the first (only) data byte.
- `marker` 1…255: the adapter answers with `MSG_TxEcho` once the frame was acknowledged on the bus;
  0 = no echo. Up to 67 frames can be queued in the adapter; wait for echoes before sending more.
- Timestamps (fields in brackets) are present only with `GS_DevFlagTimestamp`. 32-bit microseconds:
  the counter wraps after about 71 minutes.

**Blobs** carry several frames in one USB transfer:

```c
struct kBlob { u8 frame_count; u8 msg_type; };   // then frame_count messages, each with its own header
```

A blob is at most 2048 bytes. The host may always send `MSG_TxBlob`; the adapter sends `MSG_RxBlob`
only with `EXT_DevFlagSendUsbBlobs`, and only when several frames are waiting. A USB transfer from the
adapter can therefore contain one message or one blob; split it by the headers.

## Error frames

Errors keep the gs_usb error frame layout. In legacy mode they arrive as a `kHostFrameLegacy` with
`can_id & 0x20000000`; in extended mode as `MSG_Error`. Which errors are sent and how often:
[CAN bus guide](can-bus-guide.md#bus-errors).

`err_id` (or `can_id` without the error flag) — the bits this firmware sets:

| Bit | Meaning |
|---|---|
| `0x0001` | Transmit timeout (legacy mode; extended mode reports it in byte 5) |
| `0x0004` | Byte 1 contains bus state information |
| `0x0008` | Byte 2 contains a protocol error |
| `0x0020` | No ACK received |
| `0x0040` | Bus off |
| `0x0200` | CRC error (added by this firmware) |

gs_usb defines more bits (arbitration lost `0x0002`, bus error `0x0080`, restarted `0x0100`, …) that
the STM32 does not provide.

Data bytes:

| Byte | Meaning |
|---|---|
| 0 | 0 |
| 1 | Bus state: `0x04` / `0x08` Rx / Tx warning (≥ 96), `0x10` / `0x20` Rx / Tx passive (≥ 128), `0x40` back to active. Legacy mode also: `0x01` USB IN overflow, `0x02` Tx buffer overflow |
| 2 | Protocol error: `0x02` frame format, `0x04` bit stuffing, `0x08` dominant bit, `0x10` recessive bit |
| 3, 4 | Not used by this processor |
| 5 | Firmware flags (added by this firmware, in both modes): `0x01` Rx failed, `0x02` Tx failed, `0x04` Tx buffer overflow, `0x08` USB IN overflow, `0x10` Tx timeout |
| 6 | Transmit error counter |
| 7 | Receive error counter |

## Filters

`EXT_ReqSetFilter` with `kFilter`:

| `operation` | Meaning | Uses |
|---|---|---|
| 0 `FIL_HostClear` | Remove all host filters (channel closed) | — |
| 1 / 2 `FIL_HostPass_11` / `_29` | Add a host filter (up to 8) | `filter`, `mask` |
| 10 `FIL_BridgeClear` | Remove bridge filter `index` (0xFF = all) | `index` |
| 11 / 12 `FIL_BridgePass_11` / `_29` | Set bridge pass filter `index` (0…19) to `dest_channel` | all |
| 13 / 14 `FIL_BridgeBlock_11` / `_29` | Set bridge block filter `index` | all |

A frame matches when `(id & mask) == (filter & mask)`. Rules: [host filters](features.md#host-filters),
[CAN bridge](features.md#can-bridge).

## Entering DFU mode

Standard DFU class requests to the DFU interface (interface 1, `bmRequestType` `0x21` / `0xA1`):

1. `DFU_DETACH` (request 0, no data).
2. `DFU_GETSTATUS` (request 3, 6 bytes: status, poll timeout ×3, state, iString). The state tells:
   - `0` appIDLE — the adapter switches to the bootloader 300 ms later;
   - `1` appDETACH — BOOT0 was disabled and has been re-enabled: the user must reconnect the USB cable;
   - `10` dfuERROR — refused; `iString` holds the result code.

The bootloader then appears as `0483:DF11`. Flashing it follows ST's DfuSe protocol
([AN3156](reference/ST%20-%20AN3156%20-%20DFU%20Bootloader%20Requests.pdf)); the `.dfu` file format is
[UM0391](reference/ST%20-%20UM0391%20-%20DfuSe%20File%20Format.pdf).

## Windows driver installation

The firmware answers Windows' "Microsoft OS descriptor" requests (vendor code `0x20`), which tell
Windows to bind the built-in **WinUSB** driver without any installation, and give each interface a
device interface GUID:

| Interface | GUID |
|---|---|
| CAN channels | `{c15b4308-04d3-11e6-b3ea-6057189e6443}` (the usual Candlelight GUID) |
| DFU | `{c25b4308-04d3-11e6-b3ea-6057189e6443}` |

Classic firmwares answered only for interface 0 (or not at all), so Windows could not install a
driver for the DFU interface, or for anything. Software that looks for adapters by this GUID will not
find a device whose driver was installed by hand with Zadig, which assigns its own GUID; see
[Troubleshooting](troubleshooting.md#zadig).

**WinUSB pitfall**: WinUSB does not buffer IN transfers between `WinUsb_ReadPipe` calls. Keep a read
pending at all times (overlapped I/O with the `RAW_IO` pipe policy) or frames are lost or reordered;
before releasing the handle, abort the pipe (`WinUsb_AbortPipe`) and wait for the pending read to
complete. The C++ and C# samples show the reading part.
