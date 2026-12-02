# TinyUSB

The USB device stack of both firmwares: [TinyUSB](https://github.com/hathach/tinyusb) by Ha Thach and
contributors, MIT License ([LICENSE](LICENSE)).

This folder is an **unmodified copy** of the parts the firmware uses — the device stack, the CDC class
(Slcan) and the STM32 "fsdev" USB driver (STM32G0 / STM32G4) — from release **0.21.0**
(commit `dae3f9a366bfcddbf9dcf1b48d7500286a849539`). Don't edit it: configure it in
`Firmware/tusb_config.h`, and update it by copying the same files from a newer release.

| Path | Contents |
|---|---|
| `src/tusb.*`, `src/tusb_option.h`, `src/common/` | core, FIFO, types |
| `src/device/` | device stack (enumeration, control transfers, class driver interface) |
| `src/class/cdc/` | CDC ACM class (Slcan's virtual COM port) |
| `src/osal/osal.h`, `osal_none.h` | no operating system |
| `src/portable/st/stm32_fsdev/` | driver for the STM32 USB full-speed device peripheral |

Candlelight uses its own class driver (`Firmware/Candlelight/usb_class.c`) on top of the device stack.
