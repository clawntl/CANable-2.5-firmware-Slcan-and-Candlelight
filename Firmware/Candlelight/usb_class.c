/*
    The MIT License
    Implemenatation of USB GS Class (Geschwister Schneider)
    Copyright (c) 2025 ElmueSoft / Hubert Denkmair
    Modified by the CAN Bench contributors (2026): as modified, this file is licensed under the
    AGPL-3.0-or-later (see LICENSES.md). USB stack: TinyUSB.
    https://netcult.ch/elmue/CANable Firmware Update
*/

#include "usb_class.h"
#include "usb_device.h"
#include "control.h"
#include "buffer.h"
#include "system.h"
#include "utils.h"
#include "dfu.h"
#include "can.h"
#include "profile.h"
#include "tusb.h"
#include "device/usbd_pvt.h"

#define EP_DATA_PACKET_SIZE         64                      // Data endpoints IN + OUT = max 64 byte
#define FIRMW_UPDATE_STR_IDX        (USBD_IDX_NEXT_STR + 0) // "Firmware Update Interface"
#define CANDLE_INTERFACE_STR_1_IDX  (USBD_IDX_NEXT_STR + 1) // "CAN FD Interface 1"
#define CANDLE_INTERFACE_STR_2_IDX  (USBD_IDX_NEXT_STR + 2) // "CAN FD Interface 2"
#define CANDLE_INTERFACE_STR_3_IDX  (USBD_IDX_NEXT_STR + 3) // "CAN FD Interface 3"
#define USBD_MS_OS_VENDOR_CODE      0x20                    // MS OS String: "MSFT100" + Vendor Code

// calculate total size of Configuration descriptor
#define USB_LEN_CANDLE_DESC         (USB_LEN_IF_DESC  + USB_LEN_EP_DESC * 2)
#define USB_LEN_FIRMWARE_DESC       (USB_LEN_IF_DESC  + USB_LEN_DFU_DESC)
#define USB_LEN_CONF_TOT_DESC       (USB_LEN_CFG_DESC + USB_LEN_CANDLE_DESC * CANDLE_INRERFACE_COUNT + USB_LEN_FIRMWARE_DESC)

// calculate total size of MS OS Feature descriptor
#define USB_LEN_FEATURE_DESC        16
#define USB_LEN_WINUSB_DESC         24
#define USB_LEN_MS_OS_TOT_DESC      (USB_LEN_FEATURE_DESC + USB_LEN_WINUSB_DESC * USBD_INTERFACES_COUNT)

// ----- Globals
extern bool                  GLB_ProtoExt;

// ----- Constants
// The endpoints of the CAN channels (in the configuration descriptor below)
static const uint8_t EndpointsIN [] = { 0x81, 0x83, 0x85 };

// ----- Variables
static uint8_t      EpToChannel[16] = {0}; // reverse lookup table endpoint number --> channel
static kDfuStatus   DFU_Status      = {0};
static uint8_t      CtlPort         = 0;   // the control request being answered (see usb_ctl_send())
static tusb_control_request_t const* CtlRequest = NULL;
// Endpoints to start again once the USB interrupt handler has finished (bit = endpoint number)
static volatile uint16_t RearmOut = 0; // OUT: receive the next frame from the host
static volatile uint16_t ZlpIn    = 0; // IN:  send the zero length packet

static void ResetDfuStatus();

// Device descriptor Candlelight
static const uint8_t USBD_DeviceDesc[] =
{
    USB_LEN_DEV_DESC,                  // bLength = 18 byte
    USB_DESC_TYPE_DEVICE,              // bDescriptorType = Device Descriptor
    0x00,                              // bcdUSB version
    0x02,                              // bcdUSB version  = 2.0
    0x00,                              // bDeviceClass    = Class info in interface descriptors
    0x00,                              // bDeviceSubClass
    0x00,                              // bDeviceProtocol
    USB_MAX_EP0_SIZE,                  // bMaxPacketSize  = 64 bytes
    LOBYTE(0x1D50),                    // idVendor  OpenMoko
    HIBYTE(0x1D50),                    // idVendor  OpenMoko
    LOBYTE(0x606F),                    // idProduct CANable Candlelight
    HIBYTE(0x606F),                    // idProduct CANable Candlelight
    LOBYTE(FIRMWARE_VERSION_BCD >> 8), // bcdDevice firmware version (month)
    HIBYTE(FIRMWARE_VERSION_BCD >> 8), // bcdDevice firmware version (year)
    USBD_IDX_MFC_STR,                  // Index of manufacturer  string
    USBD_IDX_PRODUCT_STR,              // Index of product string
    USBD_IDX_SERIAL_STR,               // Index of serial number string
    1                                  // bNumConfigurations
};

