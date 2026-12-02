// SPDX-License-Identifier: AGPL-3.0-or-later
// Slcan: data to and from the virtual COM port (TinyUSB CDC).

#pragma once

#include "usb_class.h"

// Hands data for the host to USB. Returns how many bytes were taken (all of them when no host is
// connected: the data is dropped, as a serial port without a listener would).
uint32_t usb_cdc_write(const uint8_t* buf, uint32_t len);

// True when everything handed to USB has been sent to the host.
bool usb_cdc_tx_idle();

// Reads up to len bytes that the host has sent. Returns the count (0 if there is nothing).
uint32_t usb_cdc_read(uint8_t* buf, uint32_t len);
