# CANable 2.5 firmware (CAN Bench fork)

Fork of ElmüSoft's CANable 2.5 firmware (github.com/Elmue/CANable-2.5-firmware-Slcan-and-Candlelight):
two firmwares from one code base, **Slcan** (USB CDC serial, ASCII protocol) and **Candlelight**
(gs_usb + ElmüSoft extensions, CAN FD), for STM32G431 / G473 / G0B1 boards. This fork is the
firmware [CAN Bench](https://github.com/clawntl/can-bench) downloads and flashes. The host side of the
protocol is the Rust crate `canable25` in `Rust/`, which CAN Bench uses: change the firmware and the
crate together in one change here, then update CAN Bench to it.

**Licenses** ([LICENSES.md](LICENSES.md)): everything is AGPL-3.0-or-later. Keep the original MIT / BSD
copyright notices in file headers, `LICENSE-MIT` and `Samples/*/Source/License.txt`; `TinyUSB/` stays
MIT, `STM32/` Apache/BSD. Never add code under a non-open license (the old ST USB stack was removed for that).
New files: `SPDX-License-Identifier: AGPL-3.0-or-later`.

## Build

Host crate: `cd Rust && cargo test` (Linux needs `libudev-dev pkg-config`). CI tests it on Linux,
Windows and macOS, and a release waits for it.

Linux (what CI runs): `./Build/build_all.sh [OUT_DIR]` — compiles every `Build/Make_*` with
`arm-none-eabi-gcc` (packages `gcc-arm-none-eabi libnewlib-arm-none-eabi make python3`, optional
`ccache`) and writes one `.dfu` per firmware/board to `Release/`, named
`"<Candlelight|Slcan>2.5 - <Board> - <MCU>.dfu"`. Build one target:
`make -s -f Build/Make_G431_Candle_Jhoinrch` (output in `Build/STM32*/`, git-ignored).
Windows: `Build.cmd` (MinGW + STM32 Cube CLT), as upstream.

There are no unit tests; a change is checked by building **all** targets without new warnings
and, for behaviour, on real hardware (`canable-hwtest`, see `docs/firmware-development.md#testing`;
compare speeds only between builds of the same compiler). Say so when a change could not be tried on an adapter.

## Layout

- `Firmware/` common code (CAN, USB core, DFU, LEDs, errors); `Firmware/Candlelight/` and
  `Firmware/Slcan/` the two protocols (selected by `-DCandlelight` / `-DSlcan`).
- `Firmware/settings.h`: per-board settings (pins, LEDs, channel count, max baudrate,
  BOOT0) selected by the board define from the makefile.
- `Build/GCC_Rules.mk`: shared rules and **`FIRMWARE_VERSION`** (BCD date `0xYYMMDD`, reported by
  the firmware); `Build/Make_<MCU>_<Candle|Slcan>_<Board>`: one per target.
- `Build/bin2dfu.py` (.bin → DfuSe .dfu: target "Internal Flash", 0x08000000, 0483:DF11),
  `Build/build_all.sh`, `Build/bump_version.py`.
- `STM32/`: CMSIS and HAL drivers, upstream copies — don't edit.
- `Rust/`: crate `canable25`, the host side (CAN Bench uses it as a git dependency): `candle.rs`
  (gs_usb + extended protocol), `slcan.rs`, `dfu.rs` + `dfufile.rs` (DfuSe flashing), `boards.rs`
  (per-board capabilities, mirrors `settings.h`), `fwmatch.rs` (release file ↔ adapter, board name
  aliases, serial-number key), `can.rs`, `timing.rs`. Unit tests list every board: update them with
  `settings.h`.
- USB: `TinyUSB/` is a TinyUSB release with one local patch (double-buffered bulk OUT in the fsdev driver, no HP interrupt,
  see `TinyUSB/README.md`); don't edit it otherwise (settings in `Firmware/tusb_config.h`).
  `Firmware/usb_device.c` starts it and serves the common strings; `Firmware/Candlelight/usb_class.c`
  is a TinyUSB class driver (gs_usb + DFU run-time interfaces, MS OS descriptors), Slcan has its own
  CDC class driver (`Slcan/usb_class.c`). Bulk transfers are handled in the USB interrupt, other USB events in
  the main loop (`usb_task()`): never block the main loop (waits must call `usb_task()`).
  The CAN FIFOs hold 3 elements and only the main loop empties them: keep per-frame code cheap.
  The descriptors must stay byte-for-byte compatible: hosts and Windows driver bindings depend on them.
- `Samples/C++`, `Samples/C#`, `Samples/Python`: upstream's Candlelight demo applications
  (upstream calls them `SampleApplication C++` etc.).
- `docs/`: our own documentation, written for this fork (getting started, adapters, CAN bus guide,
  features, Slcan and Candlelight protocol references, troubleshooting, firmware development).
  Protocol facts in it were checked against the source: when you change a command, request,
  structure or behaviour, update the matching reference and `features.md` in the same change.
  `docs/images/adapters/` has adapter photos and schematics, `docs/reference/` third-party datasheets.
- Releases (built by CI) replace upstream's `Binary Files/` folder, which this fork removed.

## New board

Add `Build/Make_<MCU>_Candle_<Board>` and `..._Slcan_<Board>` (copy a similar one; `TARGET_BOARD`
≤ 24 characters, `QUARTZ_FREQU`), add its block in `Firmware/settings.h`, and add it to the menu in
`Build.cmd`. `build_all.sh` and CI pick up new makefiles automatically.

## Releases

Never edit `FIRMWARE_VERSION` or tag by hand for a release. Add changes under `## Unreleased`
in `CHANGELOG.md`, then Actions → **Release** → Run workflow (*today* sets `FIRMWARE_VERSION` to
today's date → tag `vYY.MM.DD`). `.github/workflows/build.yml` builds on every push and only
publishes when called by the Release workflow for a version that has no tag yet. Pushes to other branches than
`main` publish a pre-release `test-<branch>` (never "latest") that `canable-hwtest` tests. CAN Bench reads
the `.dfu` assets of the latest release, so keep the file names.

## Conventions

- Files keep their own encoding and line endings (`.gitattributes` is `* -text`): most C files
  are CRLF, some are Latin-1 (`GCC_Rules.mk`, `settings.h` — "ElmüSoft"). Don't re-encode or
  convert whole files; edit in place.
- Follow the existing C style: 4-space indents, aligned declarations, `// ---` section comments,
  upstream naming (`GLB_` globals, `SET_` settings).
- Prefer keeping changes small and close to upstream so upstream fixes can still be merged.
  Upstream paths differ (see Layout): when merging upstream, map `Documentation/` →
  `docs/reference/` and `SampleApplication X` → `Samples/X`; upstream's manual is not kept here.
  Identifiers are renamed (`ELM_` → `EXT_`, `…Elmue` → `…Ext`); the USB manufacturer string is
  `ADAPTER_MAKER`.
- Commit messages: a short imperative summary line, then a body explaining what and why.
