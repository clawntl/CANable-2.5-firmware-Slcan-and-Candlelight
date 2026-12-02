#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Sets the firmware version: python3 Build/bump_version.py today|none|--print

FIRMWARE_VERSION in Build/GCC_Rules.mk is a date in BCD: 0x261119 = 2026-11-19, released as
tag v26.11.19. "today" sets it to today's date and turns "## Unreleased" in CHANGELOG.md into
"## vYY.MM.DD (date)"; "none" only does the latter; "--print" prints the current version.
Used by the Release workflow; works the same locally."""

import datetime
import pathlib
import re
import sys

root = pathlib.Path(__file__).resolve().parent.parent
mode = (sys.argv[1] if len(sys.argv) > 1 else "today").split()[0]

rules = root / "Build" / "GCC_Rules.mk"
text = rules.read_text(encoding="latin-1")
old = re.search(r"^(FIRMWARE_VERSION\s*=\s*0x)([0-9]{6})", text, re.M)
if not old:
    sys.exit("FIRMWARE_VERSION not found in Build/GCC_Rules.mk")


def dotted(raw: str) -> str:
    return f"{raw[0:2]}.{raw[2:4]}.{raw[4:6]}"


if mode == "--print":
    print(dotted(old.group(2)))
    sys.exit()

today = datetime.date.today()
if mode == "today":
    new = today.strftime("%y%m%d")
elif mode == "none":
    new = old.group(2)
else:
    sys.exit(f"unknown mode {mode!r}: use today or none")
rules.write_text(text[: old.start(2)] + new + text[old.end(2):], encoding="latin-1")

log = root / "CHANGELOG.md"
v = dotted(new)
if log.exists():
    t = log.read_text()
    if f"## v{v} " not in t and f"## v{v}\n" not in t:
        t = t.replace("## Unreleased", f"## Unreleased\n\n## v{v} ({today.isoformat()})", 1)
    log.write_text(t)

print(f"firmware version {dotted(old.group(2))} -> {v}")
