#!/usr/bin/env bash
# Linux / CI build: compiles every Build/Make_* file and writes one .dfu per board to OUT_DIR
# (default: Release), named like the files in "Binary Files":
#   "Candlelight2.5 - Jhoinrch - STM32G431.dfu"
# Needs arm-none-eabi-gcc, newlib, make and python3. Run from the repository root.
set -euo pipefail
OUT_DIR="${1:-Release}"
JOBS="$(nproc 2>/dev/null || echo 4)"

rm -rf Build/STM32*
mkdir -p "$OUT_DIR"
for mk in Build/Make_*; do
    echo "== $mk"
    make -s -j"$JOBS" -f "$mk"
done

for bin in Build/STM32*/*.bin; do
    # Candlelight2.5_Jhoinrch_STM32G431_0x261119.bin
    IFS=_ read -r fw board mcu _ <<< "$(basename "$bin" .bin)"
    python3 Build/bin2dfu.py "$bin" "$OUT_DIR/$fw - $board - $mcu.dfu"
done
ls -l "$OUT_DIR"
