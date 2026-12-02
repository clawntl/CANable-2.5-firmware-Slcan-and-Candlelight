/*
    The MIT License
    Implemenatation of USB GS Class (Geschwister Schneider)
    Copyright (c) 2025 ElmueSoft / Hubert Denkmair
    Modified by the CAN Bench contributors (2026): as modified, this file is licensed under the
    AGPL-3.0-or-later with an additional permission for ST's USB library (see LICENSES.md).
    https://netcult.ch/elmue/CANable Firmware Update
*/

#include "settings.h"
#include "can.h"
#include "utils.h"
#include "error.h"
#include "led.h"
#include "dfu.h"
#include "control.h"
#include "usb_ioreq.h"

// ----- Globals
extern eUserFlags     GLB_UserFlags[CHANNEL_COUNT];
extern bool           GLB_ProtoExt;

// ---- Settings  (from settings.h)
extern int            SET_TermPins[CHANNEL_COUNT];

// legacy Geschwister Schneider protocol
kCapabilityClassic    GS_CapabilityClassic;
kCapabilityFD         GS_CapabilityFD;
kDeviceVersion        GS_DeviceVersion = {0};
// extended protocol
kBoardInfo            EXT_BoardInfo    = {0};
eFeedback             EXT_LastError    = FBK_Success;

// Buffer for Endpoint 0 data (SETUP requests with Flash Write Data of 2 kB)
// This buffer contains OUT data from the host in the second stage of SETUP requests.
uint8_t __aligned(4)  ep0_buf[MAX(USB_MAX_EP0_SIZE, MAX_FLASH_DATA_LEN + 8)];

// SETUP requests with OUT data are executed in two stages,
// the first stage uses this variable to pass the request to the second stage.
USBD_SetupReqTypedef  last_setup = {0};

// called from the main loop
void control_init()
{
    for (int C=0; C<CHANNEL_COUNT; C++)
    {
        // all the other flags must be enabled by the user
        GLB_UserFlags[C] = USR_CandleDefault;
    }

    uint32_t hal_version = HAL_GetHalVersion();
    GS_DeviceVersion.hal_ver_high   = hal_version >> 24;
    GS_DeviceVersion.hal_ver_mid    = hal_version >> 16;
    GS_DeviceVersion.hal_ver_low    = hal_version >>  8;
    GS_DeviceVersion.sw_version_bcd = FIRMWARE_VERSION_BCD; // BCD version 0x250814 --> display as "25.08.14" (14th august 2025)
    GS_DeviceVersion.hw_version_bcd = 0x200;                // BCD version 0x200    --> display as  "2.00" (hardware = CANable 2.0)
    GS_DeviceVersion.icount         = CHANNEL_COUNT - 1;    // interface count - 1

    // ------------------------------------------------

    GS_CapabilityClassic.feature = GS_DevFlagListenOnly     |
                                   GS_DevFlagLoopback       |
                                   GS_DevFlagOneShot        |
                                   GS_DevFlagTimestamp      |
                                   GS_DevFlagIdentify       |
                                   GS_DevFlagCAN_FD         |
                                   GS_DevFlagBitTimingFD    |
                                   GS_DevFlagGetErrorState  |
                                   EXT_DevFlagProtocolExt |
                                   EXT_DevFlagSendUsbBlobs;
    if (SET_TermPins[0] > 0)
        GS_CapabilityClassic.feature |= GS_DevFlagTermination;

    // ------------------------------------------------

    // store the REAL limits of the processor, not totally wrong values as in the legacy firmware from Hubert Denkmair
    bitlimits* limits = utils_get_bit_limits(false);

    GS_CapabilityClassic.fclk_can      = system_get_can_clock();
    GS_CapabilityClassic.time.seg1_min = 1;
    GS_CapabilityClassic.time.seg1_max = limits->seg1_max;
    GS_CapabilityClassic.time.seg2_min = 1;
    GS_CapabilityClassic.time.seg2_max = limits->seg2_max;
    GS_CapabilityClassic.time.brp_min  = 1;
    GS_CapabilityClassic.time.brp_max  = limits->brp_max;
    GS_CapabilityClassic.time.brp_inc  = 1;
    GS_CapabilityClassic.time.sjw_max  = limits->sjw_max;

    // ------------------------------------------------

    limits = utils_get_bit_limits(true);

    GS_CapabilityFD.fclk_can = GS_CapabilityClassic.fclk_can;
    GS_CapabilityFD.feature  = GS_CapabilityClassic.feature;
    GS_CapabilityFD.time_nom = GS_CapabilityClassic.time;

    GS_CapabilityFD.time_data.seg1_min = 1;
    GS_CapabilityFD.time_data.seg1_max = limits->seg1_max;
    GS_CapabilityFD.time_data.seg2_min = 1;
    GS_CapabilityFD.time_data.seg2_max = limits->seg2_max;
    GS_CapabilityFD.time_data.brp_min  = 1;
    GS_CapabilityFD.time_data.brp_max  = limits->brp_max;
    GS_CapabilityFD.time_data.brp_inc  = 1;
    GS_CapabilityFD.time_data.sjw_max  = limits->sjw_max;

    // -------------- Added in CANable 2.5 ----------------

    EXT_BoardInfo.McuDeviceID = (uint16_t)HAL_GetDEVID();
    strcpy(EXT_BoardInfo.McuName,   TARGET_MCU);   // "STM32G431"  (from makefile)
    strcpy(EXT_BoardInfo.BoardName, ADAPTER_NAME); // "Multiboard", "Openlight Labs",... (from makefile)

#if HSE_VALUE > 0
    EXT_BoardInfo.BoardFlags |= BRD_Quartz_In_Use;
#endif
}

