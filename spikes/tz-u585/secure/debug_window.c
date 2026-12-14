/*
 * aegis TZ spike: debug window at the very start of the secure boot.
 *
 * The startup code (cmsis_device_u5) does `ldr sp, =_estack; bl SystemInit`.
 * The Makefile links with --wrap=SystemInit, so that call lands here first:
 * busy-wait ~2 s at the 4 MHz reset clock (MSIS, 0 wait states) before any
 * SAU/IDAU, GTZC or NS jump happens, so a debugger can always attach after
 * a reset. Nothing here touches PA13/PA14, DBGMCU or low-power modes.
 */
#include <stdint.h>

void __real_SystemInit(void);

void __wrap_SystemInit(void)
{
    /* ~4 cycles per iteration at 4 MHz: 2,000,000 iterations ~= 2 s. */
    for (uint32_t i = 2000000U; i != 0U; i--) {
        __asm volatile ("nop");
    }
    __real_SystemInit();
}
