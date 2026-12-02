// SPDX-License-Identifier: AGPL-3.0-or-later
// Slcan: USB descriptors of the virtual COM port. The CDC ACM class (line coding, control line
// state, data endpoints) is TinyUSB's; the data path is in usb_interface.c.

#include "usb_class.h"
#include "tusb.h"

#define CDC_IN_EP             0x81  // EP1 IN:  data to the host
#define CDC_OUT_EP            0x01  // EP1 OUT: data from the host
#define CDC_NOTI_EP           0x82  // EP2 IN:  notifications (interrupt)
#define CDC_NOTI_PACKET_SIZE  8
#define CDC_CONFIG_DESC_SIZE  67

// Device descriptor
static const uint8_t DeviceDesc[] =
{
    USB_LEN_DEV_DESC,                  // bLength = 18 byte
    USB_DESC_TYPE_DEVICE,              // bDescriptorType = Device
    0x00, 0x02,                        // bcdUSB = 2.0
    0x02,                              // bDeviceClass    = Communications (virtual COM port)
    0x02,                              // bDeviceSubClass = Abstract Control Model
    0x00,                              // bDeviceProtocol
    USB_MAX_EP0_SIZE,                  // bMaxPacketSize0 = 64 bytes
    LOBYTE(0x16D0), HIBYTE(0x16D0),    // idVendor  = MCS
    LOBYTE(0x117E), HIBYTE(0x117E),    // idProduct = CANable Slcan
    LOBYTE(FIRMWARE_VERSION_BCD >> 8), // bcdDevice = firmware version (month)
    HIBYTE(FIRMWARE_VERSION_BCD >> 8), //             firmware version (year)
    USBD_IDX_MFC_STR,                  // iManufacturer
    USBD_IDX_PRODUCT_STR,              // iProduct
    USBD_IDX_SERIAL_STR,               // iSerialNumber
    1                                  // bNumConfigurations
};

// Configuration descriptor: CDC control interface (with notification endpoint) + CDC data interface.
// The same layout as before the move to TinyUSB, so the COM port keeps its drivers and settings.
static const uint8_t ConfigDesc[] =
{
    // Configuration
    USB_LEN_CFG_DESC, USB_DESC_TYPE_CONFIGURATION,
    LOBYTE(CDC_CONFIG_DESC_SIZE), HIBYTE(CDC_CONFIG_DESC_SIZE), // wTotalLength
    USBD_INTERFACES_COUNT,             // bNumInterfaces
    0x01,                              // bConfigurationValue
    0x00,                              // iConfiguration (none)
    0x80 | USBD_SELF_POWERED,          // bmAttributes
    0x4B,                              // bMaxPower = 150 mA

    // Interface 0: communication, Abstract Control Model, AT commands
    USB_LEN_IF_DESC, USB_DESC_TYPE_INTERFACE, 0x00, 0x00, 0x01, 0x02, 0x02, 0x01, 0x00,
    // Header functional descriptor: CDC 1.10
    0x05, 0x24, 0x00, 0x10, 0x01,
    // Call management functional descriptor: no call management, data interface 1
    0x05, 0x24, 0x01, 0x00, 0x01,
    // Abstract control management functional descriptor: line coding and serial state
    0x04, 0x24, 0x02, 0x02,
    // Union functional descriptor: control interface 0, data interface 1
    0x05, 0x24, 0x06, 0x00, 0x01,
    // Notification endpoint: interrupt, 8 bytes, every 16 ms
    USB_LEN_EP_DESC, USB_DESC_TYPE_ENDPOINT, CDC_NOTI_EP, 0x03, LOBYTE(CDC_NOTI_PACKET_SIZE), HIBYTE(CDC_NOTI_PACKET_SIZE), 0x10,

    // Interface 1: data
    USB_LEN_IF_DESC, USB_DESC_TYPE_INTERFACE, 0x01, 0x00, 0x02, 0x0A, 0x00, 0x00, 0x00,
    // Data OUT endpoint: bulk, 64 bytes
    USB_LEN_EP_DESC, USB_DESC_TYPE_ENDPOINT, CDC_OUT_EP, 0x02, LOBYTE(CDC_DATA_FS_MAX_PACKET_SIZE), HIBYTE(CDC_DATA_FS_MAX_PACKET_SIZE), 0x00,
    // Data IN endpoint: bulk, 64 bytes
    USB_LEN_EP_DESC, USB_DESC_TYPE_ENDPOINT, CDC_IN_EP,  0x02, LOBYTE(CDC_DATA_FS_MAX_PACKET_SIZE), HIBYTE(CDC_DATA_FS_MAX_PACKET_SIZE), 0x00,
};

_Static_assert(sizeof(ConfigDesc) == CDC_CONFIG_DESC_SIZE, "wTotalLength does not match the configuration descriptor");

uint8_t const* tud_descriptor_device_cb()
{
    return DeviceDesc;
}

uint8_t const* tud_descriptor_configuration_cb(uint8_t index)
{
    (void)index;
    return ConfigDesc;
}

// Slcan has no class-specific strings
const char* usb_class_string(uint8_t index)
{
    (void)index;
    return NULL;
}

uint8_t usb_class_interface_count()
{
    return USBD_INTERFACES_COUNT;
}
