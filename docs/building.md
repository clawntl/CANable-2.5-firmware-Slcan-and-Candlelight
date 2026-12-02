# Building and releasing

How this fork is built and published. For the firmware's internals and for compiling on Windows,
see the [Firmware Developer Manual](firmware-development.md).

## Building on Linux

Install the toolchain (Debian / Ubuntu shown; on Arch: `arm-none-eabi-gcc arm-none-eabi-newlib`):

```sh
sudo apt install gcc-arm-none-eabi libnewlib-arm-none-eabi make python3 ccache
```

Build every firmware for every board:

```sh
./Build/build_all.sh            # .dfu files in Release/
./Build/build_all.sh out        # ... or in out/
```

The script runs every `Build/Make_*` makefile, then wraps each `.bin` into a DfuSe `.dfu` file with
[`Build/bin2dfu.py`](../Build/bin2dfu.py), named like `Candlelight2.5 - Jhoinrch - STM32G431.dfu`.
With `ccache` installed, a full rebuild takes a few seconds.

Build a single target:

```sh
make -s -f Build/Make_G431_Candle_Jhoinrch    # output in Build/STM32G431_Candlelight_Jhoinrch/
```

Flash a `.bin` with `dfu-util` (adapter in DFU mode):

```sh
sudo dfu-util -w -d 0483:df11 -c 1 -i 0 -a 0 -s 0x08000000:leave -D firmware.bin
```

or flash the `.dfu` files with [CAN Bench](https://github.com/clawntl/can-bench) (*Firmware Update* page).

## On Windows

Run `Build.cmd` (needs MinGW and the STM32 Cube CLT), as described in the
[Firmware Developer Manual](firmware-development.md#compiling-firmware-on-windows).

## Continuous integration

[`.github/workflows/build.yml`](../.github/workflows/build.yml) builds every board on each push and
pull request and keeps the `.dfu` files as a workflow artifact. It never publishes by itself.

## Releasing

1. Write what changed under `## Unreleased` in [CHANGELOG.md](../CHANGELOG.md).
2. On GitHub: **Actions → Release → Run workflow**, choose *today*.

The [Release workflow](../.github/workflows/release.yml) runs
[`Build/bump_version.py`](../Build/bump_version.py), which sets `FIRMWARE_VERSION` in
`Build/GCC_Rules.mk` to today's date (BCD `0xYYMMDD`, e.g. `0x261201`, shown by the firmware as
26.12.01) and turns *Unreleased* into the new version; commits that to `main`; and runs the build,
which publishes release `vYY.MM.DD` with all `.dfu` files and `SHA256SUMS.txt`. CAN Bench downloads
the files of the latest release, so keep their names.

## Adding a board

Copy a similar pair of `Build/Make_<MCU>_Candle_<Board>` / `Build/Make_<MCU>_Slcan_<Board>` files,
set `TARGET_BOARD` (at most 24 characters) and `QUARTZ_FREQU`, add the board's block to
`Firmware/settings.h` and its entry to the menu in `Build.cmd`. `build_all.sh` and CI pick up new
makefiles automatically. Details: [Adding new boards](firmware-development.md#adding-new-boards).

## Updating the documentation from upstream

Take the new `User & Developer Manual.htm` from upstream into `docs/` (and new images into
`docs/images/`), change `Images/` to `images/` in it, then run `python3 docs/convert_manual.py`
(needs `pandoc`) to regenerate the Markdown files.