// Configuration Descriptor Candlelight
static const uint8_t USBD_ConfigDescFS[] =
{
    // ------ Configuration Descriptor ------
    // length = USB_LEN_CFG_DESC:
    USB_LEN_CFG_DESC,                 // bLength = 9 byte
    USB_DESC_TYPE_CONFIGURATION,      // bDescriptorType: Configuration
    USB_LEN_CONF_TOT_DESC,            // wTotalLength
    0x00,
    USBD_INTERFACES_COUNT,            // bNumInterfaces: 2, 3 or 4 interfaces
    0x01,                             // bConfigurationValue
    0x00,                             // iConfiguration (String not used)
    0x80 | USBD_SELF_POWERED,         // bmAttributes
    0x4B,                             // MaxPower 150 mA

    // ========================= CANDLELIGHT 1 ==========================

    // ------ Interface descriptor ------
    // length = USB_LEN_CANDLE_DESC:
    USB_LEN_IF_DESC,                  // bLength = 9 byte
    USB_DESC_TYPE_INTERFACE,          // bDescriptorType: Interface
    0,                                // bInterfaceNumber: 0
    0x00,                             // bAlternateSetting
    0x02,                             // bNumEndpoints
    0xFF,                             // bInterfaceClass:    Vendor Specific
    0xFF,                             // bInterfaceSubClass: Vendor Specific
    0xFF,                             // bInterfaceProtocol: Vendor Specific
    CANDLE_INTERFACE_STR_1_IDX,       // iInterface

    // ----- Endpoint IN descriptor ------
    USB_LEN_EP_DESC,                  // bLength = 7 byte
    USB_DESC_TYPE_ENDPOINT,           // bDescriptorType: Endpoint
    0x81,                             // bEndpointAddress
    0x02,                             // bmAttributes: bulk
    LOBYTE(EP_DATA_PACKET_SIZE),      // wMaxPacketSize
    HIBYTE(EP_DATA_PACKET_SIZE),
    0x00,                             // bInterval

    // ----- Endpoint OUT descriptor ------
    USB_LEN_EP_DESC,                  // bLength = 7 byte
    USB_DESC_TYPE_ENDPOINT,           // bDescriptorType: Endpoint
    0x02,                             // bEndpointAddress
    0x02,                             // bmAttributes: bulk
    LOBYTE(EP_DATA_PACKET_SIZE),      // wMaxPacketSize
    HIBYTE(EP_DATA_PACKET_SIZE),
    0x00,                             // bInterval

    // ======================== FIRMWARE UPDATE =========================

    // ------ DFU Interface descriptor ------
    // length = USB_LEN_FIRMWARE_DESC:
    USB_LEN_IF_DESC,                  // bLength = 9 byte
    USB_DESC_TYPE_INTERFACE,          // bDescriptorType: Interface
    FIRMW_UPDATE_INTERFACE,           // bInterfaceNumber: 1 = Firmware Update
    0x00,                             // bAlternateSetting
    0x00,                             // bNumEndpoints
    0xFE,                             // bInterfaceClass: Vendor Specific
    0x01,                             // bInterfaceSubClass
    0x01,                             // bInterfaceProtocol : Runtime mode
    FIRMW_UPDATE_STR_IDX,            // iInterface

    // ------ DFU Functional descriptor ------
    USB_LEN_DFU_DESC,                 // bLength = 9 byte
    0x21,                             // bDescriptorType: DFU FUNCTIONAL
    0x0B,                             // bmAttributes: detach, upload, download
    0xFF, 0x00,                       // wDetachTimeOut
    0x00, 0x08,                       // wTransferSize
    0x1a, 0x01,                       // bcdDFUVersion: 1.1a

#if CANDLE_INRERFACE_COUNT > 1

    // ========================= CANDLELIGHT 2 ==========================

    // ------ Interface descriptor ------
    // length = USB_LEN_CANDLE_DESC:
    USB_LEN_IF_DESC,                  // bLength = 9 byte
    USB_DESC_TYPE_INTERFACE,          // bDescriptorType: Interface
    2,                                // bInterfaceNumber: 2
    0x00,                             // bAlternateSetting
    0x02,                             // bNumEndpoints
    0xFF,                             // bInterfaceClass:    Vendor Specific
    0xFF,                             // bInterfaceSubClass: Vendor Specific
    0xFF,                             // bInterfaceProtocol: Vendor Specific
    CANDLE_INTERFACE_STR_2_IDX,       // iInterface

    // ----- Endpoint IN descriptor ------
    USB_LEN_EP_DESC,                  // bLength = 7 byte
    USB_DESC_TYPE_ENDPOINT,           // bDescriptorType: Endpoint
    0x83,                             // bEndpointAddress
    0x02,                             // bmAttributes: bulk
    LOBYTE(EP_DATA_PACKET_SIZE),      // wMaxPacketSize
    HIBYTE(EP_DATA_PACKET_SIZE),
    0x00,                             // bInterval

    // ----- Endpoint OUT descriptor ------
    USB_LEN_EP_DESC,                  // bLength = 7 byte
    USB_DESC_TYPE_ENDPOINT,           // bDescriptorType: Endpoint
    0x04,                             // bEndpointAddress
    0x02,                             // bmAttributes: bulk
    LOBYTE(EP_DATA_PACKET_SIZE),      // wMaxPacketSize
    HIBYTE(EP_DATA_PACKET_SIZE),
    0x00,                             // bInterval

#endif

#if CANDLE_INRERFACE_COUNT > 2

    // ========================= CANDLELIGHT 3 ==========================

    // ------ Interface descriptor ------
    // length = USB_LEN_CANDLE_DESC:
    USB_LEN_IF_DESC,                  // bLength = 9 byte
    USB_DESC_TYPE_INTERFACE,          // bDescriptorType: Interface
    3,                                // bInterfaceNumber: 3
    0x00,                             // bAlternateSetting
    0x02,                             // bNumEndpoints
    0xFF,                             // bInterfaceClass:    Vendor Specific
    0xFF,                             // bInterfaceSubClass: Vendor Specific
    0xFF,                             // bInterfaceProtocol: Vendor Specific
    CANDLE_INTERFACE_STR_3_IDX,       // iInterface

    // ----- Endpoint IN descriptor ------
    USB_LEN_EP_DESC,                  // bLength = 7 byte
    USB_DESC_TYPE_ENDPOINT,           // bDescriptorType: Endpoint
    0x85,                             // bEndpointAddress
    0x02,                             // bmAttributes: bulk
    LOBYTE(EP_DATA_PACKET_SIZE),      // wMaxPacketSize
    HIBYTE(EP_DATA_PACKET_SIZE),
    0x00,                             // bInterval

    // ----- Endpoint OUT descriptor ------
    USB_LEN_EP_DESC,                  // bLength = 7 byte
    USB_DESC_TYPE_ENDPOINT,           // bDescriptorType: Endpoint
    0x06,                             // bEndpointAddress
    0x02,                             // bmAttributes: bulk
    LOBYTE(EP_DATA_PACKET_SIZE),      // wMaxPacketSize
    HIBYTE(EP_DATA_PACKET_SIZE),
    0x00,                             // bInterval

#endif
};