// A SETUP vendor request packet has been received (first stage).
// For IN  data requests (to the host) send the response.
// For OUT data requests (from the host) provide a buffer which will be filled and passed to control_vendor_OUT_data()
// See "USB Tutorial.chm" in subfolder "Documentation"
// This function is called from HAL_PCD_SetupStageCallback() -> USBD_LL_SetupStage() -> USBD_StdDevReq() -> USB_Setup() -> USB_Vendor_Request()
// returns false on error and sets EXT_LastError.
// IMPORTANT: Read the comment for USB_Vendor_Request()
bool control_setup_request(USBD_SetupReqTypedef *req)
{
    // GetLastError always sends a valid response even if the extended protocol is not enabled or the host sends an invalid channel.
    if (req->bRequest == EXT_ReqGetLastError)
    {
        uint8_t last_err = EXT_LastError;
        USBD_CtlSendData(&last_err, 1);
        return true;
    }

    // To enable the extended commands the host must send as the first command:
    // GS_ReqSetDeviceMode with GS_ModeReset and EXT_DevFlagProtocolExt.
    if (req->bRequest >= EXT_ReqFIRST && !GLB_ProtoExt)
    {
        EXT_LastError = FBK_InvalidCommand;
        return false; // stall endpoint 0
    }

    // -------- handle wValue -----------

    int      channel    = 0;
    ePinID   pin_id     = 0; // invalid
    uint32_t flash_addr = 0; // invalid
    switch (req->bRequest)
    {
        // req->wValue is the pin ID
        case EXT_ReqGetPinStatus:
            pin_id = req->wValue;
            break;

        // req->wValue is the flash segment
        case EXT_ReqReadFlash:
        case EXT_ReqWriteFlash:
            flash_addr = system_get_flash_addr(req->wValue);
            if (flash_addr == 0) // invalid segment
            {
                EXT_LastError = FBK_ParamOutOfRange; // segment is occupied by firmware
                return false; // stall endpoint 0
            }
            break;

        // for per-device messages req->wValue is ignored (the Linux driver sets wValue = 1)
        case GS_ReqSetHostFormat:
        case GS_ReqGetDeviceVersion:
        case GS_ReqGetTimestamp:
        case EXT_ReqSetPinStatus:
        case EXT_ReqGetBoardInfo:
            // if the channel is valid, use it for flashing the correct LED, otherwise fix it.
            channel = MIN(req->wValue, CHANNEL_COUNT - 1);
            break;

        // for per-channel messages req->wValue defines the channel index which must be valid.
        default:
            channel = req->wValue;
            if (channel >= CHANNEL_COUNT)
            {
                EXT_LastError = FBK_InvalidParameter;
                return false; // stall endpoint 0
            }
            break;
    }

    // If the channel is closed the Rx LED indicates that a USB Setup command was received from the host.
    // If the channel is open   the Rx LED indicates that a CAN packet was received from CAN bus.
    if (!can_is_open(channel))
        led_flash_RX(channel); // Flash the Rx LED shortly for 15 ms

    EXT_LastError = FBK_Success; // reset error from the last command

    // ------- OUT: Host -> Device (error checking in next function) --------

    if ((req->bRequestType & USB_REQ_DIRECTION_MASK) == USB_REQ_DIRECTION_OUT)
    {
        uint16_t min_len;

        switch (req->bRequest)
        {
            case GS_ReqSetHostFormat:
                min_len = sizeof(uint32_t);
                break;
            case GS_ReqIdentify:
                min_len = sizeof(uint32_t); // the application sends a 32 bit "mode", but the value is ignored here
                break;
            case GS_ReqSetBitTiming:
            case GS_ReqSetBitTimingFD:
                min_len = sizeof(kBitTiming);
                break;
            case GS_ReqSetDeviceMode:
                min_len = sizeof(kDeviceMode);
                break;
            case GS_ReqSetTermination:
                min_len = sizeof(uint32_t);
                break;
            case EXT_ReqSetFilter:
                min_len = sizeof(kFilter);
                break;
            case EXT_ReqSetBusLoadReport:
                min_len = sizeof(uint8_t);
                break;
            case EXT_ReqSetPinStatus:
                min_len = sizeof(kPinStatus);
                break;
            case EXT_ReqWriteFlash:
                if (req->wLength > MAX_FLASH_DATA_LEN)
                {
                    EXT_LastError = FBK_ParamOutOfRange;
                    return false; // stall endpoint 0
                }
                min_len = req->wLength;
                break;
            default:
                EXT_LastError = FBK_InvalidCommand;
                return false; // stall endpoint 0
        }

        if (req->wLength < min_len)
        {
            // host has sent incomplete OUT data
            EXT_LastError = FBK_InvalidParameter;
            return false; // stall endpoint 0
        }

        // provide the buffer ep0_buf in which the OUT data from the host is passed to control_setup_OUT_data()
        last_setup = *req;
        USBD_CtlPrepareRx(ep0_buf, req->wLength);
        return true;
    }
    else  // -------- IN: Device -> Host (error checking here) --------
    {
        uint16_t    value16;
        uint32_t    value32;
        kErrorState err_state = {0};
        void*       src;
        uint16_t    len;

        switch (req->bRequest)
        {
            case GS_ReqGetCapabilities:   // channel ignored, but must be valid
                src = &GS_CapabilityClassic;
                len = sizeof(kCapabilityClassic);
                break;
            case GS_ReqGetCapabilitiesFD: // channel ignored, but must be valid
                src = &GS_CapabilityFD;
                len = sizeof(kCapabilityFD);
                break;
            case GS_ReqGetDeviceVersion:
                src = &GS_DeviceVersion;
                len = sizeof(kDeviceVersion);
                break;
            case GS_ReqGetTimestamp:
                // Bugfix: The legacy firmware used a timestamp created only when a USB SOF packet was received.
                // This is totally stupid, because the timestamp has a precision of 1 µs, but SOF packets are received once every millisecond.
                value32 = system_get_timestamp();
                src = &value32;
                len = sizeof(uint32_t);
                break;
            case GS_ReqGetErrorState:
            {
                if (can_is_open(channel))
                {
                    FDCAN_ProtocolStatusTypeDef status;
                    FDCAN_ErrorCountersTypeDef  counters;
                    HAL_FDCAN_GetProtocolStatus(can_get_handle(channel), &status);
                    HAL_FDCAN_GetErrorCounters (can_get_handle(channel), &counters);

                    err_state.rx_err = counters.RxErrorCnt;
                    err_state.tx_err = counters.TxErrorCnt;
                    if (status.Warning)      err_state.state = GS_ErrorWarning;
                    if (status.ErrorPassive) err_state.state = GS_ErrorPassive;
                    if (status.BusOff)       err_state.state = GS_BusOff;
                }
                else err_state.state = GS_Stopped;

                src = &err_state;
                len = sizeof(err_state);
                break;
            }
            case GS_ReqGetTermination:
            {
                bool bEnabled;
                if (!can_get_termination(channel, &bEnabled))
                {
                    EXT_LastError = FBK_UnsupportedFeature;
                    return false; // the board cannot switch on/off the termination resistor
                }
                value32 = bEnabled ? GS_TerminationON : GS_TerminationOFF;
                src = &value32;
                len = sizeof(uint32_t);
                break;
            }
            case EXT_ReqGetBoardInfo:
                src = &EXT_BoardInfo;
                len = sizeof(kBoardInfo);
                break;
            case EXT_ReqGetPinStatus:
                // ePinID must be transmitted in wValue
                // Normally wValue transmits the channel index, but processor pins do not depend on channels.
                switch (pin_id)
                {
                    case PINID_BOOT0: // currently the only implemented pin (PINST_High is irrelevant here)
                    {
                        eOptionStatus status = system_is_option_enabled(OPT_BOOT0_Enable);
                        if (status == Option_Unavailable)
                        {
                            EXT_LastError = FBK_UnsupportedFeature;
                            return false;
                        }
                        value16 = (status == Option_Active) ? PINST_Enabled : 0;
                        break;
                    }
                    default:
                        EXT_LastError = FBK_InvalidParameter;
                        return false;
                }
                src = &value16;
                len = sizeof(uint16_t);
                break;

            case EXT_ReqReadFlash:
                // The first 2 bytes of the flash segment contain the length of the data
                src = (void*)(flash_addr + 2);
                len = ((uint16_t*)flash_addr)[0];

                if (len == 0xFFFF) len = 0; // erased segment
                len = MIN(len, MAX_FLASH_DATA_LEN);
                break;

            default:
                EXT_LastError = FBK_InvalidCommand;
                return false; // stall endpoint 0
        }

        // If the host passes a buffer that is too small for the entire response, this is not an error.
        // All USB devices return a partial response in this case.
        // If the host passes a buffer that is bigger than the response, only the response size is sent.
        len = MIN(len, req->wLength);

        // return the requested IN data to the host
        USBD_CtlSendData((uint8_t*)src, len);
        return true;
    }
}

