/*
    The MIT License
    Implemenatation of USB GS Class (Geschwister Schneider)
    Copyright (c) 2025 ElmueSoft / Hubert Denkmair
    Modified by the CAN Bench contributors (2026): as modified, this file is licensed under the
    AGPL-3.0-or-later with an additional permission for ST's USB library (see LICENSES.md).
    https://netcult.ch/elmue/CANable Firmware Update
*/

#pragma once

#include "buffer.h"

void control_init();
void control_report_errors(uint8_t channel, uint32_t tick_now);
void control_report_busload(uint8_t channel, uint8_t busload_percent);
void control_send_debug_mesg(uint8_t channel, const char* message);
bool control_setup_request (USBD_SetupReqTypedef *req);
void control_setup_OUT_data();