//  Microsoft Compatible ID Feature Descriptor
static const uint8_t USBD_MicrosoftFeatureDescr[] =
{
    // length = USB_LEN_FEATURE_DESC:
    LOBYTE(USB_LEN_MS_OS_TOT_DESC),   // length 0
    HIBYTE(USB_LEN_MS_OS_TOT_DESC),   // length 1
    0x00,                             // length 2
    0x00,                             // length 3
    0x00, 0x01,                       // version 1.0
    0x04, 0x00,                       // descr index (0x0004)
    USBD_INTERFACES_COUNT,            // number of sections (2, 3 or 4)
    0x00, 0x00, 0x00, 0x00,           // reserved
    0x00, 0x00, 0x00,
    // ------------------------
    // length = USB_LEN_WINUSB_DESC:
    0x00,                             // interface number: 0 = Candlelight 1
    0x01,                             // reserved - 1 byte
    0x57, 0x49, 0x4E, 0x55,           // compatible ID ("WINUSB\0\0") - 8 bytes
    0x53, 0x42, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00,           // sub-compatible ID - 8 bytes
    0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00,           // reserved - 6 bytes
    0x00, 0x00,
    // ------------------------
    // length = USB_LEN_WINUSB_DESC:
    FIRMW_UPDATE_INTERFACE,           // interface number: 1 = Firmware Update
    0x01,                             // reserved - 1 byte
    0x57, 0x49, 0x4E, 0x55,           // compatible ID ("WINUSB\0\0") - 8 bytes
    0x53, 0x42, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00,           // sub-compatible ID - 8 bytes
    0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00,           // reserved - 6 bytes
    0x00, 0x00,
#if CANDLE_INRERFACE_COUNT > 1
    // length = USB_LEN_WINUSB_DESC:
    0x02,                             // interface number: 2 = Candlelight 2
    0x01,                             // reserved - 1 byte
    0x57, 0x49, 0x4E, 0x55,           // compatible ID ("WINUSB\0\0") - 8 bytes
    0x53, 0x42, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00,           // sub-compatible ID - 8 bytes
    0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00,           // reserved - 6 bytes
    0x00, 0x00,
#endif
#if CANDLE_INRERFACE_COUNT > 2
    // length = USB_LEN_WINUSB_DESC:
    0x03,                             // interface number: 3 = Candlelight 3
    0x01,                             // reserved - 1 byte
    0x57, 0x49, 0x4E, 0x55,           // compatible ID ("WINUSB\0\0") - 8 bytes
    0x53, 0x42, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00,           // sub-compatible ID - 8 bytes
    0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00,           // reserved - 6 bytes
    0x00, 0x00,
#endif
};