// Second Stage: The OUT data of a SETUP vendor request from the host has been received in the Endpoint 0 buffer.
// See "USB Tutorial.chm" in subfolder "Documentation"
// This function is called from ISR handler -> HAL_PCD_DataOutStageCallback -> USBD_LL_DataOutStage() -> USB_EP0_RxReady()
// IMPORTANT:
// The HAL does not allow to stall endpoint 0 in this stage anymore.
// If the host has sent invalid data for BitTiming or for a Filter we have no way to inform the host about this error.
// Calling  USBD_CtlError() in this stage will not stall the endpoint. This is EXTREMLY stupid.
// So the ONLY way to transmit errors of SETUP requests to the host is with the extended protocol and command EXT_ReqGetLastError.
// The host must call EXT_ReqGetLastError after each SETUP request to check for errors!
// See folder Samples, this is very easy.
void control_setup_OUT_data()
{
    uint8_t channel = last_setup.wValue; // wValue has already been checked to be valid.

    switch (last_setup.bRequest)
    {
        case GS_ReqSetHostFormat:
        {
            // The firmware of the original USB2CAN by Geschwister Schneider exchanges all data in host byte order.
            // The application sends the value 0xbeef indicating the desired byte order.
            // The widely used open source CandleLight does not support this and uses always little endian byte order.
            // return an error if the host requests big endian.
            uint32_t* format = (uint32_t*)ep0_buf;
            if (*format != 0xbeef)
                EXT_LastError = FBK_UnsupportedFeature;
            return;
        }
        case GS_ReqSetBitTiming:   // set CAN classic and CAN FD nominal baudrate + samplepoint
        case GS_ReqSetBitTimingFD: // set CAN FD data baudrate + samplepoint
        {
            bool set_data = (last_setup.bRequest == GS_ReqSetBitTimingFD);
            kBitTiming* timing = (kBitTiming*)ep0_buf;
            EXT_LastError = can_set_bit_timing(channel, set_data, timing->brp, timing->prop + timing->seg1, timing->seg2, timing->sjw);
            return;
        }
        case GS_ReqSetDeviceMode:
        {
            // ------------------------- 1.) Error Checking --------------------------------

            kDeviceMode* dev_Mode = (kDeviceMode*)ep0_buf;
            if (dev_Mode->mode != GS_ModeStart && dev_Mode->mode != GS_ModeReset)
            {
                EXT_LastError = FBK_InvalidParameter;
                return;
            }
            if (dev_Mode->mode == GS_ModeStart)
            {
                if (can_is_open(channel))
                {
                    EXT_LastError = FBK_AdapterMustBeClosed;
                    return;
                }
                // The flag GS_DevFlagCAN_FD is superfluous for this command.
                // CAN FD is enabled automatically as soon as a data bitrate has been set with GS_ReqSetBitTimingFD.
                if ((dev_Mode->flags & GS_DevFlagCAN_FD) > 0 && !can_using_FD(channel))
                {
                    EXT_LastError = FBK_BaudrateNotSet; // CAN FD data bitrate not set --> CAN FD not possible
                    return;
                }
            }

            // ------------------------- 2.) Set Flags -------------------------------------

            // GLB_ProtoExt must be a global variable for all channels.
            // See comment for variable GLB_ProtoExt in buffer.c
            if (!can_is_any_open())
                GLB_ProtoExt = false;

            if (dev_Mode->flags & EXT_DevFlagProtocolExt) GLB_ProtoExt = true;

            // ----------------

            GLB_UserFlags[channel] = USR_CandleDefault; // reset channel flags to their default
            if (dev_Mode->flags & GS_DevFlagOneShot)   GLB_UserFlags[channel] &= ~USR_Retransmit;
            if (dev_Mode->flags & GS_DevFlagTimestamp) GLB_UserFlags[channel] |=  USR_Timestamp;

            if (GLB_ProtoExt)
            {
                if (dev_Mode->flags & EXT_DevFlagSendUsbBlobs) GLB_UserFlags[channel] |= USR_SendBlobs;

                // When the extended protocol is enabled, also debug messages and error reports are enabled by default.
                for (int C=0; C<CHANNEL_COUNT; C++)
                {
                    GLB_UserFlags[C] |= USR_DebugReport;
                }
            }

            // ------------------------- 3.) Start / Reset ----------------------------------

            if (dev_Mode->mode == GS_ModeStart)
            {
                uint32_t open_mode = FDCAN_MODE_NORMAL;
                if ((dev_Mode->flags & GS_DevFlagListenOnly) > 0)
                {
                    open_mode = FDCAN_MODE_BUS_MONITORING; // Do not send ACK to the CAN bus

                    if ((dev_Mode->flags & GS_DevFlagLoopback) > 0)
                        open_mode = FDCAN_MODE_INTERNAL_LOOPBACK; // Do not send neither ACK nor packets to the CAN bus, Loopback Tx -> Rx
                }
                else
                {
                    if ((dev_Mode->flags & GS_DevFlagLoopback) > 0)
                        open_mode = FDCAN_MODE_EXTERNAL_LOOPBACK; // Send packets to CAN bus and Loopback Tx -> Rx
                }
                EXT_LastError = can_open(channel, open_mode);
                return;
            }
            if (dev_Mode->mode == GS_ModeReset)
            {
                can_close(channel); // no error if already closed
                return;
            }
        }
        case GS_ReqIdentify:
        {
            uint32_t* mode = (uint32_t*)ep0_buf; // 1 = blink, 0 = stop
            led_blink_identify(channel, *mode); // blink Rx + Tx LEDs alternatingly
            return;
        }
        case GS_ReqSetTermination:
        {
            uint32_t* termination = (uint32_t*)ep0_buf; // eTermination
            if (!can_set_termination(channel, *termination == GS_TerminationON))
                EXT_LastError = FBK_UnsupportedFeature;
            return;
        }
        case EXT_ReqSetFilter:
        {
            kFilter* filter = (kFilter*)ep0_buf;
            switch (filter->Operation)
            {
                case FIL_HostClear:
                    EXT_LastError = can_clear_host_filters(channel);
                    return;
                case FIL_HostPass_11:
                    EXT_LastError = can_add_host_filter(channel, false, filter->Filter, filter->Mask);
                    return;
                case FIL_HostPass_29:
                    EXT_LastError = can_add_host_filter(channel, true,  filter->Filter, filter->Mask);
                    return;
                // ---------------------
                case FIL_BridgeClear:
                    EXT_LastError = can_set_bridge_filter(channel, filter->DestChannel, filter->Index, false, false, false, filter->Filter, filter->Mask);
                    return;
                case FIL_BridgePass_11:
                    EXT_LastError = can_set_bridge_filter(channel, filter->DestChannel, filter->Index, true,  false, false, filter->Filter, filter->Mask);
                    return;
                case FIL_BridgePass_29:
                    EXT_LastError = can_set_bridge_filter(channel, filter->DestChannel, filter->Index, true,  true,  false, filter->Filter, filter->Mask);
                    return;
                case FIL_BridgeBlock_11:
                    EXT_LastError = can_set_bridge_filter(channel, filter->DestChannel, filter->Index, true,  false, true,  filter->Filter, filter->Mask);
                    return;
                case FIL_BridgeBlock_29:
                    EXT_LastError = can_set_bridge_filter(channel, filter->DestChannel, filter->Index, true,  true,  true,  filter->Filter, filter->Mask);
                    return;
                default:
                    EXT_LastError = FBK_InvalidParameter;
                    return;
            }
        }
        case EXT_ReqSetBusLoadReport:
        {
            uint8_t interval = ep0_buf[0];
            EXT_LastError = can_enable_busload(channel, interval); // interval in 100 ms steps
            return;
        }
        case EXT_ReqSetPinStatus:
        {
            kPinStatus* pin_status = (kPinStatus*)ep0_buf;

            // Enabling the pin needs not to be implemented here.
            // The pin is automatically enabled when entering DFU mode in dfu_switch_to_bootloader()
            if (pin_status->PinID == PINID_BOOT0 && pin_status->Operation == PINOP_Disable)
            {
                EXT_LastError = system_set_option_bytes(OPT_BOOT0_Disable);
                return;
            }
            EXT_LastError = FBK_InvalidParameter;
            return;
        }
        case EXT_ReqWriteFlash:
        {
            EXT_LastError = system_write_flash(last_setup.wValue, ep0_buf, last_setup.wLength);
            return;
        }
    }
}

