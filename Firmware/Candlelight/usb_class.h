/*
    The MIT License
    Implemenatation of USB GS Class (Geschwister Schneider)
    Copyright (c) 2025 ElmueSoft / Hubert Denkmair
    Modified by the CAN Bench contributors (2026): as modified, this file is licensed under the
    AGPL-3.0-or-later with an additional permission for ST's USB library (see LICENSES.md).
    https://netcult.ch/elmue/CANable Firmware Update
*/

#pragma once

#include "usb_def.h"
#include "usb_core.h"

// IMPORTANT: All interface descriptors must have an ascending bInterfaceNumber: 0, 1, 2,...
// interface 0 = Candlelight 1
// interface 1 = DFU Firmware Update
// interface 2 = Candlelight 2
// interface 3 = Candlelight 3
#define CANDLE_INRERFACE_COUNT    CHANNEL_COUNT                // number of CAN channels
#define FIRMW_UPDATE_INTERFACE    1                            // interface 1 is always Firmware Update for backward compatibiliy
#define USBD_INTERFACES_COUNT    (CANDLE_INRERFACE_COUNT + 1)  // total count of USB interfaces

void               USBD_SendInDataToHost(uint8_t channel, uint8_t* buf, uint16_t len);
USBD_StatusTypeDef USBD_ConfigureEndpoints();
bool               USBD_SetupStageRequest();
uint8_t*           USBD_GetUserStringDescr(uint8_t index, uint16_t *length);

