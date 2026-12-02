/*
    The MIT License
    Copyright (c) 2025 ElmueSoft / Nakanishi Kiyomaro / Normadotcom
    Modified by the CAN Bench contributors (2026): as modified, this file is licensed under the
    AGPL-3.0-or-later (see LICENSES.md).
    https://netcult.ch/elmue/CANable Firmware Update
*/

#include "usb_class.h"
#include "buffer.h"
#include "error.h"
#include "control.h"
#include "system.h"
#include "utils.h"

// ----- Globals
extern eUserFlags GLB_UserFlags[CHANNEL_COUNT];

// ----- Member
cdc_tx_buf   buf_cdc_tx = {0};
can_tx_buf   buf_can_tx[CHANNEL_COUNT] = {0};
char         slcan_str[SLCAN_MTU];
uint8_t      slcan_str_index = 0;

// ----- Private Methods
int32_t buf_frame_to_ascii(uint8_t *buf, bool b_TX, FDCAN_RxHeaderTypeDef* rx_header, uint8_t* frame_data);

void buf_init()
{
    buf_cdc_tx.head = 1;
}

void buf_clear_fifos(uint8_t channel, bool clear_can, bool clear_host)
{
    can_tx_buf* txbuf = &buf_can_tx[channel];
    
    txbuf->tail = txbuf->head;
    txbuf->send = txbuf->head;
    txbuf->full = false;
}

// This function is called approx 100 times in one millisecond from the main loop
void buf_process(uint8_t channel, uint32_t tick_now)
{
    // A packet of characters from the host (received in the USB interrupt; when all packet buffers
    // are full the host waits, so nothing is lost)
    uint32_t rx_len = 0;
    const uint8_t* rx_data = usb_cdc_rx_packet(&rx_len);
    if (rx_data != NULL)
    {
        // Fill up slcan_str until a carriage return is found, then parse the command.
        // STM32G0 (slow): only one command per pass. A packet can hold several, and the CAN FIFOs must be
        // emptied in between. The faster STM32G4 takes the whole packet.
        uint32_t i = 0;
        while (i < rx_len)
	    {
            uint8_t chr = rx_data[i++];
            if (chr == '\r')
            {
                control_parse_command(slcan_str, slcan_str_index);
                slcan_str_index = 0;
#if defined(STM32G0xx)
                break;
#endif
            }
            else
            {
                // Check for overflow of buffer
                if (slcan_str_index >= SLCAN_MTU)
                {
                    error_assert(channel, APP_UsbInOverflow, false);
                    slcan_str_index = 0;
                }
                slcan_str[slcan_str_index++] = chr;
            }
        }
        usb_cdc_rx_done(i); // the rest of the packet stays for the next pass
    }

    // Process CDC transmit buffer
    uint32_t new_head = (buf_cdc_tx.head + 1) % BUF_CDC_TX_NUM_BUFS;
    if (new_head != buf_cdc_tx.tail)
    {
        if (0 < buf_cdc_tx.msglen[buf_cdc_tx.head])
        {
            buf_cdc_tx.head = new_head;
            buf_cdc_tx.msglen[new_head] = 0;
        }
    }
    
    // Hand the oldest full buffer to USB once the previous data has been sent: meanwhile new data
    // collects in the head buffer, so USB carries few large transfers instead of many small ones
    // (at full bus load that leaves the main loop time to empty the CAN receive FIFO).
    uint32_t new_tail = (buf_cdc_tx.tail + 1) % BUF_CDC_TX_NUM_BUFS;
    // USB reads the buffer while it is sent: it becomes the new tail, which is never written.
    if (new_tail != buf_cdc_tx.head && usb_cdc_tx_idle())
    {
        usb_cdc_write((uint8_t*)buf_cdc_tx.data[new_tail], buf_cdc_tx.msglen[new_tail]);
        buf_cdc_tx.tail = new_tail;
    }
    
    // ------ Process can transmit buffer
    
    can_tx_buf* txbuf = &buf_can_tx[channel];
    while ((txbuf->send != txbuf->head || txbuf->full) && can_is_tx_fifo_free(channel))
    {
        // Transmit can frame
        can_send_packet(channel, &txbuf->header[txbuf->send], txbuf->data[txbuf->send]);
        
        // At this point the Tx packet is in the CAN Tx FIFO, but it has not yet been transmitted to CAN bus.

        txbuf->send = (txbuf->send + 1) % BUF_CAN_TXQUEUE_LEN;
        txbuf->tail = (txbuf->tail + 1) % BUF_CAN_TXQUEUE_LEN;
        txbuf->full = false;
    }
    
    // report buffer full always --> Rx + Tx LED are permanently ON
    if (txbuf->full)
        error_assert(channel, APP_CanTxOverflow, false);
}