// Microsoft Extended Properties Descriptor
static const uint8_t USBD_MicrosoftExtPropertyDescr[] =
{
    0x92, 0x00, 0x00, 0x00, // length
    0x00, 0x01,             // version 1.0
    0x05, 0x00,             // descr index (0x0005)
    0x01, 0x00,             // number of sections
    0x88, 0x00, 0x00, 0x00, // property section size
    0x07, 0x00, 0x00, 0x00, // property data type 7: Unicode REG_MULTI_SZ
    0x2a, 0x00,             // property name length

    0x44, 0x00, 0x65, 0x00, // property name "DeviceInterfaceGUIDs"
    0x76, 0x00, 0x69, 0x00,
    0x63, 0x00, 0x65, 0x00,
    0x49, 0x00, 0x6e, 0x00,
    0x74, 0x00, 0x65, 0x00,
    0x72, 0x00, 0x66, 0x00,
    0x61, 0x00, 0x63, 0x00,
    0x65, 0x00, 0x47, 0x00,
    0x55, 0x00, 0x49, 0x00,
    0x44, 0x00, 0x73, 0x00,
    0x00, 0x00,

    0x50, 0x00, 0x00, 0x00, // property data length

    0x7b, 0x00, 0x63, 0x00, // property name: "{c15b4308-04d3-11e6-b3ea-6057189e6443}\0\0" == Unique Candlelight GUID
    0x31, 0x00, // <----- This '1' at offset 70 will be replaced with a '2' for the DFU interface
    0x35, 0x00,
    0x62, 0x00, 0x34, 0x00,
    0x33, 0x00, 0x30, 0x00,
    0x38, 0x00, 0x2d, 0x00,
    0x30, 0x00, 0x34, 0x00,
    0x64, 0x00, 0x33, 0x00,
    0x2d, 0x00, 0x31, 0x00,
    0x31, 0x00, 0x65, 0x00,
    0x36, 0x00, 0x2d, 0x00,
    0x62, 0x00, 0x33, 0x00,
    0x65, 0x00, 0x61, 0x00,
    0x2d, 0x00, 0x36, 0x00,
    0x30, 0x00, 0x35, 0x00,
    0x37, 0x00, 0x31, 0x00,
    0x38, 0x00, 0x39, 0x00,
    0x65, 0x00, 0x36, 0x00,
    0x34, 0x00, 0x34, 0x00,
    0x33, 0x00, 0x7d, 0x00,
    0x00, 0x00, 0x00, 0x00
};


