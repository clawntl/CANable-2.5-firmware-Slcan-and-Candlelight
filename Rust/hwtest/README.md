# canable-hwtest — automated hardware tests

Tests a CANable 2.5 adapter and firmware builds with **one adapter and no CAN bus**: the tests use the
adapter's internal loopback, so every frame is sent and received by the adapter itself. It uses the same
protocol code as CAN Bench (the `canable25` crate), and writes a report you can read or send on.

## Test everything with one line

Connect **one** adapter (no CAN bus needed) and close CAN Bench. Then:

**Linux (CachyOS)** — in a terminal:

```sh
curl -fsSLo canable-hwtest https://github.com/clawntl/CANable-2.5-firmware-Slcan-and-Candlelight/releases/download/test-claude-hwtest/canable-hwtest-linux && chmod +x canable-hwtest && ./canable-hwtest all
```

**Windows** — in PowerShell:

```powershell
irm https://github.com/clawntl/CANable-2.5-firmware-Slcan-and-Candlelight/releases/download/test-claude-hwtest/canable-hwtest-windows.exe -OutFile canable-hwtest.exe; .\canable-hwtest.exe all
```

`all` downloads by itself: the latest firmware release, the firmware of every branch build (CI publishes
each branch as a pre-release `test-<branch>`; identical builds are tested once) and every CAN Bench branch
build. It flashes and tests the release and each branch, for Candlelight and Slcan, and finally lets each
CAN Bench build take screenshots with the adapter. It ends with the release firmware on the adapter.
At the start it asks two questions: whether to test unplugging/replugging the adapter, and whether to
test sleep (both on the branch that changes USB, `claude/tinyusb`). Everything else then runs on its own;
those hands-on tests come last, and the tool beeps when it needs you. (`--replug`, `--no-replug`,
`--sleep`, `--no-sleep` or `--interactive` answer the questions in advance.) On Linux it also tests SocketCAN when `can-utils` is installed
(Arch / CachyOS: `paru -S can-utils` from the AUR; Debian / Ubuntu: `sudo apt install can-utils`; it asks for your sudo password for `ip link`).

Result: `hwtest-<number>/report.md` — comparison tables first, ⚠ marks anything that changed or got
slower, screenshots next to it.

**Once per computer:**
- Linux: the adapter, its serial port and the bootloader need CAN Bench's udev rule
  (`/etc/udev/rules.d/60-can-bench.rules`). If it is missing, the tool offers to install it (one sudo
  password) and may ask you to replug the adapter once. If the Slcan tests say the port is busy:
  `sudo systemctl stop ModemManager`.
- Windows: the STM32 bootloader needs the WinUSB driver (if CAN Bench has flashed this adapter, it has
  it). Otherwise the tool stops at "did not appear in DFU mode": Zadig → Options → List All Devices →
  "STM32 BOOTLOADER" → WinUSB → Install, then run the line again.

`canable-hwtest builds` lists the branch builds `all` will use.

## One firmware build against the release

```sh
canable-hwtest compare --candidate firmware-26.12.01.zip
```

This takes about 15 minutes (3 runs) and needs nothing from you; `--repeat 1` does a single run. Each run does this: for **Candlelight and Slcan**, first with the
current release from GitHub (baseline), then with the candidate:

1. switch the adapter to DFU mode, flash the file (erase, write, verify), start it — timing each step;
2. run the test suite (below);
3. write `hwtest-<number>/run1/report.md` (comparison table first) and `results.json`.

Every second run tests the candidate first. If the adapter hangs, the tool beeps and asks you to unplug it
and plug it in again, then goes on.

After the last run it writes `hwtest-<number>/summary.md` (speeds of all runs with their average (failed tests are not counted), and every
failed check) and packs everything into **`hwtest-<number>.zip`**. `--report NAME` sets the name; an
existing folder is never overwritten (`NAME-2` is used).

The adapter ends up with the candidate's Candlelight firmware (`--finish baseline` to go back to the
release). The exit code is 0 when everything passed.

