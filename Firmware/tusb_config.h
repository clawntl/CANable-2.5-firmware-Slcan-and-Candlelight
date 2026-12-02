// SPDX-License-Identifier: AGPL-3.0-or-later
// TinyUSB configuration for both firmwares (see TinyUSB/src/tusb_option.h for all options).

#pragma once

// ---- Processor (MCU_SERIE comes from the makefile: -DSTM32G4xx or -DSTM32G0xx)
#if defined(STM32G4xx)
    #define CFG_TUSB_MCU            OPT_MCU_STM32G4
#elif defined(STM32G0xx)
    #define CFG_TUSB_MCU            OPT_MCU_STM32G0
#else
    #error "Processor family not supported by tusb_config.h"
#endif

#define CFG_TUSB_OS                 OPT_OS_NONE
#define CFG_TUSB_DEBUG              0

// ---- Device stack on the only USB port, full speed (12 Mbit/s)
#define CFG_TUSB_RHPORT0_MODE       (OPT_MODE_DEVICE | OPT_MODE_FULL_SPEED)
#define CFG_TUD_ENABLED             1
#define CFG_TUD_ENDPOINT0_SIZE      64

// The control transfer buffer: one packet. Larger control transfers (flash data, Microsoft OS
// descriptors) are sent and received in packets of this size from/to the caller's buffer.
#define CFG_TUD_ENDPOINT0_BUFSIZE   64

#define CFG_TUSB_MEM_SECTION
#define CFG_TUSB_MEM_ALIGN          __attribute__ ((aligned(4)))

// ---- Classes
// Candlelight uses its own class driver (Firmware/Candlelight/usb_class.c) and receives all vendor
// requests in tud_vendor_control_xfer_cb(). Slcan uses TinyUSB's CDC class (virtual COM port).
// Local patch in TinyUSB's fsdev driver: double-buffered bulk OUT endpoints (bit n = OUT endpoint n).
// Candlelight's OUT endpoints 0x02, 0x04, 0x06: the next packet of a CAN FD frame (72 bytes = 2 packets)
// is accepted while the previous one is copied, as with ST's USB stack.
#if defined(Candlelight)
    #define CFG_TUD_FSDEV_DOUBLE_BUFFERED_BULK_OUT  ((1u << 2) | (1u << 4) | (1u << 6))
#endif

#if defined(Slcan)
    #define CFG_TUD_CDC             1
    #define CFG_TUD_CDC_EP_BUFSIZE  64
    #define CFG_TUD_CDC_RX_BUFSIZE  1024  // commands from the host
    // One receive transfer spans up to 512 bytes (8 packets): the driver re-arms the endpoint for the
    // next packet in the interrupt, and the data is readable from the FIFO packet by packet. With one
    // packet per transfer the endpoint stays closed (NAK) until the main loop re-arms it, which held
    // the host back to one packet per main loop pass.
    #define CFG_TUD_CDC_RX_EPSIZE   512
    #define CFG_TUD_CDC_TX_BUFSIZE  1024  // fed from the firmware's own 4 kB transmit buffers
#else
    #define CFG_TUD_CDC             0
#endif

#define CFG_TUD_MSC                 0
#define CFG_TUD_HID                 0
#define CFG_TUD_MIDI                0
#define CFG_TUD_VENDOR              0