// =========================================================================================================
// Descriptors (TinyUSB callbacks)

uint8_t const* tud_descriptor_device_cb()
{
    return USBD_DeviceDesc;
}

uint8_t const* tud_descriptor_configuration_cb(uint8_t index)
{
    (void)index;
    return USBD_ConfigDescFS;
}

uint8_t usb_class_interface_count()
{
    return USBD_INTERFACES_COUNT;
}

// Class-specific strings: interface names and the Microsoft OS string descriptor
const char* usb_class_string(uint8_t index)
{
    switch (index)
    {
        // The interface name is important: Windows displays it while the driver is installed.
        // Do not display an abbreviation like "gs_usb" that an ordinary computer user will not understand.
#if CANDLE_INRERFACE_COUNT > 1
        case CANDLE_INTERFACE_STR_1_IDX: return "CAN FD Interface 1";
        case CANDLE_INTERFACE_STR_2_IDX: return "CAN FD Interface 2";
        case CANDLE_INTERFACE_STR_3_IDX: return "CAN FD Interface 3";
#else
        case CANDLE_INTERFACE_STR_1_IDX: return "CAN FD Interface";
#endif
        case FIRMW_UPDATE_STR_IDX:       return "Firmware Update Interface";

        // Microsoft OS String Descriptor: "MSFT100" + the vendor code (0x20 = ' ') with which Windows
        // then asks for the Microsoft OS feature descriptors (see USB_CustomRequest()).
        case 0xEE:                       return "MSFT100 ";
        default:                         return NULL;
    }
}

// =========================================================================================================
// Control requests

// Answers the control request being handled with data (IN) or provides the buffer for its data (OUT).
// Called by control.c during the SETUP stage. The buffer must stay valid until the transfer has
// finished: TinyUSB sends and receives it 64 bytes at a time. A request without data is acknowledged.
void usb_ctl_send(void* data, uint16_t len)
{
    tud_control_xfer(CtlPort, CtlRequest, data, len);
}

void usb_ctl_receive(void* buf, uint16_t len)
{
    if (len == 0) tud_control_status(CtlPort, CtlRequest);
    else          tud_control_xfer  (CtlPort, CtlRequest, buf, len);
}

// Handle Microsoft OS requests (required for automatic driver installation on Windows).
// Windows sends an interface request, but for testing with WinUSB it is required that also a device request is answered the same way.
// For details see docs/candlelight-protocol.md (Windows driver installation)
// return true if request was handled
static bool USB_CustomRequest(tusb_control_request_t const* req)
{
    if (req->bRequest != USBD_MS_OS_VENDOR_CODE || req->wValue >= USBD_INTERFACES_COUNT)
        return false;

    uint8_t recipient = req->bmRequestType & USB_REQ_RECIPIENT_MASK;
    if (recipient != USB_REQ_RECIPIENT_DEVICE && recipient != USB_REQ_RECIPIENT_INTERFACE)
        return false;

    switch (req->wIndex) // wIndex = requested descriptor type
    {
        case 4: // Microsoft OS Feature Request
            usb_ctl_send((void*)USBD_MicrosoftFeatureDescr, MIN(sizeof(USBD_MicrosoftFeatureDescr), req->wLength));
            return true;

        case 5: // Microsoft OS Extended Properties Request
        {
            // IMPORTANT: In the legacy firmware it was wrong to return only a GUID for interface 0.
            // If no GUID is returned for the DFU interface, Windows will not install the WinUSB driver
            // and the Firmware Updater cannot switch the CANable into DFU mode!
            // for Candlelight     interface return GUID "{c15b4308-04d3-11e6-b3ea-6057189e6443}"
            // for Firmware Update interface return GUID "{c25b4308-04d3-11e6-b3ea-6057189e6443}"
            static uint8_t buf[sizeof(USBD_MicrosoftExtPropertyDescr)];
            memcpy(buf, USBD_MicrosoftExtPropertyDescr, sizeof(buf));
            if (req->wValue == FIRMW_UPDATE_INTERFACE)
                buf[70] = '2';

            usb_ctl_send(buf, MIN(sizeof(buf), req->wLength));
            return true;
        }
    }
    return false;
}

