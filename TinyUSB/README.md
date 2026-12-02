# TinyUSB

The USB device stack of both firmwares: [TinyUSB](https://github.com/hathach/tinyusb) by Ha Thach and
contributors, MIT License ([LICENSE](LICENSE)).

This folder is a copy of the parts the firmware uses — the device stack, the CDC definitions (`cdc.h`, used by Slcan's own driver) and the
STM32 "fsdev" USB driver (STM32G0 / STM32G4) — from release **0.21.0**
(commit `dae3f9a366bfcddbf9dcf1b48d7500286a849539`), with **one local patch** (below). Configure it in
`Firmware/tusb_config.h`. To update, copy the same files from a newer release and apply the patch again
(or drop it if TinyUSB gained the feature).

## Local patch: double-buffered bulk OUT endpoints

`src/portable/st/stm32_fsdev/dcd_stm32_fsdev.c`, every change marked `local patch`:

- New option `CFG_TUD_FSDEV_DOUBLE_BUFFERED_BULK_OUT` (bitmask of OUT endpoint numbers, default 0 = upstream
  behaviour). Those bulk OUT endpoints get both PMA buffers and are handled like ST's HAL does
  (`HAL_PCD_EP_DB_Receive`): data is in buffer 0 when DTOG_RX is set; afterwards SW_BUF is toggled when it
  equals DTOG_RX. Candlelight sets it for its OUT endpoints 2, 4, 6.
- On OUT completion the transfer's length is reset only for endpoint 0, and before the completion is
  reported, so a class may start its next transfer from `xfer_isr` (it must, for double-buffered
  endpoints: the next packet may already be waiting).
- The buffer sizes of a double-buffered endpoint are written once, when it is opened. Upstream rewrites the
  receive size for every transfer; with two buffers the next packet may already be in one of them, and that
  write clears its received byte count (seen as corrupted CAN frames).

`src/portable/st/stm32_fsdev/fsdev_stm32.h`: with the option set, the STM32G4's high-priority USB interrupt
is not enabled. Double-buffered bulk transfers raise it in addition to the low-priority one, so every OUT packet
interrupted twice (33400 instead of 22600 interrupts/s at full CAN FD load). ST's firmware enables only the latter.

Why: a single-buffered bulk OUT endpoint NAKs the second packet of a transfer until the first has been
copied, and hosts retry it noticeably later. Measured on a WeAct Studio v2 (STM32G431) with
`canable-hwtest`: CAN FD frames (72 bytes = 2 packets) reached only ~5200 frames/s against ~6800 with ST's
double-buffered stack, while the firmware itself was idle. Worth offering upstream.

| Path | Contents |
|---|---|
| `src/tusb.*`, `src/tusb_option.h`, `src/common/` | core, FIFO, types |
| `src/device/` | device stack (enumeration, control transfers, class driver interface) |
| `src/class/cdc/` | CDC ACM class (only `cdc.h` is used) |
| `src/osal/osal.h`, `osal_none.h` | no operating system |
| `src/portable/st/stm32_fsdev/` | driver for the STM32 USB full-speed device peripheral |

Candlelight uses its own class driver (`Firmware/Candlelight/usb_class.c`) on top of the device stack.
