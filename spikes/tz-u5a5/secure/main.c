/*
 * aegis TZ spike, step 2: minimal secure image for the NUCLEO-U5A5ZJ-Q (TZEN=1).
 *
 * Written for this spike against the CMSIS device headers only (Apache-2.0);
 * ST's TrustZoneEnabled template (SLA0044) was used as a reference for the
 * memory split and option bytes, not copied.
 *
 * Boot: Reset_Handler -> SystemInit() (SAU/IDAU, NVIC ITNS, NS FPU access from
 * partition_stm32u5a5xx.h; RCC back to MSIS 4 MHz) -> main():
 *   - SRAM3 (0x200D0000, 832 KB) non-secure via GTZC MPCBB3;
 *   - GPIO pins the NS app drives released to non-secure;
 *   - GTZC illegal-access interrupts on, recorded in secure RAM;
 *   - SecureFault enabled;
 *   - jump to the NS image at 0x08200000 (bank 2, non-secure by SECWM2).
 * Clocks stay at the reset default so the NS Embassy RCC init is near a no-op.
 */
#include <arm_cmse.h>
#include "stm32u5xx.h"
#include "secure_nsc.h"

#define NS_VTOR 0x08200000UL

typedef void (*ns_entry_t)(void) __attribute__((cmse_nonsecure_call));

/* Last GTZC illegal-access flags, readable with a debugger (secure RAM). */
volatile uint32_t tzic_sr[4];
volatile uint32_t tzic_count;

static void release_pins(void)
{
    RCC->AHB2ENR1 |= RCC_AHB2ENR1_GPIOAEN | RCC_AHB2ENR1_GPIOBEN |
                     RCC_AHB2ENR1_GPIOCEN | RCC_AHB2ENR1_GPIOGEN;
    (void)RCC->AHB2ENR1;
    /* GPIO pins reset to secure (SECCFGR = all ones). Clear the NS app's pins. */
    GPIOA->SECCFGR &= ~((1UL << 9) | (1UL << 10)); /* USART1 TX/RX (ST-LINK VCP) */
    GPIOB->SECCFGR &= ~(1UL << 7);                 /* LD2 blue */
    GPIOC->SECCFGR &= ~((1UL << 7) | (1UL << 13)); /* LD1 green, B1 user button */
    GPIOG->SECCFGR &= ~(1UL << 2);                 /* LD3 red (VDDIO2) */
    /* GPIO clocks stay on; the NS side may re-enable them anyway. */
}

static void sram3_non_secure(void)
{
    RCC->AHB1ENR |= RCC_AHB1ENR_GTZC1EN;
    RCC->AHB2ENR1 |= RCC_AHB2ENR1_SRAM3EN;
    (void)RCC->AHB2ENR1;
    /* 52 registers x 32 blocks x 512 B = 832 KB: all of SRAM3 non-secure. */
    for (uint32_t i = 0; i < 52U; i++) {
        GTZC_MPCBB3->SECCFGR[i] = 0U;
    }
}

static void tzic_enable(void)
{
    GTZC_TZIC1->FCR1 = 0xFFFFFFFFU;
    GTZC_TZIC1->FCR2 = 0xFFFFFFFFU;
    GTZC_TZIC1->FCR3 = 0xFFFFFFFFU;
    GTZC_TZIC1->FCR4 = 0xFFFFFFFFU;
    GTZC_TZIC1->IER1 = 0xFFFFFFFFU;
    GTZC_TZIC1->IER2 = 0xFFFFFFFFU;
    GTZC_TZIC1->IER3 = 0xFFFFFFFFU;
    GTZC_TZIC1->IER4 = 0xFFFFFFFFU;
    NVIC_SetPriority(GTZC_IRQn, 0);
    NVIC_EnableIRQ(GTZC_IRQn);
}

void GTZC_IRQHandler(void)
{
    tzic_sr[0] = GTZC_TZIC1->SR1;
    tzic_sr[1] = GTZC_TZIC1->SR2;
    tzic_sr[2] = GTZC_TZIC1->SR3;
    tzic_sr[3] = GTZC_TZIC1->SR4;
    tzic_count++;
    GTZC_TZIC1->FCR1 = tzic_sr[0];
    GTZC_TZIC1->FCR2 = tzic_sr[1];
    GTZC_TZIC1->FCR3 = tzic_sr[2];
    GTZC_TZIC1->FCR4 = tzic_sr[3];
}

void SecureFault_Handler(void) { __BKPT(1); for (;;) {} }
void HardFault_Handler(void)   { __BKPT(2); for (;;) {} }

int main(void)
{
    sram3_non_secure();
    release_pins();
    tzic_enable();
    SCB->SHCSR |= SCB_SHCSR_SECUREFAULTENA_Msk;

    SCB_NS->VTOR = NS_VTOR;
    __TZ_set_MSP_NS(*(volatile uint32_t *)NS_VTOR);
    ns_entry_t ns_reset = (ns_entry_t)cmse_nsfptr_create(*(volatile uint32_t *)(NS_VTOR + 4U));
    ns_reset();

    for (;;) {}
}
