/*
    The MIT License
    Copyright (c) 2025 ElmueSoft / Nakanishi Kiyomaro / Normadotcom
    Modified by the CAN Bench contributors (2026): as modified, this file is licensed under the
    AGPL-3.0-or-later with an additional permission for ST's USB library (see LICENSES.md).
    https://netcult.ch/elmue/CANable Firmware Update
*/

#pragma once

#include "usb_class.h"

extern USBD_CDC_ItfTypeDef USBD_InterfaceCallbacks;

uint8_t CDC_Transmit_FS(uint8_t* Buf, uint16_t Len);


