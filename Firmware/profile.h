// SPDX-License-Identifier: AGPL-3.0-or-later
// Firmware profiling: where the processor spends its time, and how often USB and CAN have to wait.
// While a channel is open with busload reports and debug messages enabled, each busload report is
// followed by debug messages "P1 ...", "P2 ...", "P3 ..." (see prof_report()). canable-hwtest records them.
//
// Uses the Cortex-M4 cycle counter (DWT), so it measures on STM32G4 boards only; on STM32G0
// (Cortex-M0+, no DWT) everything compiles to nothing.

#pragma once

#include "settings.h"

typedef enum
{
    PROF_USB_IRQ,   // time in the USB interrupt
    PROF_USB_TASK,  // time in the USB task of the main loop (TinyUSB: tud_task)
    PROF_BUF,       // time in buf_process()
    PROF_CAN,       // time in can_process()
    PROF_EV_IN,     // time in class callbacks for finished IN transfers (TinyUSB, inside tud_task)
    PROF_EV_OUT,    // time in class callbacks for finished OUT transfers (TinyUSB, inside tud_task)
    PROF_RD,        // time reading data from USB in buf_process() (Slcan)
    PROF_WR,        // time handing data to USB in buf_process() (Slcan)
    PROF_SLOTS
} eProfSlot;

typedef enum
{
    PROF_OUT_XFER,  // finished USB OUT transfers (host -> adapter)
    PROF_IN_XFER,   // started USB IN transfers (adapter -> host)
    PROF_IN_BUSY,   // the main loop had data for the host but the IN endpoint was still busy
    PROF_CAN_FULL,  // a frame for the bus was waiting but the CAN Tx FIFO was full
    PROF_COUNTERS
} eProfCounter;

#if defined(DWT)
    #define PROF_ENABLED 1
    static inline uint32_t prof_now() { return DWT->CYCCNT; }
    void prof_init();
    void prof_loop();                                  // at the start of every main loop pass
    void prof_add(eProfSlot slot, uint32_t start);     // add the cycles since start to a slot
    void prof_count(eProfCounter counter);
    void prof_report(uint8_t channel);                 // send the readings as debug messages, reset
#else
    #define PROF_ENABLED 0
    static inline uint32_t prof_now() { return 0; }
    static inline void prof_init() {}
    static inline void prof_loop() {}
    static inline void prof_add(eProfSlot slot, uint32_t start) { (void)slot; (void)start; }
    static inline void prof_count(eProfCounter counter) { (void)counter; }
    static inline void prof_report(uint8_t channel) { (void)channel; }
#endif
