# Changelog

Changes in this fork (the firmware CAN Bench uses). Write them under **Unreleased** as you make
them. Releasing (Actions → Release → Run workflow) sets `FIRMWARE_VERSION` to today's date and
turns that heading into the new version; the section becomes the release notes on GitHub.

## Unreleased

## v26.12.12 (2026-12-12)

- **Python sample**: works with newer firmware. It stopped with "Update MIN_FIRMWARE in the code to the
  latest firmware version!" on any firmware newer than the version it was written for (v26.11.19), so
  every release broke it. `MIN_FIRMWARE` is now the oldest firmware it supports.

- **Crate `canable25`**: Slcan writes may take up to 1 s instead of 5 ms. A short delay of the computer
  could break them on Windows ("The semaphore timeout period has expired").

## v26.12.02 (2026-12-02)

- **Rust crate `canable25`** in `Rust/`: the host side of the protocol (Candlelight, Slcan, DFU
  flashing, board capabilities, matching release files to adapters), moved here from CAN Bench so
  the firmware and the code that talks to it change together. Tested by CI on Linux, Windows and
  macOS; a release waits for it.

- **New USB stack: TinyUSB.** Both firmwares now use [TinyUSB](https://github.com/hathach/tinyusb)
  (MIT) instead of code derived from ST's USB library, whose license was not open source. Hosts see the
  same device: the descriptors, endpoints, requests and Windows driver installation are unchanged. The
  data endpoints are handled in the USB interrupt, as before; control requests are now handled in the main loop.
  Slcan and Candlelight each have their own class driver; a local TinyUSB patch adds double-buffered bulk OUT
  endpoints. Speed on STM32G4 is the same within 1 %; on STM32G0B1 Candlelight no longer stalls, but classic
  throughput is 5.8 % lower ([measurements](docs/firmware-development.md#testing)).
- **Fewer lost frames with short frames at high bus load**: each pass of the main loop now empties the
  CAN FIFOs (3 elements each) instead of taking one packet and one Tx event, and Slcan builds its Tx
  echo without `sprintf()`. Before, Slcan lost frames (and could report "Tx Timeout") with short 29-bit
  frames at 1 Mbit/s. On STM32G0 Slcan also runs only one command per pass: no frames lost, but about
  19 % less classic throughput than without that limit.
- **License: AGPL-3.0-or-later for everything, the firmware included.** With the ST USB code gone, the
  extra permission for it (`LICENSE-ST-EXCEPTION`) is no longer needed. The original MIT and BSD
  notices are kept.

- **USB manufacturer string** is now the adapter's maker ("WeAct Studio", "MKS Makerbase",
  "Jhoinrch", "DSD TECH", "BIGTREETECH", "Oleksii", "Openlight Labs"; "CANable" for Multiboard
  builds, which run on adapters from several makers). New `ADAPTER_MAKER` in `Firmware/settings.h`.
- Code names of the extended protocol are neutral now: `ELM_…` → `EXT_…`, `…Elmue` → `…Ext`
  (e.g. `kTxFrameExt`, `EXT_DevFlagProtocolExt`), in the firmware and the C++, C# and Python
  samples. The values sent over USB are unchanged, so existing host software keeps working.

- **New documentation** in [docs/](docs/), written for this repository and organised by task:
  getting started, adapters, CAN bus guide, features, Slcan and Candlelight protocol references
  (checked against the source), troubleshooting and firmware development. It replaces the original
  HTML manual.
- Repository tidied up: `docs/` (documentation, adapter photos, reference datasheets), `Samples/` (demo
  applications), a `LICENSE` file. The prebuilt `Binary Files/` folder is gone: download the
  `.dfu` files from the releases.
- Python demo: `run.sh` works again (its `cd` line was broken).

## v26.12.01 (2026-12-01)

## v26.11.19 (2026-12-01)

- First release of this fork: ElmüSoft's firmware 26.11.19, built on Linux by GitHub Actions
  (`Build/build_all.sh`) for every board, as `.dfu` files.
