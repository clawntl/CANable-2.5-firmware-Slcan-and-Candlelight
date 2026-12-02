# Documentation

Start with the document for what you want to do:

| I want to… | Read |
|---|---|
| Put this firmware on my adapter and use it | [Getting started](getting-started.md) |
| Find out which firmware file fits my adapter, or which adapter to buy | [Adapters](adapters.md) |
| Understand bit timing, sample points, termination and bus errors | [CAN bus guide](can-bus-guide.md) |
| See what the firmware can do beyond plain Slcan / Candlelight | [Features](features.md) |
| Write software that talks to the **Slcan** firmware (serial port) | [Slcan protocol](slcan-protocol.md) |
| Write software that talks to the **Candlelight** firmware (USB) | [Candlelight protocol](candlelight-protocol.md) |
| Fix "adapter not found", driver problems, DFU problems, bus errors | [Troubleshooting](troubleshooting.md) |
| Build the firmware, add a board, make a release | [Firmware development](firmware-development.md) |

Two words used throughout:

- **Legacy mode** — how the firmware behaves when it is first plugged in: exactly like the classic
  Slcan / Candlelight firmwares, so existing software (SocketCAN, python-can, SavvyCAN, slcand, …)
  works unchanged.
- **Extended mode** — switched on by the host software. It adds error reports, command feedback,
  transmit confirmations, filters, busload, faster USB transfer and more (see [Features](features.md)).
  [CAN Bench](https://github.com/clawntl/can-bench) and the [sample applications](../Samples/) use it.

[images/adapters/](images/adapters/) has photos and schematics of the supported adapters;
[reference/](reference/) has the datasheets and specifications the firmware is built on (ST's FDCAN
and USB chapters, the DFU bootloader and DfuSe file format, Bosch and CiA bit timing papers).
