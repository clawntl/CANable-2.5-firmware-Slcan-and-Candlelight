// SPDX-License-Identifier: AGPL-3.0-or-later
// Slcan: USB descriptors and class driver (CDC ACM) of the virtual COM port, on top of TinyUSB.
//
// This is not TinyUSB's own CDC class: that sends and receives one 64 byte packet per transfer, through a
// FIFO, and finishes every transfer in the main loop (tud_task). At 14000 packets/s that took more than
// 20 % of the processor, and Slcan was 15 % slower than with ST's USB stack. Here a transfer is sent straight
// from the 4 kB transmit buffer and finished transfers are handled in the USB interrupt (xfer_isr), as the
// ST stack did. The local TinyUSB patch makes starting the next OUT transfer from xfer_isr safe.

#include "usb_class.h"
#include "system.h"
#include "tusb.h"
#include "class/cdc/cdc.h"
#include "device/usbd_pvt.h"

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

// ================================= Class driver =====================================

#define RX_PACKETS  16 // received packets waiting for the main loop (one less than this can wait)

static uint8_t           RxData[RX_PACKETS][CDC_DATA_FS_MAX_PACKET_SIZE] __attribute__ ((aligned(4)));
static volatile uint32_t RxLen [RX_PACKETS];
static volatile uint32_t RxHead    = 0;     // written by the interrupt: the packet being received
static volatile uint32_t RxTail    = 0;     // written by the main loop: the oldest received packet
static volatile uint32_t RxPos     = 0;     // bytes of the oldest packet that the main loop has already taken
static volatile bool     RxStopped = false; // all buffers are full: the endpoint is closed, the host waits
static volatile bool     TxBusy    = false;
static bool              SendZLP   = false;
static cdc_line_coding_t LineCoding = { .bit_rate = 115200, .stop_bits = 0, .parity = 0, .data_bits = 8 };

bool usb_cdc_tx_idle()
{
    return !TxBusy;
}

// The data is not copied.
void usb_cdc_write(const uint8_t* buf, uint32_t len)
{
    if (!tud_mounted())
        return; // no host: drop the data

    TxBusy  = true;
    // after a multiple of 64 bytes a zero length packet must follow, otherwise the host waits for more data
    SendZLP = len > 0 && (len % CDC_DATA_FS_MAX_PACKET_SIZE) == 0;
    // interrupts off: endpoint 1 has both directions in one register, the USB interrupt re-arms the other one
    system_disable_irq();
    bool started = usbd_edpt_xfer(0, CDC_IN_EP, (uint8_t*)buf, (uint16_t)len, false);
    system_enable_irq();
    if (!started)
    {
        TxBusy  = false;
        SendZLP = false;
    }
}

const uint8_t* usb_cdc_rx_packet(uint32_t* len)
{
    uint32_t tail = RxTail;
    if (tail == RxHead)
        return NULL;
    *len = RxLen[tail] - RxPos;
    return RxData[tail] + RxPos;
}

void usb_cdc_rx_done(uint32_t count)
{
    system_disable_irq();
    if (RxTail != RxHead) // not after a bus reset since usb_cdc_rx_packet()
    {
        RxPos += count;
        if (RxPos >= RxLen[RxTail])
        {
            RxPos  = 0;
            RxTail = (RxTail + 1) % RX_PACKETS;
        }
    }
    if (RxStopped && (RxHead + 1) % RX_PACKETS != RxTail) // the interrupt found no free buffer: there is one now
    {
        RxStopped = false;
        usbd_edpt_xfer(0, CDC_OUT_EP, RxData[RxHead], CDC_DATA_FS_MAX_PACKET_SIZE, false);
    }
    system_enable_irq();
}

