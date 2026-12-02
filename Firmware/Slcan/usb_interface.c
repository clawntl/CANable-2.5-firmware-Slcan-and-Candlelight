// SPDX-License-Identifier: AGPL-3.0-or-later
// Slcan: data to and from the virtual COM port (TinyUSB CDC). Called from the main loop.

#include "usb_interface.h"
#include "tusb.h"
#include "profile.h"

uint32_t usb_cdc_write(const uint8_t* buf, uint32_t len)
{
    if (!tud_mounted())
        return len; // no host: drop the data

    prof_count(PROF_IN_XFER); // here: data handed to USB
    uint32_t t0 = prof_now();
    uint32_t written = tud_cdc_write(buf, len);
    tud_cdc_write_flush();
    prof_add(PROF_WR, t0);
    return written;
}

bool usb_cdc_tx_idle()
{
    return !tud_mounted() || tud_cdc_write_available() >= CFG_TUD_CDC_TX_BUFSIZE;
}

uint32_t usb_cdc_read(uint8_t* buf, uint32_t len)
{
    if (!tud_cdc_available())
        return 0;
    prof_count(PROF_OUT_XFER); // here: data read from USB
    uint32_t t0 = prof_now();
    uint32_t n  = tud_cdc_read(buf, len);
    prof_add(PROF_RD, t0);
    return n;
}
