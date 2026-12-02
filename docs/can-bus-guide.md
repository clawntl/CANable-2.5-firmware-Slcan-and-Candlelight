# CAN bus guide

The CAN knowledge you need to get a connection working and to understand what the adapter reports.

- [Wiring and termination](#wiring-and-termination)
- [Bit timing and sample point](#bit-timing-and-sample-point)
- [CAN FD: two bitrates](#can-fd-two-bitrates)
- [Acknowledge, errors and bus states](#acknowledge-errors-and-bus-states)
- [Bus errors](#bus-errors)
- [Busload](#busload)
- [Timing on the host](#timing-on-the-host)

## Wiring and termination

CAN uses two wires, **CAN_H** and **CAN_L**, plus a common ground. A receiver looks only at the
voltage *difference* between them, so interference that hits both wires equally cancels out.

- **Recessive** (logical 1, idle): both wires at about 2.5 V, difference ≈ 0 V.
- **Dominant** (logical 0): the transmitter pulls CAN_H to about 3.5 V and CAN_L to about 1.5 V,
  difference ≈ 2 V. A dominant bit always wins over a recessive one; arbitration is built on that.

A CAN bus is one line with a **120 Ω resistor at each end** (60 Ω measured between CAN_H and CAN_L
with the power off). Without termination, signals reflect from the cable ends and the controllers
see corrupted bits: you get errors up to *bus off* even on a short cable. Two adapters on a desk: switch
on the termination in both. A vehicle: it is already terminated, switch yours off.

## Bit timing and sample point

Each bit is divided into **time quanta** (TQ). The CAN clock is divided by the **prescaler** (BRP) to
get the length of one TQ. A bit is then:

```
| Sync (1 TQ) |      Segment 1       | Segment 2 |
                                     ^ sample point
```

| | Formula |
|---|---|
| Bitrate | `CAN clock / BRP / (1 + Seg1 + Seg2)` |
| Sample point | `(1 + Seg1) / (1 + Seg1 + Seg2)` |
| Resynchronisation step (SJW) | normally `min(Seg1, Seg2)` |

Example with the 160 MHz clock: 500 kbit/s at 75 % → BRP 20 gives 8 MHz = 16 TQ per bit →
Seg1 11, Seg2 4 (1 + 11 = 12 of 16 = 75 %).

The **sample point** is where in the bit the controller reads the bus. Later (85–90 %) allows longer
cables; earlier is more tolerant of imprecise clocks. On classic CAN the exact value rarely matters
for a bench test, but **all nodes on a real bus must use the same sample points**, and on CAN FD they
are essential.

Rules that avoid trouble:

1. Use the **smallest prescaler** that works. Smaller TQ = finer resynchronisation. Two settings can
   give the same bitrate and sample point and still behave differently: 500 k / 2 M with BRP 2 works,
   the same with BRP 10 can end in bus off when sending with bitrate switch.
2. On CAN FD, use the **same prescaler** for the arbitration and the data phase (ST's recommendation).
3. Set **SJW = min(Seg1, Seg2)**.

You rarely compute this by hand: CAN Bench and the [samples](../Samples/) search for the best values.
The firmware tells you the processor's limits for BRP, Seg1, Seg2 and SJW (Slcan `V` →
`Limits`, Candlelight `GS_ReqGetCapabilities`/`…FD`), and in extended mode it reports what you
actually set when the channel opens:

```
Nominal: 500k baud, 87.5%; Data: 2M baud, 75.0%; Perfect match: Yes
```

*Perfect match: Yes* means both phases use the same prescaler.

The Slcan commands `S0`…`SD` and `Y0`…`Y8` set fixed bitrates at 75 % (50 % for `Y8`). Fine between two
adapters on a desk; for a real CAN FD bus use `s` / `y` with your own values, see the
[Slcan protocol](slcan-protocol.md#bitrates).

## CAN FD: two bitrates

A CAN FD frame starts at the normal (**nominal** or arbitration) bitrate. If the frame has the
**BRS** (bit rate switch) flag, the controllers switch to the faster **data** bitrate exactly at the
sample point of the BRS bit, and back before the acknowledge. That is why both sample points must
match on every node: a different data-phase sample point means the controllers switch at different
moments.

At high data rates, the delay of the transceiver chip matters. The processor measures it on the first
frame sent with BRS and compensates automatically; in extended mode the firmware reports it:

```
Measured transceiver chip delay: 131 ns
```

Typical transceivers are around 50 ns; isolated ones such as the ADM3050 are slower, which the
compensation handles.

Frames with BRS need a data bitrate to be set; a CAN FD frame with more than 8 data bytes cannot be
sent on a classic CAN bus.

## Acknowledge, errors and bus states

**Acknowledge.** Every node that receives a frame correctly (valid CRC) sets the ACK bit at the end of
the frame — every node, whether or not it is interested in that ID. A transmitter that sees no ACK
knows that nobody received the frame and sends it again. So on a working bus, *everything* is always
acknowledged, and "no ACK received" usually means: no other node, wrong bitrate, or a wiring problem.
A single adapter alone on a bus can never get an ACK.

**Collisions.** A transmitter reads back every bit it sends. During arbitration (the ID), a dominant
bit from another node simply means the other frame has priority, and the loser retries later. After
arbitration, reading back a different bit is an error: two nodes are sending data at once, typically
because of a wrong bitrate or sample point.

**Error counters and states.** Each controller counts transmit and receive errors and changes state
with them — in hardware, so that one faulty node cannot block the bus for long:

| State | Error count | Behaviour |
|---|---|---|
| Error active | < 96 | normal |
| Warning | ≥ 96 | normal, early warning |
| Error passive | ≥ 128 | may not interrupt others' frames with error flags; retransmits continue |
| Bus off | > 248 transmit errors | transmitter switched off |

*Error passive* is misleading: with automatic retransmission on and nobody acknowledging, the
controller keeps resending the same frame back to back, filling the bus.

## Bus errors

The classic Slcan firmware reported no errors at all and classic Candlelight reported them
crudely, flooding the host. This firmware reports them in a controlled way:

- the **first** error immediately;
- a **changed** error state no sooner than 100 ms after the previous report;
- an **unchanged** error again every 3 seconds while it lasts.

Each report contains the bus state, the last protocol error, the firmware's own error flags and both
error counters. Typical sequence with nobody else on the bus:

```
Send 14A90022: 01 02 03 04 05 06 07 08        ← no echo: not acknowledged
Bus Active, Tx Errors: 8                       ← first error at once
Bus Passive, No ACK received, Tx Errors: 128   ← next report after 100 ms
Bus Passive, No ACK received, Tx Errors: 128   ← repeated every 3 s
```

and with two adapters at different bitrates:

```
Bus Passive, Bit stuffing error, Tx Errors: 128, Rx Errors: 8
Bus Off, Frame format error, Tx Errors: 248, Rx Errors: 127
```

**Protocol errors** (what the controller saw last):

| Error | Usual cause |
|---|---|
| No ACK received | No other node, wrong bitrate, broken wiring |
| Bit stuffing error | Wrong bitrate or sample point; noise. (After 5 equal bits the sender inserts an opposite *stuff bit*; a receiver that sees 6 equal bits knows something is wrong.) |
| Frame format error | A fixed-value bit had the wrong value: wrong bitrate, noise |
| Recessive / dominant bit error | The bus did not show what this node sent: collision, wiring, wrong timing |
| CRC error | Corrupted frame: noise, termination, cable length |

**Firmware error flags** (added by this firmware):

| Flag | Meaning |
|---|---|
| Tx timeout | A frame waited 500 ms without being acknowledged. The firmware then cancels all pending transmissions, so the controller stops flooding the bus with retries |
| Tx buffer overflow | The host sent more frames than the adapter can queue (64 + 3 in the hardware). The host must wait for transmit confirmations — see [Features](features.md#transmit-confirmations-echo-markers) |
| USB IN overflow | CAN traffic arrives faster than USB (12 Mbit/s) can carry it. Use filters, or one adapter per busy bus |
| Rx failed / Tx failed | The firmware could not keep up with the CAN hardware, or a frame could not be sent (closed channel, silent mode, bus off) |

**Bus off** blocks the controller completely. The firmware starts a recovery by itself after
reporting it (and reports `>> Start recovery from Bus Off` / `<< Successfully recovered`). Fix the
cause first, or it happens again. While the adapter is bus off or has a firmware error flag, both
LEDs are on.

## Busload

In extended mode the firmware estimates the share of time the bus is busy and reports it in an
interval you choose (100 ms steps, up to 10 s; nothing is sent while the load is zero). It counts the
bits of each frame and estimates stuff bits, so treat it as ±10 %. The
[sample applications](../Samples/) include a demo that loads the bus to 100 %.

## Timing on the host

From the host's view, a classic 500 kbit/s frame with 8 data bytes takes roughly half a millisecond
from one program to another: USB transfer on the sender (~80 µs), firmware (~35 µs), the frame on the
bus (~240 µs), firmware and USB on the receiver. The sender gets its transmit confirmation at about
the same moment the receiver gets the frame.

For timestamps, the host's high-resolution clock is usually the better choice (see
[Features](features.md#timestamps)).