// A transfer on a data endpoint has finished (USB interrupt)
static bool USB_TransferDone(uint8_t rhport, uint8_t ep_addr, xfer_result_t result, uint32_t xferred_bytes)
{
    (void)result;
    if (ep_addr == CDC_OUT_EP)
    {
        if (xferred_bytes > 0)
        {
            uint32_t next = (RxHead + 1) % RX_PACKETS;
            RxLen[RxHead] = xferred_bytes;
            RxHead = next;
        }
        // always keep one buffer free: when RxHead + 1 would reach RxTail the host has to wait
        if ((RxHead + 1) % RX_PACKETS == RxTail)
            RxStopped = true;
        else
            usbd_edpt_xfer(rhport, CDC_OUT_EP, RxData[RxHead], CDC_DATA_FS_MAX_PACKET_SIZE, true);
    }
    else if (ep_addr == CDC_IN_EP)
    {
        if (SendZLP)
        {
            SendZLP = false;
            usbd_edpt_xfer(rhport, CDC_IN_EP, NULL, 0, true);
        }
        else
        {
            TxBusy = false;
        }
    }
    return true;
}

static void USB_Reset(uint8_t rhport)
{
    (void)rhport;
    TxBusy    = false;
    SendZLP   = false;
    RxStopped = false;
    RxHead    = 0;
    RxTail    = 0;
    RxPos     = 0;
}

static uint16_t USB_Open(uint8_t rhport, tusb_desc_interface_t const* itf, uint16_t max_len)
{
    if (itf->bInterfaceClass != 0x02 || itf->bInterfaceSubClass != 0x02)
        return 0;

    // interface 0 with its functional descriptors, then the data interface
    const uint8_t* desc = (const uint8_t*)itf;
    const uint8_t* end  = desc + max_len;
    for (const uint8_t* d = desc + USB_LEN_IF_DESC; tu_desc_in_bounds(d, end); d = tu_desc_next(d))
    {
        if (d[1] != USB_DESC_TYPE_ENDPOINT)
            continue;
        if (!usbd_edpt_open(rhport, (tusb_desc_endpoint_t const*)d))
            return 0;
    }
    // receive the first packet
    usbd_edpt_xfer(rhport, CDC_OUT_EP, RxData[RxHead], CDC_DATA_FS_MAX_PACKET_SIZE, false);
    return max_len;
}

// Class requests: line coding and state. They have no effect on CAN; the values are stored only
// because hosts set them when opening the port and may read them back.
static bool USB_ClassControl(uint8_t rhport, uint8_t stage, tusb_control_request_t const* req)
{
    if ((req->bmRequestType & USB_REQ_TYPE_MASK) != USB_REQ_TYPE_CLASS)
        return false;

    switch (req->bRequest)
    {
        case CDC_REQUEST_SET_LINE_CODING:
        case CDC_REQUEST_GET_LINE_CODING:
            return stage != CONTROL_STAGE_SETUP || tud_control_xfer(rhport, req, &LineCoding, sizeof(LineCoding));
        case CDC_REQUEST_SET_CONTROL_LINE_STATE:
        case CDC_REQUEST_SEND_BREAK:
            return stage != CONTROL_STAGE_SETUP || tud_control_status(rhport, req);
        default:
            return false; // unsupported: stall
    }
}

// not used: xfer_isr handles every transfer
static bool USB_TransferTask(uint8_t rhport, uint8_t ep_addr, xfer_result_t result, uint32_t xferred_bytes)
{
    (void)rhport; (void)ep_addr; (void)result; (void)xferred_bytes;
    return true;
}

static void USB_ClassInit()   {}
static bool USB_ClassDeinit() { return true; }

static const usbd_class_driver_t Slcan_Driver =
{
    .name            = "Slcan",
    .init            = USB_ClassInit,
    .deinit          = USB_ClassDeinit,
    .reset           = USB_Reset,
    .open            = USB_Open,
    .control_xfer_cb = USB_ClassControl,
    .xfer_cb         = USB_TransferTask,
    .xfer_isr        = USB_TransferDone,
    .sof             = NULL,
};

usbd_class_driver_t const* usbd_app_driver_get_cb(uint8_t* driver_count)
{
    *driver_count = 1;
    return &Slcan_Driver;
}
