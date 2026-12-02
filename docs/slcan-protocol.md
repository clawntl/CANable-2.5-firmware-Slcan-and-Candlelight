# Slcan protocol

Reference for software that talks to the **Slcan** firmware over its serial port. What the features
are for: [Features](features.md).

- [Basics](#basics)
- [Recommended start-up sequence](#recommended-start-up-sequence)
- [Commands](#commands): [configuration](#configuration) · [modes](#modes) · [bitrates](#bitrates) ·
  [filters](#filters) · [special](#special-commands) · [sending frames](#sending-frames)
- [What the adapter sends](#what-the-adapter-sends): [feedback](#feedback) · [responses](#responses) ·
  [events](#events) · [received frames](#received-frames)
- [Frame format](#frame-format)
- [Version information](#version-information)
- [Error reports](#error-reports)
- [Slcan versions](#slcan-versions)

## Basics

- The adapter is a USB CDC serial port: COM port on Windows, `/dev/ttyACM*` on Linux,
  `/dev/cu.usbmodem*` on macOS. The serial baud rate setting is ignored.
- Everything is ASCII. A command is **one character** (case-sensitive) followed by parameters and a
  carriage return `\r`. Hex digits may be upper or lower case.
- Commands may be sent back to back, several in one USB packet. When the adapter's receive buffers are full the
  host's write waits; no characters are lost. On STM32G0 they are executed more slowly
  ([why](firmware-development.md#the-main-loop-and-the-can-fifos)).
- On adapters with several CAN channels, a command for channel 2 starts with `&`, for channel 3 with
  `$` (`&O\r`). Everything the adapter sends about that channel carries the same prefix.
- Columns below: **When** = the CAN channel must be *closed*, *open*, or *any*. **Since** = the
  [Slcan version](#slcan-versions) that added it; *classic* = also in the classic Slcan firmware.

## Recommended start-up sequence

1. **`\rC\r`** — close the channel and reset it to defaults (bitrates, modes, filters, buffers).
   `C` never sends feedback, even in feedback mode, so it is safe to send first to an adapter in an
   unknown state. The leading `\r` ends any half-received command.
2. **`V\r`** — split the answer at tabs. **7 or more parts**: this firmware; read the
   [version](#version-information) to know which features exist. Fewer: a classic Slcan firmware.
3. **`MF\r`** — turn on feedback (or several modes at once, e.g. `MFEMDS\r`). From now on, wait for the
   `#` answer of each command before sending the next.
4. **`s…\r`** (or `S…`) — nominal bitrate.
5. **`y…\r`** (or `Y…`) — data bitrate, only for CAN FD. Setting it switches the channel to CAN FD.
6. **`F…\r`** — host filters, if wanted.
7. **`ON\r`** — open in normal mode.

## Commands

### Configuration

| Command | When | Since | Meaning |
|---|---|---|---|
| `O` | closed | classic | Open in the mode chosen with `M0` / `M1` |
| `ON` | closed | 100 | Open in normal mode |
| `OS` | closed | 100 | Open in silent (listen-only) mode: no ACK, no sending |
| `OI` | closed | 100 | Open in internal loopback mode: sent frames are received back, nothing goes to the bus |
| `OE` | closed | 100 | Open in external loopback mode: frames go to the bus and are received back |
| `C` | any | classic | Close and reset everything to defaults. **No feedback** |
| `V` | any | classic | [Version information](#version-information) |
| `L<n>` | any | 100 | Busload report every n × 100 ms (`L10` = every second; n = 0…100, `L0` = off) |

### Modes

Upper case switches on, lower case off. Several can be combined in one command: `MFEMDS`.

| Command | When | Since | Meaning |
|---|---|---|---|
| `M0` / `M1` | closed | classic | `O` opens in normal / silent mode |
| `A1` / `A0` | closed | classic | Automatic retransmission on (default) / off (one-shot) |
| `MA` / `Ma` | closed | 100 | Same as `A1` / `A0` |
| `MF` / `Mf` | any | 100 | [Feedback](#feedback) `#`-codes / classic `\r` and BEL |
| `ME` / `Me` | any | 100 | [Error reports](#error-reports) on / off |
| `MM` / `Mm` | any | 100 | Transmit confirmations (echo markers) on / off |
| `MD` / `Md` | any | 100 | Debug messages on / off |
| `MS` / `Ms` | any | 100 | Mark received CAN FD frames whose sender is error passive (ESI) |
| `MI` / `Mi` | any | 100 | Identify: blink the LEDs / stop |
| `MR` / `Mr` | any | 100 | Termination resistor on / off — no current board supports it (`#6`) |

### Bitrates

**Fixed bitrates** (sample point 75 % unless noted):

| Command | Nominal bitrate | | Command | Data bitrate (CAN FD) |
|---|---|---|---|---|
| `SD` | 5 kbit/s | | `Y0` | 500 kbit/s |
| `S0` | 10 kbit/s | | `Y1` | 1 Mbit/s |
| `S1` | 20 kbit/s | | `Y2` | 2 Mbit/s ¹ |
| `SC` | 33.333 kbit/s | | `Y4` | 4 Mbit/s ¹ |
| `S2` | 50 kbit/s | | `Y5` | 5 Mbit/s |
| `SB` | 62.5 kbit/s | | `Y8` | 8 Mbit/s, 50 % (not on STM32G0B1) |
| `SA` | 75 kbit/s (≈ 74.6 %) | | | |
| `S9` | 83.333 kbit/s | | | |
| `S3` | 100 kbit/s | | | |
| `S4` | 125 kbit/s | | | |
| `S5` | 250 kbit/s | | | |
| `S6` | 500 kbit/s | | | |
| `S7` | 800 kbit/s (≈ 74.6 % on STM32G0B1) | | | |
| `S8` | 1 Mbit/s | | | |

¹ 60 % on the STM32G0B1 (60 MHz CAN clock).

**Exact bitrates**: `s<BRP>,<Seg1>,<Seg2>,<SJW>` (nominal) and `y<BRP>,<Seg1>,<Seg2>,<SJW>` (data),
decimal, channel closed. Example for the 160 MHz clock: `s2,139,20,20` = 500 kbit/s at 87.5 %
(160 MHz / 2 / 160 TQ, sample point after 140 TQ), `y2,29,10,10` = 2 Mbit/s at 75 % (same prescaler, as
recommended). The maxima for each value are in `V` → `Limits`. Formulas: [CAN bus guide](can-bus-guide.md#bit-timing-and-sample-point).

> Use `s` / `y` for a real CAN FD bus. `S` / `Y` cannot set the sample points that the bus uses, and
> wrong sample points end in error passive or bus off. They are fine between two adapters on a desk.

A bitrate above the transceiver's limit is refused with `#=`.

### Filters

ID and mask are hex: 3 digits each for 11-bit, 8 digits each for 29-bit. Channel closed (host
filters) or any (bridge filters). How they work: [host filters](features.md#host-filters),
[CAN bridge](features.md#can-bridge).

| Command | Since | Meaning |
|---|---|---|
| `F7E8,7FF` | 100 | Host filter: only ID 7E8 |
| `F18DA00F1,1FFF00FF` | 100 | Host filter: 29-bit IDs 18DAxxF1 |
| `F7E0,7F0;720,7F0;730,7F0` | 100 | Several host filters (up to 8 in total), separated by `;` |
| `f` | 100 | Remove all host filters |
| `F:P<ii>=<id>,<mask>><ch>` | 104 | Bridge pass filter at index ii (hex 00…13) forwarding to channel ch (0 = first) |
| `F:B<ii>=<id>,<mask>><ch>` | 104 | Bridge block filter |
| `f:<ii>` | 104 | Remove bridge filter ii; `f:FF` removes all (bridge off) |

### Special commands

| Command | When | Since | Meaning |
|---|---|---|---|
| `*DFU` | any | 100 | Enter DFU mode 300 ms after answering. `#<` = BOOT0 was disabled: reconnect the USB cable |
| `*Boot0:Off` | closed | 100 | Disable the BOOT0 pin ([why](adapters.md#the-boot0-problem)); `#6` on boards that do not need it |
| `*Boot0:?` | any | 100 | BOOT0 state: `+1` enabled, `+0` disabled |
| `*Flash:<ss>=<hex data>` | any | 102 | Write up to 2000 bytes to flash segment ss (hex 00…FF): `*Flash:00=48656C6C6F` |
| `*Flash:<ss>?` | any | 102 | Read segment ss: `+48656C6C6F` |

### Sending frames

Channel open. Format: see [frame format](#frame-format).

| Command | Frame |
|---|---|
| `t` / `T` | Classic, 11-bit / 29-bit ID |
| `r` / `R` | Remote request, 11-bit / 29-bit ID |
| `d` / `D` | CAN FD without bitrate switch, 11-bit / 29-bit |
| `b` / `B` | CAN FD with bitrate switch (BRS), 11-bit / 29-bit |

## What the adapter sends

### Feedback

Every command except `C` is answered. Without `MF`:

| Answer | Meaning |
|---|---|
| `\r` | Success |
| BEL (`\x07`) | Failure (no reason given) |

With `MF`:

| Answer | Meaning |
|---|---|
| `#\r` | Success |
| `#1\r` | Unknown command |
| `#2\r` | Invalid parameter |
| `#3\r` | The channel must be open |
| `#4\r` | The channel must be closed |
| `#5\r` | The processor's driver (HAL) reported an error |
| `#6\r` | Not supported by this board / processor |
| `#7\r` | Transmit buffer full (frames are not being acknowledged) |
| `#8\r` | Bus off |
| `#9\r` | Cannot send in silent mode |
| `#:\r` | No bitrate set (open, or a CAN FD frame without data bitrate) |
| `#;\r` | Writing the option bytes failed |
| `#<\r` | Reconnect the USB cable (a hardware reset is needed) |
| `#=\r` | Parameter out of range |

### Responses

| Answer | Meaning |
|---|---|
| `+<text>\r` | Text answer to `V` and `*Boot0:?` |
| `+<hex>\r` | Data answer to `*Flash:ss?` |

### Events

Sent whenever they happen, between other answers:

| Event | Enabled by | Meaning |
|---|---|---|
| `M<xx>\r` | `MM` | The frame sent with marker xx was acknowledged on the bus |
| `E<8 hex digits>\r` | `ME` | [Error report](#error-reports) |
| `L<nn>\r` | `L<n>` | Busload in percent (decimal; not sent while 0) |
| `><text>\r` | `MD` | Debug message, e.g. the bit timing actually set |

### Received frames

Same letters and format as [sending](#sending-frames).

## Frame format

```
[channel prefix] <type> <ID> <DLC> <data> [ESI 'S' | echo marker]
```

- **ID**: 3 hex digits (11-bit) or 8 hex digits (29-bit).
- **DLC**: one hex digit. Classic: `0`…`8` = number of bytes. CAN FD: `0`…`8`, then `9` = 12,
  `A` = 16, `B` = 20, `C` = 24, `D` = 32, `E` = 48, `F` = 64 bytes.
- **Data**: two hex digits per byte, as many as the DLC says. Remote requests carry a DLC but no data.
- **Received** frames: with `MS`, a trailing `S` means the sender was error passive (ESI).
- **Sent** frames: with `MM`, two hex digits after the data are the marker (`01`…`FF`); `00` = no
  confirmation for this frame.
- Anything else after the data is a syntax error.

| Direction | Frame | Slcan |
|---|---|---|
| both | `18AABBCC: 11 22 33 44 55` | `T18AABBCC51122334455` |
| both | `7E0: 11 22 33 44 55 66 77 88 99 AA BB CC` (CAN FD) | `d7E09112233445566778899AABBCC` |
| received | `7E0: 11 … 88` (CAN FD, BRS, sender error passive) | `b7E081122334455667788S` |
| sent | `7E0: 11 22 33 44 55 66` with marker 3F | `t7E061122334455663F` |
| both | `101: AA BB CC DD EE FF` on channel 2 | `&t1016AABBCCDDEEFF` |

A send with confirmation, in feedback mode:

```
→ t7E061122334455663F\r
← #\r          accepted
← M3F\r        acknowledged on the bus
```

## Version information

`V` answers with tab-separated `key: value` fields, starting with `+`:

```
+Board: WeAct Studio v2\tMCU: STM32G431\tDevID: 1128\tFirmware: 2494977\tSlcan: 105\tClock: 160\t
Channels: 1\tQuartz: Yes\tLimits: 512,256,128,128,32,32,16,16\tHAL: 1.2.5\tSerial: 207A36B351435004\r
```

(one line; wrapped here)

| Key | Example | Since | Meaning |
|---|---|---|---|
| `Board` | `WeAct Studio v2` | 100 | Board the firmware was built for |
| `MCU` | `STM32G431` | 100 | Processor the firmware was built for |
| `DevID` | `1128` | 100 | Device ID of the actual processor, decimal (1128 = 0x468 = STM32G431/441) |
| `Firmware` | `2494977` | 100 | Firmware version, decimal; in hex it is the date: 0x261201 = 2026-12-01 |
| `Slcan` | `105` | 100 | [Slcan version](#slcan-versions): which commands exist |
| `Clock` | `160` | 100 | CAN clock in MHz |
| `Channels` | `1` | 101 | Number of CAN channels |
| `Quartz` | `Yes` | 101 | `Yes` = a quartz is in use; `No` = internal oscillator (or a file without quartz support) |
| `Limits` | `512,256,128,128,32,32,16,16` | 100 | Maximum BRP, Seg1, Seg2, SJW for `s`, then for `y` |
| `HAL` | `1.2.5` | 103 | Version of ST's driver library |
| `Serial` | `207A36B351435004` | 102 | The processor's unique serial number |

`Board` and `MCU` describe the *file* that was flashed; `DevID` the real processor.

## Error reports

With `ME`, the adapter sends `E` plus 8 hex digits when an error is present: at once for the first,
then at most every 100 ms when it changes and every 3 s while it lasts
([details](can-bus-guide.md#bus-errors)).

| Digits | Meaning | Values |
|---|---|---|
| 1 | Bus state | `0` active, `1` warning, `2` passive, `3` bus off |
| 2 | Last protocol error | `0` none, `1` bit stuffing, `2` frame format, `3` no ACK, `4` recessive bit, `5` dominant bit, `6` CRC |
| 3–4 | Firmware flags (combined) | `01` Rx failed, `02` Tx failed, `04` Tx buffer overflow, `08` USB IN overflow, `10` Tx timeout |
| 5–6 | Transmit error counter | `00`…`FF` |
| 7–8 | Receive error counter | `00`…`FF` |

`E231080C` = bus passive, no ACK, Tx timeout, 128 transmit errors, 12 receive errors.

## Slcan versions

`V` → `Slcan` tells which commands exist:

| Version | Added |
|---|---|
| 100 | First version of this firmware: everything not listed below |
| 101 | Multi-channel adapters (`&`, `$`), `Channels` and `Quartz` in `V` |
| 102 | User data in flash (`*Flash`), `Serial` in `V` |
| 103 | Bitrates `SA`…`SD`, `HAL` in `V` |
| 104 | Bridge filters |
| 105 | Classic `\r` / BEL answers when feedback mode is off |