// Enqueue data for transmission over USB CDC to host 
void buf_enqueue_cdc(uint8_t channel, char* buf, uint16_t len)
{
    if (BUF_CDC_TX_BUF_SIZE - len < buf_cdc_tx.msglen[buf_cdc_tx.head] + 1) // +1 for channel identidier
    {
        error_assert(channel, APP_UsbInOverflow, false); // The data does not fit in the buffer
        return;
    }

    char* cdc_data = &buf_cdc_tx.data[buf_cdc_tx.head][buf_cdc_tx.msglen[buf_cdc_tx.head]];

#if CHANNEL_COUNT > 1
    if (channel > 0)
    {
        // store channel identidier character        
        cdc_data[0] = (channel > 1) ? '$' : '&';
        cdc_data ++;
        buf_cdc_tx.msglen[buf_cdc_tx.head] ++;
    }
#endif

    // copy data
    memcpy(cdc_data, buf, len);
    buf_cdc_tx.msglen[buf_cdc_tx.head] += len;
}

// ================================= To CAN ======================================

// Enqueue a Tx packet to be sent to CAN bus
eFeedback buf_store_tx_packet(uint8_t channel, FDCAN_TxHeaderTypeDef* tx_header, uint8_t* tx_data)
{
    eFeedback e_Feedback = can_is_tx_allowed(channel);
    if (e_Feedback != FBK_Success)
        return e_Feedback; // not open, silent mode, bus OFF
    
    can_tx_buf* txbuf = &buf_can_tx[channel];
    if (txbuf->full)
    {
        error_assert(channel, APP_CanTxOverflow, false);
        return FBK_TxBufferFull;
    }
    
    memcpy(&txbuf->header[txbuf->head], tx_header, sizeof(FDCAN_TxHeaderTypeDef));
    memcpy( txbuf->data  [txbuf->head], tx_data,   CAN_MAX_DATALEN);
    
    // Increment the head pointer
    txbuf->head = (txbuf->head + 1) % BUF_CAN_TXQUEUE_LEN;
    if (txbuf->head == txbuf->tail) 
        txbuf->full = true;
    
    return FBK_Success;
}

// ================================== To Host ======================================

// a RX packet has been received from CAN bus or a Tx Packet has been successfully sent to CAN bus
// rx_data is a 64 byte buffer with the received / sent data bytes
void buf_store_rx_packet(uint8_t channel, FDCAN_RxHeaderTypeDef* rx_header, uint8_t* rx_data)
{
    char buf[SLCAN_MTU];
    if (rx_header->FDFormat == FDCAN_CLASSIC_CAN)
    {
        if (rx_header->RxFrameType == FDCAN_REMOTE_FRAME) buf[0] = 'r'; // 'R' for 29 bit (remote frame)
        else                                              buf[0] = 't'; // 'T' for 29 bit (FDCAN_DATA_FRAME)
    }
    else // CAN FD (remote frames do not exist in CAN FD)
    {
        if (rx_header->BitRateSwitch == FDCAN_BRS_ON)     buf[0] = 'b'; // Frame with BRS enabled  'B' for 29 bit
        else                                              buf[0] = 'd'; // Frame with BRS disabled 'D' for 29 bit
    }

    uint8_t id_len = 3;    
    if (rx_header->IdType == FDCAN_EXTENDED_ID)
    {
        id_len = 8;        
        buf[0] -= 32; // make uppercase for 29 bit ID
    }
    
    // Add identifier 
    uint32_t ident = rx_header->Identifier;    
    for (uint8_t j = id_len; j > 0; j--)
    {
        buf[j] = utils_nibble_to_ascii(ident & 0xF);
        ident >>= 4;
    }
    uint8_t pos = 1 + id_len;
    
    // Add DLC
    uint32_t dlc_code = rx_header->DataLength;
    buf[pos++]        = utils_nibble_to_ascii(dlc_code);

    // Add data bytes (not for remote frames)
    if (rx_header->RxFrameType != FDCAN_REMOTE_FRAME)
    {
        int8_t byte_count = utils_dlc_to_byte_count(dlc_code); // returns -1 if invalid
        for (uint8_t j = 0; j < byte_count; j++)
        {
            buf[pos++] = utils_nibble_to_ascii(rx_data[j] >> 4);
            buf[pos++] = utils_nibble_to_ascii(rx_data[j] & 0x0F);
        }
    }
    
    if (GLB_UserFlags[channel] & USR_ReportESI) // Append ESI Error Passive status if enabled by the user
    {
        if (rx_header->FDFormat            == FDCAN_FD_CAN &&
            rx_header->ErrorStateIndicator == FDCAN_ESI_PASSIVE)
            buf[pos++] = 'S';
    }   

    buf[pos++] = '\r';
    buf_enqueue_cdc(channel, buf, pos);
}

// Send the same message marker to the host that has been sent4 with the Tx packet
void buf_store_tx_echo(uint8_t channel, FDCAN_TxEventFifoTypeDef* tx_event)
{
    // called for every sent packet: sprintf() would take too long
    char buf[4] = { 'M', utils_nibble_to_ascii((tx_event->MessageMarker >> 4) & 0xF),
                         utils_nibble_to_ascii( tx_event->MessageMarker       & 0xF), '\r' };
    buf_enqueue_cdc(channel, buf, 4);
}