Add **`--interactive`** to also test what needs your hands (for the candidate firmware): unplug and
replug three times, and sleep and wake the computer; the tool tells you when.

On Linux add **`--socketcan`** to also test through the kernel driver (`can0`): needs `can-utils`
(Arch / CachyOS: `paru -S can-utils` from the AUR) and asks for your sudo password for `ip link`.

Add **`--can-bench /path/to/can-bench`** to get screenshots of CAN Bench with your adapter at the end
(firmware page with the auto-selected file and photo, terminal opened, updates window) — look at them.

### What the suite checks

| Candlelight | Slcan |
|---|---|
| USB descriptors, strings, interfaces (compared old ↔ new byte for byte) | USB descriptors, serial port, serial number |
| USB manufacturer is the adapter's maker | Version (`V`), feedback mode |
| Windows driver installation: MS OS string, WinUSB compatible ID for every interface, interface GUIDs | Identify (`MI`), invalid command refused, `*Boot0:?` |
| Board info, firmware version, board table matches | |
| Identify (LEDs blink for 2 s — have a look), invalid requests refused | |
| Loopback: classic 11-bit and 29-bit frames 0–8 bytes, CAN FD 64 bytes with BRS — every frame and echo checked | same |
| Host filter (only the matching ID arrives) | |
| Throughput for 5 s: classic 1 Mbit/s and CAN FD 64 bytes at the board's top data rate — frames/s, USB KB/s, busload report, lost frames | same (CAN FD at 2 Mbit/s) |
| Enter DFU mode time, start-up time until the computer sees the adapter | same |

The comparison table marks every check whose result differs and every measurement that got more
than 10 % worse with ⚠.

## Other commands

```sh
canable-hwtest list                          # connected adapters (any mode) and their USB details
canable-hwtest test                          # test the firmware on the adapter now
canable-hwtest test --interactive --socketcan
canable-hwtest flash release                 # put the latest release back (Candlelight)
canable-hwtest flash release --kind slcan
canable-hwtest flash firmware-26.12.01.zip   # a build from a branch
canable-hwtest compare --baseline old-folder --candidate new.zip --kinds candlelight --seconds 10
```

`canable-hwtest help` lists all options. Several adapters connected: choose one with `--serial`
(`list` shows the 12-digit keys). An adapter that is in DFU mode or has a legacy firmware cannot tell its
board: add `--board "WeAct Studio v2" --mcu STM32G431`.

**Recovery:** if a firmware does not start, hold the BOOT button while plugging the adapter in (it
starts in DFU mode) and run `canable-hwtest flash release`.

## Testing the open branches

`all` covers every open branch. Run it on one STM32G4 board (e.g. WeAct v2) and, if you have one, an
STM32G0 board (WeAct v1, U2C); on Windows at least once (automatic driver installation). For a single
build use `compare --candidate <files>` (a folder, `.zip` or `.dfu`, or `tag:test-<branch>`).

### Still by hand (CAN Bench)

These are about CAN Bench's window and installers, which a script cannot judge:

- Linux (CachyOS): install the Arch package, replug, open the adapter as your normal user — no
  "permission denied".
- Windows: flash a file from CAN Bench's Firmware page — no "Bootloader error".
- Firmware page: the matching file is pre-selected with its photo, also after *Enter DFU mode*.
- Stale firmware: change the first line of `release.txt` in the firmware folder (📂) to `v26.11.01`,
  select a file, *Flash firmware* → it offers to download the new release.
- Header logo, *ⓘ v… · Updates* window, equal-height boxes on the terminal page, empty bars at 0 %.

## Reading the results

- **FAIL** — something is wrong; the detail says what (for example "sent 500, echoes 500, received 498").
- **WARN** — worth a look, e.g. loopback delivered echoes but no frames (then old and new should agree).
- **INFO** — facts recorded for the comparison (USB strings, versions, descriptor bytes).

Send the zip file (`compare`) or `report.md` and `results.json` along with the board, the firmware type and your operating system
when something fails.
