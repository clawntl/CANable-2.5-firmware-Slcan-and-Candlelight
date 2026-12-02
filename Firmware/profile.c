// SPDX-License-Identifier: AGPL-3.0-or-later
// Firmware profiling, see profile.h.

#include "profile.h"
#include "control.h"

#if PROF_ENABLED

static volatile uint32_t SlotCycles[PROF_SLOTS];
static volatile uint32_t SlotCalls [PROF_SLOTS];
static volatile uint32_t Counters  [PROF_COUNTERS];
static uint32_t          LoopCount   = 0;
static uint32_t          LoopMax     = 0; // longest pass of the main loop, cycles
static uint32_t          LoopLast    = 0;
static uint32_t          ReportStart = 0;

void prof_init()
{
    CoreDebug->DEMCR |= CoreDebug_DEMCR_TRCENA_Msk; // enable the trace unit, then its cycle counter
    DWT->CYCCNT       = 0;
    DWT->CTRL        |= DWT_CTRL_CYCCNTENA_Msk;
    LoopLast = ReportStart = prof_now();
}

void prof_loop()
{
    uint32_t now  = prof_now();
    uint32_t pass = now - LoopLast;
    LoopLast = now;
    LoopCount++;
    if (pass > LoopMax)
        LoopMax = pass;
}

void prof_add(eProfSlot slot, uint32_t start)
{
    uint32_t c = prof_now() - start;
    __disable_irq(); // also called from the USB interrupt
    SlotCycles[slot] += c;
    SlotCalls [slot] ++;
    __enable_irq();
}

void prof_count(eProfCounter counter)
{
    __disable_irq();
    Counters[counter]++;
    __enable_irq();
}

// tenths of a percent of the elapsed cycles
static uint32_t permille(uint32_t cycles, uint32_t total)
{
    return total ? (uint32_t)((uint64_t)cycles * 1000 / total) : 0;
}

// per second, from a count over the elapsed cycles
static uint32_t per_sec(uint32_t count, uint32_t total)
{
    return total ? (uint32_t)((uint64_t)count * SystemCoreClock / total) : 0;
}

void prof_report(uint8_t channel)
{
    uint32_t total = prof_now() - ReportStart;
    uint32_t cyc[PROF_SLOTS], calls[PROF_SLOTS], cnt[PROF_COUNTERS];
    __disable_irq();
    for (int i = 0; i < PROF_SLOTS;    i++) { cyc[i] = SlotCycles[i]; calls[i] = SlotCalls[i]; SlotCycles[i] = 0; SlotCalls[i] = 0; }
    for (int i = 0; i < PROF_COUNTERS; i++) { cnt[i] = Counters[i]; Counters[i] = 0; }
    __enable_irq();

    uint32_t mhz = SystemCoreClock / 1000000;
    char buf[80];
    // P1 loop=<passes/s> max=<longest pass, us> irq=<% of time>/<calls/s> task=<% of time>/<calls/s>
    snprintf(buf, sizeof(buf), "P1 loop=%lu max=%luus irq=%lu.%lu%%/%lu task=%lu.%lu%%/%lu",
             per_sec(LoopCount, total), LoopMax / mhz,
             permille(cyc[PROF_USB_IRQ],  total) / 10, permille(cyc[PROF_USB_IRQ],  total) % 10, per_sec(calls[PROF_USB_IRQ],  total),
             permille(cyc[PROF_USB_TASK], total) / 10, permille(cyc[PROF_USB_TASK], total) % 10, per_sec(calls[PROF_USB_TASK], total));
    control_send_debug_mesg(channel, buf);
    // P2 buf=<% of time> can=<% of time> out=<OUT transfers/s> in=<IN transfers/s>
    //    ib=<IN endpoint busy, per s> cf=<CAN Tx FIFO full, per s>
    snprintf(buf, sizeof(buf), "P2 buf=%lu.%lu%% can=%lu.%lu%% out=%lu in=%lu ib=%lu cf=%lu",
             permille(cyc[PROF_BUF], total) / 10, permille(cyc[PROF_BUF], total) % 10,
             permille(cyc[PROF_CAN], total) / 10, permille(cyc[PROF_CAN], total) % 10,
             per_sec(cnt[PROF_OUT_XFER], total), per_sec(cnt[PROF_IN_XFER], total),
             per_sec(cnt[PROF_IN_BUSY],  total), per_sec(cnt[PROF_CAN_FULL], total));
    control_send_debug_mesg(channel, buf);
    // P3 evin=<% of time>/<calls/s> evout=... rd=<% of time>/<calls/s> wr=...
    #define PCT_CALLS(s) permille(cyc[s], total) / 10, permille(cyc[s], total) % 10, per_sec(calls[s], total)
    snprintf(buf, sizeof(buf), "P3 evin=%lu.%lu%%/%lu evout=%lu.%lu%%/%lu rd=%lu.%lu%%/%lu wr=%lu.%lu%%/%lu",
             PCT_CALLS(PROF_EV_IN), PCT_CALLS(PROF_EV_OUT), PCT_CALLS(PROF_RD), PCT_CALLS(PROF_WR));
    control_send_debug_mesg(channel, buf);

    LoopCount   = 0;
    LoopMax     = 0;
    ReportStart = prof_now();
}

#endif
