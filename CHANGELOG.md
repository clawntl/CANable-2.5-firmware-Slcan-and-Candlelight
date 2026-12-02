# Changelog

Changes in this fork (the firmware CAN Bench uses). Write them under **Unreleased** as you make
them. Releasing (Actions → Release → Run workflow) sets `FIRMWARE_VERSION` to today's date and
turns that heading into the new version; the section becomes the release notes on GitHub.

## Unreleased

- **Hardware test tool `canable-hwtest`** (`Rust/hwtest`, built by CI for Windows, Linux and macOS):
  flashes the current release and a firmware build in turn, tests both Candlelight and Slcan on one
  adapter in loopback (USB and Windows driver descriptors, board info, frames, CAN FD, host filter,
  throughput, DFU and start-up times; optionally replug, sleep and SocketCAN), and writes a side-by-side
  report.

- **Rust crate `canable25`** in `Rust/`: the host side of the protocol (Candlelight, Slcan, DFU
  flashing, board capabilities, matching release files to adapters), moved here from CAN Bench so
  the firmware and the code that talks to it change together. Tested by CI on Linux, Windows and
  macOS; a release waits for it.

- **License: AGPL-3.0-or-later for everything, the firmware included**, with an additional
  permission that allows combining the firmware with ST's USB library (`LICENSE-ST-EXCEPTION`). The
  original MIT and BSD notices are kept.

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
