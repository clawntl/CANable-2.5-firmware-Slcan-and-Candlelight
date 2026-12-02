// SPDX-License-Identifier: AGPL-3.0-or-later
// Slcan: USB descriptors of the virtual COM port (CDC ACM). Driver in usb_class.c, on TinyUSB.

#pragma once

#include "usb_device.h"

#define USBD_INTERFACES_COUNT       2    // CDC control + CDC data
#define CDC_DATA_FS_MAX_PACKET_SIZE 64   // Endpoint IN & OUT packet size (full speed)

// ---- Called from the main loop (buffer.c)
// Starts sending data to the host, only when usb_cdc_tx_idle(). The data is NOT copied: buf must stay
// unchanged until usb_cdc_tx_idle() is true again. Without a host the data is dropped.
void           usb_cdc_write(const uint8_t* buf, uint32_t len);
bool           usb_cdc_tx_idle();
// The oldest packet from the host, NULL if there is none. It stays valid until usb_cdc_rx_done().
const uint8_t* usb_cdc_rx_packet(uint32_t* len);
void           usb_cdc_rx_done(uint32_t count);