// request has destination to interface 1 (firmware update)
static bool USB_DFU_Request(tusb_control_request_t const* req)
{
    if ((req->bmRequestType & USB_REQ_RECIPIENT_MASK) != USB_REQ_RECIPIENT_INTERFACE ||
        (req->bmRequestType & USB_REQ_TYPE_MASK)      != USB_REQ_TYPE_CLASS)
        return false; // stall endpoint 0

    switch (req->bRequest)
    {
        case DFU_RequDetach:
        {
            ResetDfuStatus();

            // Enter DFU mode with a delay of 300 ms
            // If the pin BOOT0 was disabled the user must reconnect the USB cable to generate a hardware reset.
            // Inform the firmware updater that the device cannot enter DFU mode by returning state DfuSte_AppDetach
            // Added in CANable 2.5: In case of State = DfuState_Error, eFeedback is sent in StringIdx.
            eFeedback e_Feedback = dfu_switch_to_bootloader();
            switch (e_Feedback)
            {
                case FBK_Success:
                    break;
                case FBK_ResetRequired:
                    DFU_Status.State = DfuState_AppDetach; // hardware reset required --> user must disconnect USB cable
                    break;
                default: // FBK_UnsupportedFeature, FBK_AdapterMustBeClosed, FBK_OptBytesProgrFailed
                    DFU_Status.State     = DfuState_Error;
                    DFU_Status.StringIdx = e_Feedback; // use the byte StringIdx to transfer the feedback code.
                    break;
            }
            usb_ctl_receive(NULL, 0); // acknowledge
            return true;
        }
        case DFU_RequGetStatus:
            usb_ctl_send(&DFU_Status, MIN(sizeof(DFU_Status), req->wLength));
            return true;

        case DFU_RequClearStatus:
            ResetDfuStatus();
            usb_ctl_receive(NULL, 0); // acknowledge
            return true;

        default:
            return false; // stall endpoint 0
    }
}

// Initialize the default response to DFU_RequGetStatus
static void ResetDfuStatus()
{
    DFU_Status.Status    = DfuStatus_OK;     // no error
    DFU_Status.State     = DfuState_AppIdle; // in application mode and idle
    DFU_Status.StringIdx = 0xFF;             // invalid value -> no string or feedback code available
}

// All vendor and class requests of the Candlelight and DFU interfaces (and vendor requests to the device).
// stage SETUP: answer with usb_ctl_send() / provide a buffer with usb_ctl_receive(), or return false to stall.
// stage DATA:  the OUT data of a request has arrived in that buffer.
// IMPORTANT: Read comment of control_setup_OUT_data() !!!
static bool USB_ControlRequest(uint8_t rhport, uint8_t stage, tusb_control_request_t const* req)
{
    if (stage == CONTROL_STAGE_DATA)
    {
        uint8_t type = req->bmRequestType & USB_REQ_TYPE_MASK;
        if ((req->bmRequestType & USB_REQ_DIRECTION_MASK) == USB_REQ_DIRECTION_OUT &&
            (type == USB_REQ_TYPE_VENDOR || type == USB_REQ_TYPE_CLASS) && req->wIndex != FIRMW_UPDATE_INTERFACE)
        {
            control_setup_OUT_data();
        }
        return true;
    }
    if (stage != CONTROL_STAGE_SETUP)
        return true; // status stage: nothing to do

    CtlPort    = rhport;
    CtlRequest = req;

    if (USB_CustomRequest(req))
        return true;

    // wIndex = interface number
    if (req->wIndex == FIRMW_UPDATE_INTERFACE)
        return USB_DFU_Request(req);

    return control_setup_request(req); // false --> stall endpoint 0
}

