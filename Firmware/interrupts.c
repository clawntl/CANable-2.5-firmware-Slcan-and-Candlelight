/*
    The MIT License
    Copyright (c) 2025 ElmueSoft / Nakanishi Kiyomaro / Normadotcom
    Modified by the CAN Bench contributors (2026): as modified, this file is licensed under the
    AGPL-3.0-or-later (see LICENSES.md).
    https://netcult.ch/elmue/CANable Firmware Update
*/

#include "settings.h"
#include "interrupts.h"
#include "can.h"
#include "led.h"


// Non maskable interrupt.
void NMI_Handler()
{
    while (1)
    {
    }
}

void HardFault_Handler()
{
    while (1)
    {
    }
}

void MemManage_Handler()
{
    while (1)
    {
    }
}

void BusFault_Handler()
{
    while (1)
    {
    }
}

void UsageFault_Handler()
{
    while (1)
    {
    }
}

// ---------------------------------------------------------------------

// System service call via SWI instruction.
void SVC_Handler()
{
}

void DebugMon_Handler()
{
}

// Pendable request for system service.
void PendSV_Handler()
{
}

// Handle SysTick interrupt
void SysTick_Handler()
{
    HAL_IncTick();
    HAL_SYSTICK_IRQHandler();
}

// ---------------------------------------------------------------------

// The USB interrupt handlers are in usb_device.c (TinyUSB).

// ---------------------------------------------------------------------

// Handle FDCAN interrupts for STM32G4xx
void FDCAN1_IT0_IRQHandler(void)
{
    // This calls HAL_FDCAN_TimestampWraparoundCallback()
    HAL_FDCAN_IRQHandler(can_get_handle(0));
}

// Handle FDCAN interrupts for STM32G0xx
void TIM16_FDCAN_IT0_IRQHandler(void)
{
    // This calls HAL_FDCAN_TimestampWraparoundCallback()
    HAL_FDCAN_IRQHandler(can_get_handle(0));
}