// ========================= Reports ===========================

// This function is called approx 100 times in one millisecond from can_process()
// if the error state has changed, report it every 100 ms
// if the error state did not change, report the same state only every 3000 ms.
void control_report_errors(uint8_t channel, uint32_t tick_now)
{
    if (!error_is_report_due(channel, tick_now))
        return;
    
    buf_store_error(channel);
}

void control_report_busload(uint8_t channel, uint8_t busload_percent)
{
    kBusloadExt packet;
    packet.header.size     = sizeof(kBusloadExt);
    packet.header.msg_type = MSG_Busload;
    packet.bus_load        = busload_percent;

    buf_store_host_packet(channel, &packet, packet.header.size);
}

// Send a debug message. Maximum length is 78 characters.
// The message may contain "\n" for multi-line output.
// To make sure that you see all debug output the first command that you execute on each channel
// should be GS_ReqSetDeviceMode with GS_ModeReset and EXT_DevFlagProtocolExt.
// This closes the device if still open and enables debug output.
// If the device has a legacy firmware it will ignore any flags that are passed with GS_ModeReset.
// Only the new CANable 2.5 firmware allows to set flags when closing the device.
void control_send_debug_mesg(uint8_t channel, const char* message)
{
    // USR_DebugReport is only set if GLB_ProtoExt == true
    if ((GLB_UserFlags[channel] & USR_DebugReport) == 0)
        return;

    int len = strlen(message);
    if (len > sizeof(kHostFrameUnion) - sizeof(kStringExt))
    {
        message = "*** Dbg msg too long"; // 20 chars
        len = 20;
    }
    
    kHostFrameUnion k_HostFrame; // size = 80 byte
    kStringExt* packet    = &k_HostFrame.String;
    packet->header.size     = sizeof(kStringExt) + len;
    packet->header.msg_type = MSG_String;
    memcpy(packet->ascii_msg, message, len);

    buf_store_host_packet(channel, packet, packet->header.size);
}