// TinyUSB: every vendor request (Candlelight requests, Microsoft OS descriptors)
bool tud_vendor_control_xfer_cb(uint8_t rhport, uint8_t stage, tusb_control_request_t const* request)
{
    return USB_ControlRequest(rhport, stage, request);
}

// =========================================================================================================
// Class driver: the Candlelight interfaces and the DFU run-time interface

static void USB_Reset(uint8_t rhport)
{
    (void)rhport;
    RearmOut = 0;
    ZlpIn    = 0;
    for (uint8_t C=0; C<CANDLE_INRERFACE_COUNT; C++)
    {
        buf_class* inst = buf_get_instance(C);
        inst->TxBusy  = false;
        inst->SendZLP = false;
    }
    ResetDfuStatus();
}

// The host has chosen the configuration: claim our interfaces and open their endpoints.
// Returns the length of the descriptors used, 0 if the interface is not ours.
static uint16_t USB_Open(uint8_t rhport, tusb_desc_interface_t const* itf, uint16_t max_len)
{
    if (itf->bInterfaceClass == 0xFE && itf->bInterfaceSubClass == 0x01) // DFU run-time
    {
        uint16_t len = USB_LEN_IF_DESC + USB_LEN_DFU_DESC;
        return len <= max_len ? len : 0;
    }

    if (itf->bInterfaceClass != 0xFF || itf->bNumEndpoints != 2) // Candlelight (vendor specific)
        return 0;

    uint16_t len = USB_LEN_IF_DESC + 2 * USB_LEN_EP_DESC;
    if (len > max_len)
        return 0;

    // interface 0 = channel 0, interface 1 = DFU, interfaces 2, 3 = channels 1, 2
    uint8_t channel = itf->bInterfaceNumber == 0 ? 0 : itf->bInterfaceNumber - 1;
    if (channel >= CANDLE_INRERFACE_COUNT)
        return 0;

    uint8_t ep_out, ep_in;
    if (!usbd_open_edpt_pair(rhport, (uint8_t const*)itf + USB_LEN_IF_DESC, 2, TUSB_XFER_BULK, &ep_out, &ep_in))
        return 0;

    // fill reverse lookup table: endpoint --> channel
    EpToChannel[ep_in  & 0xF] = channel; // 0x81 --> 0, 0x83 --> 1, 0x85 --> 2
    EpToChannel[ep_out & 0xF] = channel; // 0x02 --> 0, 0x04 --> 1, 0x06 --> 2

    buf_class* inst = buf_get_instance(channel);
    inst->TxBusy  = false;
    inst->SendZLP = false;

    // receive the first frame from the host into from_host_buf
    usbd_edpt_xfer(rhport, ep_out, inst->from_host_buf, sizeof(inst->from_host_buf), false);
    return len;
}

// Class requests to the interfaces (DFU, and Candlelight requests sent as class requests)
static bool USB_ClassControl(uint8_t rhport, uint8_t stage, tusb_control_request_t const* req)
{
    // standard requests (GET_INTERFACE, SET_INTERFACE) are answered by TinyUSB
    if ((req->bmRequestType & USB_REQ_TYPE_MASK) == USB_REQ_TYPE_STANDARD)
        return false;
    return USB_ControlRequest(rhport, stage, req);
}

