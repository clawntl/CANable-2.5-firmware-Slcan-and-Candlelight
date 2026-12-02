# Adapters

This firmware runs on CANable 2.0-style adapters with an STM32**G431**, STM32**G473** or STM32**G0B1**
processor. The older CANable 1.0 adapters (STM32F0/F1/F3) are not supported: they have no CAN FD
hardware.

- [Which file for which adapter](#which-file-for-which-adapter)
- [What the columns mean](#what-the-columns-mean)
- [Notes per adapter](#notes-per-adapter)
- [The BOOT0 problem](#the-boot0-problem)
- [Termination resistor](#termination-resistor)

## Which file for which adapter

| Photo | Adapter | Board in file name | Processor | Quartz | CAN clock | Channels | Transceiver | Isolated | Max. data rate | BOOT0 |
|---|---|---|---|---|---|---|---|---|---|---|
| <img src="images/adapters/weactstudiov2.png" width="120" alt="WeAct Studio USB2CANFD v2"> | [WeAct Studio USB2CANFD v2](images/adapters/weactstudiov2.jpg) | `WeActStudioV2` | STM32G431 | 16 MHz | 160 MHz | 1 | CA-IS2062 | yes | 5 Mbit/s | fine |
| <img src="images/adapters/weactstudiov1.png" width="120" alt="WeAct Studio USB2CANFD v1"> | [WeAct Studio USB2CANFD v1](images/adapters/weactstudiov1.jpg) | `WeActStudioV1` | STM32G0B1 | 16 MHz | 60 MHz | 1 | SIT1044 | yes | 5 Mbit/s | fine ¹ |
| <img src="images/adapters/mks-makerbase.png" width="120" alt="MKS Makerbase"> | [MKS Makerbase](images/adapters/mks-makerbase.jpg) ([board](images/adapters/board-mks-makerbase.jpg)) | `Multiboard` | STM32G431 | none | 160 MHz | 1 | ADM3050 | yes | 10 Mbit/s | bad |
| <img src="images/adapters/unknown.png" width="120" alt="no photo yet"> | MKS Makerbase V2.5 | `MakerbaseV25` | STM32G431 | 8 MHz | 160 MHz | 1 | ADM3050 | yes | 10 Mbit/s | fine |
| <img src="images/adapters/jhoinrch-rh02-plus.png" width="120" alt="Jhoinrch RH02 Plus"> | [Jhoinrch RH02 Plus](images/adapters/jhoinrch-rh02-plus.jpg) | `Jhoinrch` ² | STM32G431 | 25 MHz | 160 MHz | 1 | SIT1051 | no | 5 Mbit/s | fine |
| <img src="images/adapters/jhoinrch-rh02-elite.png" width="120" alt="Jhoinrch RH02 Elite"> | [Jhoinrch RH02 Elite](images/adapters/jhoinrch-rh02-elite.jpg) | `Jhoinrch` ² | STM32G431 | 25 MHz | 160 MHz | 1 | ADM3050 | yes | 10 Mbit/s | fine |
| <img src="images/adapters/dsd-tech-31a.png" width="120" alt="DSD Tech SH-C31A / SH-C31B"> | [DSD Tech SH-C31A / SH-C31B](images/adapters/dsd-tech-31a.jpg) | `Multiboard` | STM32G431 | none | 160 MHz | 1 | TJA1051 | no | 5 Mbit/s | bad |
| <img src="images/adapters/dsd-tech-31g.png" width="120" alt="DSD Tech SH-C31G"> | [DSD Tech SH-C31G](images/adapters/dsd-tech-31g.jpg) | `Multiboard` | STM32G431 | none | 160 MHz | 1 | TJA1051 | yes | 5 Mbit/s | unusable without fix |
| <img src="images/adapters/unknown.png" width="120" alt="no photo yet"> | DSD Tech SH-C32A | `DsdTechC32A` | STM32G431 | 25 MHz | 160 MHz | 1 | TJA1051 | — | 5 Mbit/s | fine |
| <img src="images/adapters/walfront.png" width="120" alt="Walfront"> | [Walfront](images/adapters/walfront.jpg) (G431) | `Multiboard` | STM32G431 | none | 160 MHz | 1 | TJA1051 | no | 5 Mbit/s | bad |
| <img src="images/adapters/walfront.png" width="120" alt="Walfront"> | [Walfront](images/adapters/walfront.jpg) (G473) | `Multiboard` | STM32G473 | none | 160 MHz | 1 | TJA1051 | no | 5 Mbit/s | bad |
| <img src="images/adapters/openlightlabs.png" width="120" alt="Openlight Labs CANable 2.0"> | [Openlight Labs CANable 2.0](images/adapters/openlightlabs.jpg) | `OpenlightLabs` | STM32G431 | none | 160 MHz | 1 | TJA1051 | no | 5 Mbit/s | bad |
| <img src="images/adapters/oleksii-solo.png" width="120" alt="Oleksii CAN-Module Solo"> | [Oleksii CAN-Module Solo](images/adapters/oleksii-solo.jpg) | `OleksiiSolo` | STM32G431 | 8 MHz | 160 MHz | 1 | TJA1044 | yes | 5 Mbit/s | unusable without fix |
| <img src="images/adapters/oleksii-dual.png" width="120" alt="Oleksii CAN-Module Dual"> | [Oleksii CAN-Module Dual](images/adapters/oleksii-dual.jpg) | `OleksiiDual` | STM32G473 | 8 MHz | 160 MHz | **2** | TJA1044 | yes | 5 Mbit/s | unusable without fix |
| <img src="images/adapters/bigtreetech-u2c.png" width="120" alt="BigTreeTech U2C v2"> | [BigTreeTech U2C v2](images/adapters/bigtreetech-u2c.jpg) | `BigTreeTechU2C` | STM32G0B1 | 8 MHz | 60 MHz | 1 | TJA1050 | no | 1 Mbit/s, no CAN FD | fine |

¹ Only after the vendor's locked bootloader has been removed, see below.

² Jhoinrch adapters made before 2026 have no quartz: use `Multiboard`.

**Not in the table?** Many adapters are the same board sold under different names. Compare the
photos (click an adapter's name for the full-size photo) and the schematics in [images/adapters](images/adapters/); boards without a quartz that use the
STM32G431 usually work with `Multiboard`. If the LEDs stay dark or CAN does not work, flash another
file: a wrong file cannot damage the adapter.

The file must match the **processor**: a file built for another processor may not start at all.

## What the columns mean

- **Quartz** — boards with a quartz crystal have a precise clock. Boards without one use the
  processor's internal RC oscillator, which is about 1 % accurate: fine for classic CAN on a bench,
  less ideal for high CAN FD data rates and long buses. The firmware reports whether it uses a quartz.
- **CAN clock** — the clock the bit timing is derived from. 160 MHz divides evenly into all common
  CAN and CAN FD bitrates with the usual sample points. The STM32G0B1 runs CAN at 60 MHz, which gives
  fewer sample point choices at high data rates and no 8 Mbit/s. (The classic firmwares used 170 MHz,
  which cannot produce 2, 4, 5 or 8 Mbit/s with clean sample points; this firmware uses 160 MHz.)
- **Transceiver / max. data rate** — the CAN transceiver chip limits the fastest CAN FD data phase.
  The firmware refuses bitrates above the limit (feedback "parameter out of range").
- **Isolated** — the CAN side is galvanically isolated from USB. Recommended when connecting to
  vehicles or machines with their own power supply.
- **BOOT0** — whether the adapter can fall into DFU mode by itself, see [below](#the-boot0-problem).

## Notes per adapter

### WeAct Studio USB2CANFD v2

Inexpensive, isolated, has a BOOT button and a correct hardware design. A good default choice.
[Schematic](images/adapters/schematic-weactstudio-usb2canfd-v2.pdf).

### WeAct Studio USB2CANFD v1

Small (4 × 2 cm), STM32G0B1 with a 60 MHz CAN clock; slower than the STM32G4 boards
([measurements](firmware-development.md#testing)). [Schematic](images/adapters/schematic-weactstudio-usb2canfd-v1.pdf).
It ships with the vendor's own update program in flash instead of using the processor's
bootloader: the BOOT0 pin is disabled and the flash is read- and write-protected, so the adapter
cannot be put into DFU mode and flashed like the others. To use this firmware you have to remove the
protection first with an ST-Link programmer (SWD pins) and STM32CubeProgrammer: remove the read
protection (this erases the flash) and enable BOOT0 in the option bytes. After that it behaves like
any other adapter. Prefer the v2.

### MKS Makerbase

Isolated, 10 Mbit/s capable, no quartz. Older boards fall into DFU mode by themselves when USB power
flickers (see [BOOT0](#the-boot0-problem)): disable BOOT0 once. The V2.5 board has an 8 MHz quartz and
a hardware fix for BOOT0 ([schematic](images/adapters/schematic-mks-makerbase-v2.5.pdf)); it needs the
`MakerbaseV25` file, which also switches on its CAN transceiver.

### Jhoinrch RH02 Plus / Elite

Ship with this firmware family. Since 2026 they have a 25 MHz quartz. The Elite is isolated and
10 Mbit/s capable. [Schematic of the Elite](images/adapters/schematic-canable-jhoinrch-rh02-elite.pdf).

### DSD Tech

The SH-C31 models have no quartz and the BOOT0 problem; the SH-C31G is affected badly enough that it
must have BOOT0 disabled before it is usable. The SH-C32A has a 25 MHz quartz and a correct design
([schematic](images/adapters/schematic-dsd-tech-sh-c32a.pdf)). DSD Tech publishes schematics and
layouts on [GitHub](https://github.com/dsdtech-official/can-adapters).

### Oleksii CAN-Module Solo / Dual

Bare boards from [can-module.com](https://can-module.com). The Dual has two CAN channels (see
[multi-channel adapters](features.md#multi-channel-adapters)). Both stay in DFU mode after flashing until
BOOT0 is disabled: flash, then disable BOOT0 (CAN Bench: *Disable pin BOOT0*), then replug.

### BigTreeTech U2C v2

Made for 3D printers (Klipper). Classic CAN only, up to 1 Mbit/s; no Rx/Tx LEDs (the status LED is on
in DFU mode and off when the firmware runs).

## The BOOT0 problem

The STM32G431 in the small 48-pin package has only two pin pairs that can carry CAN: one is taken by
USB, and the other shares the **CAN receive** pin with **BOOT0**, the pin that decides at power-up
whether the processor starts the firmware or the bootloader. While the CAN transceiver is powered,
it drives that pin high (the idle CAN level), so the processor starts the bootloader instead of the
firmware.

Good designs keep the pin low during power-up (WeAct v2, Jhoinrch, MKS V2.5, DSD SH-C32A). Others
only delay the transceiver's power supply, and a short power dip (moving the plug, rebooting the
computer) is enough to land in DFU mode. On the worst boards it happens every time.

The fix is in software: the firmware can **disable BOOT0** in the processor's option bytes, so the
processor always starts the firmware.

- CAN Bench: *Firmware Update* → *Disable pin BOOT0*. Slcan: `*Boot0:Off`. Candlelight: `EXT_ReqSetPinStatus`.
- After that the BOOT button and jumper are ignored. To update the firmware, use *Enter DFU mode*
  from software: the firmware re-enables BOOT0 first. If BOOT0 was disabled, the processor needs a
  real reset for that to take effect, so the firmware asks you to **replug the USB cable** once.
- Only offered on boards that need it; on the others the command reports "not supported".

## Termination resistor

Most adapters have a switch or jumper for a 120 Ω termination resistor. A CAN bus needs exactly two,
one at each end of the cable:

- On a **desk** with two adapters: switch it **on** in both.
- On a **vehicle** or machine that is already terminated: switch it **off**.

No current board can switch the resistor from software (Slcan `MR` and Candlelight
`GS_ReqSetTermination` report "not supported"). More in the [CAN bus guide](can-bus-guide.md#wiring-and-termination).
