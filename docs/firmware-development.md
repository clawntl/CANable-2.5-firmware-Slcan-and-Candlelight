# Firmware development

How the firmware is built, how the code is organised, and how to add boards, processors and releases.
Changes to the protocol must stay compatible with [CAN Bench](https://github.com/clawntl/can-bench),
which uses this firmware; change both together.

- [Building](#building)
- [Flashing a build](#flashing-a-build)
- [How the code is organised](#how-the-code-is-organised)
- [Adding a board](#adding-a-board)
- [Adding a quartz frequency](#adding-a-quartz-frequency)
- [Adding a processor](#adding-a-processor)
- [The USB stack](#the-usb-stack)
- [Versions](#versions)
- [Continuous integration and releases](#continuous-integration-and-releases)
- [Documentation](#documentation)

## Building

### Linux

```sh
sudo apt install gcc-arm-none-eabi libnewlib-arm-none-eabi make python3 ccache   # Debian / Ubuntu
sudo pacman -S arm-none-eabi-gcc arm-none-eabi-newlib make python ccache           # Arch / CachyOS

./Build/build_all.sh          # every firmware for every board → Release/*.dfu
./Build/build_all.sh out      # … into out/
```

`build_all.sh` runs every `Build/Make_*` makefile, then wraps each `.bin` into a DfuSe `.dfu` with
[`Build/bin2dfu.py`](../Build/bin2dfu.py) (one target "Internal Flash" at `0x08000000`, USB ID
`0483:DF11`). With `ccache` installed a full rebuild takes seconds. A single target:

```sh
make -s -f Build/Make_G431_Candle_WeActStudioV2   # → Build/STM32G431_Candlelight_WeActStudioV2/*.bin, .hex, .elf
```

The makefiles always rebuild from scratch (`build_all.sh` deletes `Build/STM32*` first): the compiler
does not track header dependencies here. Any recent `arm-none-eabi-gcc` works (CI uses 13.2).

### Windows

`Build.cmd` offers a menu of targets. It needs `make` and `arm-none-eabi-gcc` on the `PATH`, for example
from ST's *STM32CubeCLT* plus MinGW `make`; MinGW's `mkdir.exe` must be available as `mmkdir.exe`
(the makefiles call it that, because Windows' own `mkdir` takes other options).

## Flashing a build

```sh
sudo dfu-util -d 0483:df11 -a 0 -s 0x08000000:leave -D Build/STM32G431_Candlelight_WeActStudioV2/*.bin
sudo dfu-util -d 0483:df11 -a 0 -s :leave -D "Release/Candlelight2.5 - WeActStudioV2 - STM32G431.dfu"
```

or `make -f Build/Make_… flash`, or CAN Bench's *Add file…*. Put the adapter into DFU mode first
([how](getting-started.md#3-put-the-adapter-into-firmware-update-dfu-mode)).

## How the code is organised

Slcan and Candlelight share everything except the USB device class and the command interpreter.
Each makefile defines `TARGET_FIRMWARE` (`Slcan` / `Candlelight`), `TARGET_BOARD`, `TARGET_MCU` and
`QUARTZ_FREQU`, and compiles the common files plus one of the two subfolders.

```
Firmware/
  main.c          start-up and the main loop
  settings.h      per-board settings (the only file to touch for a new board) and shared enums
  system.c        clock set-up (quartz or internal oscillator → PLL), option bytes (BOOT0), user flash
  can.c           FDCAN: open/close, bit timing, filters, bridge, transmit queue and timeout, busload,
                  bus-off recovery, transceiver delay compensation
  error.c         collects bus and firmware errors and decides when to report them (100 ms / 3 s)
  led.c           LED patterns
  dfu.c           switching to the ROM bootloader (with a 300 ms delay, re-enabling BOOT0 first)
  utils.c         parsing, DLC ↔ length, bit timing limits
  usb_device.c    USB start-up, interrupts, suspend, common strings (on TinyUSB, see below)
  tusb_config.h   TinyUSB settings
  Candlelight/    gs_usb device class (usb_class.c: descriptors, MS OS descriptors, DFU run-time
                  interface), control requests (control.c), frame encoding and USB buffers (buffer.c),
                  protocol definitions (candlelight_def.h)
  Slcan/          CDC serial device class (usb_class.c), command parser (control.c),
                  text frame encoding (buffer.c)
STM32/            CMSIS and HAL drivers per processor family; Config/ holds linker scripts, start-up
                  code and the HAL configuration
TinyUSB/          the USB device stack (an unmodified TinyUSB release)
Build/            GCC_Rules.mk (shared rules, FIRMWARE_VERSION), Make_<MCU>_<Candle|Slcan>_<Board>
```

The main loop runs about 100 times per millisecond and services one channel per pass: LEDs, USB
buffers (host → CAN and CAN → host), the CAN controller's receive FIFOs and error state, plus a 100 ms
timer for busload and DFU. USB is serviced at the start of every pass (`usb_task()`): the USB interrupt
handles the bulk data endpoints itself (both firmwares) and only records the other events; TinyUSB runs control
requests from there. So the main
loop must never block; a wait has to keep calling `usb_task()` (as the power-on blink does). Received CAN
frames are polled from the controller's FIFOs by the main loop. If USB is suspended (computer asleep), the
loop idles with the LEDs off.

## Adding a board

1. **`Firmware/settings.h`** — add a block `#elif defined(<Board>)` with what differs from the defaults:
   - `ADAPTER_NAME` — shown to the user in the USB product string and the board info (max. 24 characters);
     without it, `TARGET_BOARD` is used.
   - `ADAPTER_MAKER` — the USB manufacturer string; without it, "CANable".
   - `CHANNEL_COUNT`, `CAN_INTERFACES`, `CAN_PINS`, `CAN_PORTS`, `CAN_ALTERNATES` — if CAN is not on the
     default pins.
   - `LED_TX_PINS` / `LED_RX_PINS` (+ ports, on-level) — `-1` if the board has none.
   - `MAX_CAN_BAUDRATE` — the transceiver's limit in Mbit/s.
   - `CAN_TRX_ENABLE_PIN` … — if the transceiver has an enable pin.
   - `ALLOW_DISABLE_BOOT0` — 1 only if the board has the [BOOT0 problem](adapters.md#the-boot0-problem).
2. **`Build/Make_<MCU>_Candle_<Board>`** and **`Build/Make_<MCU>_Slcan_<Board>`** — copy a similar
   pair; set `TARGET_BOARD` (max. 24 characters, no spaces) and `QUARTZ_FREQU` (0 = no quartz).
3. **`Build.cmd`** — add the board to the menu.
4. **CAN Bench** — if `ADAPTER_NAME` and `TARGET_BOARD` differ by more than spaces and case (for example
   "MKS Makerbase V2.5" vs `MakerbaseV25`), add an alias to `fwmatch::board_key` so CAN Bench can match
   the adapter to its firmware file.
5. **Docs** — add the adapter to [Adapters](adapters.md) and the README.

`build_all.sh` and CI pick up the new makefiles automatically.

## Adding a quartz frequency

`QUARTZ_FREQU` in the makefile becomes `HSE_VALUE`. `system_init()` in `system.c` feeds the PLL from the
quartz (or from the 16 MHz internal oscillator when it is 0) and must produce the same system and CAN
clock (160 MHz on STM32G4, 60 MHz CAN on STM32G0) for every input. Implemented: 8, 16 and 25 MHz on
STM32G4, 8 and 16 MHz on STM32G0; for another frequency add its PLL divider and multiplier there (the build
stops with "Quartz frequency not implemented" otherwise).

## Adding a processor

1. Add the family's HAL driver and CMSIS device headers under `STM32/<Family>_HAL_Driver/`, with a
   `Config/` folder: linker script `<MCU>.ld`, start-up file `startup_<MCU>.s`, `system_<family>.c`,
   `<family>_hal_conf.h`.
2. Add the MCU to the switch at the top of `Build/GCC_Rules.mk` (family and `-mcpu`).
3. Add the family's includes in `settings.h`, clock set-up in `system.c`, and the Slcan fixed bitrate
   table for its CAN clock in `Slcan/control.c`.
4. Check the option-byte code (BOOT0) and the flash page size used for user data in `system.c`.

## The USB stack

Both firmwares use [TinyUSB](https://github.com/hathach/tinyusb) (MIT), copied into
[`TinyUSB/`](../TinyUSB/) with one local patch — double-buffered bulk OUT endpoints in the STM32 driver,
needed for full CAN FD throughput (version, contents and patch in its README) — and configured in
`Firmware/tusb_config.h`.
It replaced a stack derived from ST's USB device library, whose license was not open source.

- **Common** (`Firmware/usb_device.c`): enables the USB clock and starts TinyUSB, forwards the USB
  interrupts, tracks suspend (closing the CAN channels, as before), and answers the language,
  manufacturer (`ADAPTER_MAKER`), product and serial number strings.
- **Candlelight** (`Firmware/Candlelight/usb_class.c`): a TinyUSB class driver. It owns the Candlelight
  interfaces (bulk endpoints `0x81`/`0x02`, `0x83`/`0x04`, `0x85`/`0x06`) and the DFU run-time interface.
  TinyUSB passes every vendor request to `tud_vendor_control_xfer_cb()`, which answers the Microsoft OS
  descriptor requests and hands the Candlelight requests to `control.c`; class requests to the DFU
  interface (detach, status) are answered by the driver. `control.c` answers a request with
  `usb_ctl_send()` / `usb_ctl_receive()`, and gets OUT data in `control_setup_OUT_data()`. Finished bulk
  transfers are handled in the USB interrupt (`xfer_isr`): the frames are stored and the next OUT transfer
  is started at once, because its endpoints are double-buffered.
- **Slcan** (`Firmware/Slcan/`): its own CDC ACM class driver (`usb_class.c`) with the same descriptors as before. Packets from the host
  are received into a ring of 64-byte buffers, and the 4 kB transmit buffers are sent directly, both
  in the USB interrupt (`xfer_isr`). TinyUSB's CDC class is not used: it moves one packet per transfer through a
  FIFO and finishes it in the main loop, which made Slcan 15 % slower.

The descriptors are byte-for-byte the same as with the old stack, so existing drivers, Windows driver
bindings (MS OS descriptors) and host software see no difference. Keep it that way: a changed descriptor
makes Windows install drivers again. A good introduction to SETUP requests, endpoints and stalls is the
USB tutorial in [reference/](reference/).

## Versions

- **Firmware version**: `FIRMWARE_VERSION` in `Build/GCC_Rules.mk`, a date in BCD (`0x261201` =
  2026-12-01). It is reported by both firmwares and becomes the release tag (`v26.12.01`). Set it with
  the Release workflow, not by hand.
- **Slcan version**: `SLCAN_VERSION` in `Slcan/control.c`, reported by `V`. Increase it when you add or
  change Slcan commands, and add a line to the table in the [Slcan protocol](slcan-protocol.md#slcan-versions).
- **Candlelight**: features are announced through capability flags; add a flag for anything a host
  needs to detect.

## Continuous integration and releases

[`.github/workflows/build.yml`](../.github/workflows/build.yml) builds every board on each push and pull
request (toolchain packages and compiler output are cached) and keeps the `.dfu` files as a workflow
artifact. Pushes to branches other than `main` also publish their `.dfu` files as a pre-release
`test-<branch>` (replaced on every push) for testing; it is never "latest", so CAN Bench ignores it.
Nothing else is published without the Release workflow.

To release:

1. Write the changes under `## Unreleased` in [CHANGELOG.md](../CHANGELOG.md).
2. GitHub → **Actions → Release → Run workflow**, choose *today*.

[`release.yml`](../.github/workflows/release.yml) runs [`Build/bump_version.py`](../Build/bump_version.py),
which sets `FIRMWARE_VERSION` to today's date and turns *Unreleased* into the new version, commits that
to `main`, and runs the build, which publishes release `vYY.MM.DD` with all `.dfu` files and
`SHA256SUMS.txt`. CAN Bench downloads the files of the latest release, so keep their names.

## Documentation

The documents in `docs/` are hand-written. When you change a command, request, structure or behaviour,
update the matching reference ([Slcan](slcan-protocol.md), [Candlelight](candlelight-protocol.md)) and
[Features](features.md) in the same change.