// A transfer on a Candlelight endpoint has finished. Called in the USB interrupt (xfer_isr), as the
// ST stack did: at full CAN FD load, waiting for the main loop before the OUT endpoint takes the next
// frame cost about 20 % throughput. buf_store_can_frame_blob() is written for interrupt context.
// The next transfer is NOT started here: the fsdev driver calls this in the middle of its endpoint
// handling and afterwards resets the transfer's length, which corrupted a transfer started from here
// (CAN FD frames arrived split and garbled). usb_class_after_irq() starts it instead.
static bool USB_TransferDone(uint8_t rhport, uint8_t ep_addr, xfer_result_t result, uint32_t xferred_bytes)
{
    (void)rhport;
    (void)result;
    (void)xferred_bytes;
    uint8_t ep_num  = ep_addr & 0xF;
    uint8_t channel = EpToChannel[ep_num];
    buf_class* usb_buf = buf_get_instance(channel);

    if (tu_edpt_dir(ep_addr) == TUSB_DIR_OUT)
    {
        // host data has arrived on the USB OUT endpoint (0x02, 0x04, 0x06)
        // Legacy routes all traffic though interface 0
        buf_store_can_frame_blob(GLB_ProtoExt ? channel : 0, usb_buf->from_host_buf);
        RearmOut |= 1u << ep_num;
        prof_count(PROF_OUT_XFER);
    }
    else
    {
        // The data from USBD_SendInDataToHost() has been sent to the host on the IN endpoint (0x81, 0x83, 0x85)
        // After sending a multiple of 64 bytes a zero length packet (ZLP) must follow, otherwise the host
        // would wait for more data. (This was missing in the legacy firmware.)
        if (usb_buf->SendZLP)
        {
            usb_buf->SendZLP = false;
            ZlpIn |= 1u << ep_num;
        }
        else
        {
            usb_buf->TxBusy = false;
        }
    }
    return true;
}

// Called at the end of the USB interrupt, after TinyUSB's driver has finished with the endpoints.
void usb_class_after_irq()
{
    for (uint8_t ep = 1; RearmOut | ZlpIn; ep++)
    {
        uint16_t bit = 1u << ep;
        if (RearmOut & bit)
        {
            RearmOut &= ~bit;
            buf_class* usb_buf = buf_get_instance(EpToChannel[ep]);
            usbd_edpt_xfer(0, ep, usb_buf->from_host_buf, sizeof(usb_buf->from_host_buf), true);
        }
        if (ZlpIn & bit)
        {
            ZlpIn &= ~bit;
            usbd_edpt_xfer(0, 0x80 | ep, NULL, 0, true);
        }
    }
}

// not used: xfer_isr handles every transfer
static bool USB_TransferTask(uint8_t rhport, uint8_t ep_addr, xfer_result_t result, uint32_t xferred_bytes)
{
    (void)rhport;
    (void)ep_addr;
    (void)result;
    (void)xferred_bytes;
    return true;
}

static void USB_ClassInit()   {}
static bool USB_ClassDeinit() { return true; }

static const usbd_class_driver_t Candle_Driver =
{
    .name            = "Candlelight",
    .init            = USB_ClassInit,
    .deinit          = USB_ClassDeinit,
    .reset           = USB_Reset,
    .open            = USB_Open,
    .control_xfer_cb = USB_ClassControl,
    .xfer_cb         = USB_TransferTask,
    .xfer_isr        = USB_TransferDone,
    .sof             = NULL,
};

// TinyUSB: our class driver
usbd_class_driver_t const* usbd_app_driver_get_cb(uint8_t* driver_count)
{
    *driver_count = 1;
    return &Candle_Driver;
}

// ==================================== IN Transfer ==========================================

// This function is called from the main loop only after usb_buf->TxBusy == false.
// Send frame(s) to the host on IN endpoint, either kHostFrameLegacy or kRxFrameExt or kBlob
void USBD_SendInDataToHost(uint8_t channel, uint8_t* buf, uint16_t len)
{
    // Legacy protocol routes all CAN channels through interface 0
    if (!GLB_ProtoExt)
        channel = 0;

    if (!tud_mounted())
        return; // no host: the data is dropped

    buf_class* usb_buf = buf_get_instance(channel);
    prof_count(PROF_IN_XFER);
    usb_buf->TxBusy  = true;
    usb_buf->SendZLP = len > 0 && (len % EP_DATA_PACKET_SIZE) == 0;

    // IMPORTANT:
    // The transfer does not copy the data: buf_class.to_host_buf must stay unchanged until it has been sent.
    // Data longer than 64 bytes is sent in several USB packets.
    // interrupts off: the USB interrupt starts transfers on the other endpoints (usb_class_after_irq)
    system_disable_irq();
    bool started = usbd_edpt_xfer(0, EndpointsIN[channel], buf, len, false);
    system_enable_irq();
    if (!started)
    {
        usb_buf->TxBusy  = false;
        usb_buf->SendZLP = false;
    }
}
