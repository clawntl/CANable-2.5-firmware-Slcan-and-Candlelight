/*
    The MIT License
    Copyright (c) 2025 ElmueSoft / Nakanishi Kiyomaro / Normadotcom
    Modified by the CAN Bench contributors (2026): as modified, this file is licensed under the
    AGPL-3.0-or-later (see LICENSES.md).
    https://netcult.ch/elmue/CANable Firmware Update
*/

#include "settings.h"
#include "can.h"
#include "led.h"
#include "dfu.h"
#include "control.h"
#include "system.h"
#include "utils.h"
#include "buffer.h"
#include "usb_device.h"
#include "profile.h"

uint32_t tick_last   = 0;
bool     usb_suspend = false;
bool     blink_leds  = true;

int main(void)
{
    if (!system_init() || // init HAL and configure system clock
        !led_init()    || // turn ON Rx + Tx LED
        !usb_init())
    {
        // if System or USB initialization fails --> Rx + Tx LED are permanently ON
        while (true) {}
    }
  
    prof_init();
    buf_init();
    can_init();
    utils_init();
    control_init(); // AFTER utils_init()
      
    // This loop runs eternally approx 100 times in one millisecond (on STM32G431)
    uint8_t channel = 0;    
    while (true)
    {
        prof_loop();
        usb_task(); // USB events, control requests and finished transfers (TinyUSB)

        if (usb_is_suspended()) // computer is in sleep mode (USB off)
        {
            led_power_down(); // only the power LED is on
            usb_suspend = true;
            continue;
        }
        else if (usb_suspend)
        {
            usb_suspend = false;            
            blink_leds  = true;
        }

        // blink LED's after power-on and after wake-up from sleep mode
        if (blink_leds)
        {           
            blink_leds = false;
            led_blink_power_on(); // blink Rx + Tx LED's 8 times (blocking function)            
        }
        
        uint32_t tick_now = HAL_GetTick();        
        led_process    (channel, tick_now);
        uint32_t t0 = prof_now();
        buf_process    (channel, tick_now);
        prof_add(PROF_BUF, t0);
        t0 = prof_now();
        can_process    (channel, tick_now);
        prof_add(PROF_CAN, t0);
        usb_task(); // again after the CAN work: finished USB transfers wait at most half a pass
        
        if (tick_now - tick_last >= 100)
        {
            tick_last = tick_now;            
            can_timer_100ms();
            dfu_timer_100ms(tick_now);
        }
        
        // iterate through all channels if multi-channel board
        channel = (channel + 1) % CHANNEL_COUNT;
    }
}

