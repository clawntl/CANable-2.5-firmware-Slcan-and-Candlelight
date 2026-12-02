// SPDX-License-Identifier: AGPL-3.0-or-later
// USB device layer shared by Slcan and Candlelight, on top of TinyUSB: start-up, interrupts,
// suspend state, and the strings every device has (language, manufacturer, product, serial number).

#include "usb_device.h"
#include "can.h"
#include "tusb.h"
#include "profile.h"

static volatile bool usb_suspended = false;

bool usb_init()
{
#if defined(PWR_CR2_USV)
    // STM32G0: the USB transceiver's supply must be declared valid before the peripheral is used.
    HAL_PWREx_EnableVddUSB();
#endif
    // The 48 MHz USB clock (HSI48, trimmed by the CRS from USB start-of-frame) is set up in system_init().
    __HAL_RCC_USB_CLK_ENABLE();

    // TinyUSB enables the USB interrupts itself; keep them below SysTick, as before.
#if defined(STM32G4xx)
    HAL_NVIC_SetPriority(USB_LP_IRQn, 2, 0);
    HAL_NVIC_SetPriority(USB_HP_IRQn, 2, 0);
#else
    HAL_NVIC_SetPriority(USB_UCPD1_2_IRQn, 2, 0);
#endif

    tusb_rhport_init_t dev_init = { .role = TUSB_ROLE_DEVICE, .speed = TUSB_SPEED_FULL };
    return tusb_init(0, &dev_init);
}

void usb_task()
{
    // tud_task() locks its event queue (USB interrupts off and on again) even when it is empty; this
    // runs in every pass of the main loop, so first check without a lock whether anything is waiting.
    if (tud_task_event_ready())
    {
        uint32_t t0 = prof_now();
        tud_task();
        prof_add(PROF_USB_TASK, t0);
    }
}

bool usb_is_suspended()
{
    return usb_suspended;
}

// ---- TinyUSB callbacks (from tud_task(), main loop)

// The computer went to sleep or the cable was unplugged: close the CAN channels, as the
// adapter must not keep sending on the bus without a host.
void tud_suspend_cb(bool remote_wakeup_en)
{
    (void)remote_wakeup_en;
    usb_suspended = true;
    can_close_all();
}

void tud_resume_cb()
{
    usb_suspended = false;
}

// A bus reset or a new configuration also ends a suspend.
void tud_mount_cb()
{
    usb_suspended = false;
}

// ---- Interrupts

// STM32G4: low priority (control, bulk, interrupt, reset, suspend, wake-up, SOF) and high priority
// (isochronous, unused) interrupts. STM32G0: one interrupt shared with UCPD.
static void usb_irq()
{
    uint32_t t0 = prof_now();
    tud_int_handler(0);
    usb_class_after_irq();
    prof_add(PROF_USB_IRQ, t0);
}
void USB_LP_IRQHandler()       { usb_irq(); }
void USB_HP_IRQHandler()       { usb_irq(); }
void USB_UCPD1_2_IRQHandler()  { usb_irq(); }

// Candlelight starts its next transfers here (Candlelight/usb_class.c); nothing to do for Slcan.
__attribute__((weak)) void usb_class_after_irq() {}

// ---- Strings

// The serial number is derived from the processor's 96 bit unique ID: (word 0 + word 2) and word 1
// as hex. The STM32 bootloader uses the same derivation for its serial number (first 12 digits), so
// a host can recognise the adapter in DFU mode. Candlelight appends the interface count, so that
// Windows installs drivers anew when a firmware with another channel count is flashed.
void usb_get_serial_number(char serial_no[20])
{
    uint32_t uid0 = *(uint32_t*)(UID_BASE);
    uint32_t uid1 = *(uint32_t*)(UID_BASE + 4);
    uint32_t uid2 = *(uint32_t*)(UID_BASE + 8);

#if defined(Candlelight)
    sprintf(serial_no, "%08lX%08lX%u", uid0 + uid2, uid1, usb_class_interface_count());
#else
    sprintf(serial_no, "%08lX%08lX",   uid0 + uid2, uid1);
#endif
}

// Returns a string descriptor (UTF-16) for the host. TinyUSB sends it from this buffer.
uint16_t const* tud_descriptor_string_cb(uint8_t index, uint16_t langid)
{
    (void)langid;
    static uint16_t desc[64];
    char serial_no[20];
    const char* text;

    switch (index)
    {
        case USBD_IDX_LANGID_STR:
            desc[0] = (USB_DESC_TYPE_STRING << 8) | 4;
            desc[1] = 0x0409; // English (United States)
            return desc;
        case USBD_IDX_MFC_STR:
            text = ADAPTER_MAKER;
            break;
        case USBD_IDX_PRODUCT_STR:
            text = USBD_PRODUCT_STRING;
            break;
        case USBD_IDX_SERIAL_STR:
            usb_get_serial_number(serial_no);
            text = serial_no;
            break;
        default:
            text = usb_class_string(index);
            if (text == NULL)
                return NULL; // unknown index: TinyUSB stalls the request
            break;
    }

    uint8_t count = 0;
    while (text[count] != 0 && count < 63)
    {
        desc[1 + count] = (uint8_t)text[count];
        count++;
    }
    desc[0] = (USB_DESC_TYPE_STRING << 8) | (2 * count + 2); // bLength, bDescriptorType
    return desc;
}
