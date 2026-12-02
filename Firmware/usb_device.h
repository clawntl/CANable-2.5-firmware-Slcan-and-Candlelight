// SPDX-License-Identifier: AGPL-3.0-or-later
// USB device layer shared by Slcan and Candlelight, on top of TinyUSB.
// The firmware-specific part (descriptors, class handling) is in <Firmware>/usb_class.c.

#pragma once

#include "settings.h"

// ---- Helpers used by the descriptors and elsewhere in the firmware
#ifndef MIN
    #define MIN(a, b)  (((a) < (b)) ? (a) : (b))
#endif
#ifndef MAX
    #define MAX(a, b)  (((a) > (b)) ? (a) : (b))
#endif
#define LOBYTE(x)      ((uint8_t)((x) & 0xFF))
#define HIBYTE(x)      ((uint8_t)(((x) >> 8) & 0xFF))

#define USB_MAX_EP0_SIZE              64

// Descriptor lengths and types (USB 2.0 chapter 9)
#define USB_LEN_DEV_DESC              18
#define USB_LEN_CFG_DESC               9
#define USB_LEN_IF_DESC                9
#define USB_LEN_EP_DESC                7
#define USB_LEN_DFU_DESC               9
#define USB_DESC_TYPE_DEVICE           1
#define USB_DESC_TYPE_CONFIGURATION    2
#define USB_DESC_TYPE_STRING           3
#define USB_DESC_TYPE_INTERFACE        4
#define USB_DESC_TYPE_ENDPOINT         5

// bmRequestType fields
#define USB_REQ_DIRECTION_MASK         0x80
#define USB_REQ_DIRECTION_OUT          0x00
#define USB_REQ_DIRECTION_IN           0x80
#define USB_REQ_TYPE_MASK              0x60
#define USB_REQ_TYPE_STANDARD          0x00
#define USB_REQ_TYPE_CLASS             0x20
#define USB_REQ_TYPE_VENDOR            0x40
#define USB_REQ_RECIPIENT_MASK         0x1F
#define USB_REQ_RECIPIENT_DEVICE       0x00
#define USB_REQ_RECIPIENT_INTERFACE    0x01

// String descriptor indexes used in the device descriptor; the classes number their own strings
// from USBD_IDX_NEXT_STR.
#define USBD_IDX_LANGID_STR            0
#define USBD_IDX_MFC_STR               1
#define USBD_IDX_PRODUCT_STR           2
#define USBD_IDX_SERIAL_STR            3
#define USBD_IDX_NEXT_STR              4

#if defined(Candlelight)
    #define USBD_PRODUCT_STRING  "Candlelight 2.5 - " ADAPTER_NAME
#else
    #define USBD_PRODUCT_STRING  "Slcan 2.5 - " ADAPTER_NAME
#endif

// ---- Called from the main loop
bool usb_init();          // false if the USB peripheral could not be started
void usb_task();          // handles all USB events; call it in every pass of the main loop
bool usb_is_suspended();  // the host has suspended the bus (computer asleep or cable unplugged)
void usb_get_serial_number(char serial_no[20]);

// ---- Implemented by each firmware in its usb_class.c
// A class-specific string descriptor (index >= USBD_IDX_NEXT_STR, or 0xEE), as ASCII, or NULL.
const char* usb_class_string(uint8_t index);
// The number of USB interfaces (part of the Candlelight serial number).
uint8_t     usb_class_interface_count();
// Called at the end of the USB interrupt (optional).
void        usb_class_after_irq();
