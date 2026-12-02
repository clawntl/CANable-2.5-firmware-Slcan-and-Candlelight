// SPDX-License-Identifier: AGPL-3.0-or-later
// Slcan: USB descriptors of the virtual COM port (CDC ACM). The class itself is TinyUSB's.

#pragma once

#include "usb_device.h"

#define USBD_INTERFACES_COUNT       2    // CDC control + CDC data
#define CDC_DATA_FS_MAX_PACKET_SIZE 64   // Endpoint IN & OUT packet size (full speed)
