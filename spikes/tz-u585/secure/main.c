/*
 * aegis TZ spike: minimal secure image for the B-U585I-IOT02A (TZEN=1).
 * Port of ../../tz-u5a5/secure/main.c (NUCLEO-U5A5ZJ-Q, soaked 93 min clean).
 *
 * Written for this spike against the CMSIS device headers only (Apache-2.0);
 * ST's TrustZoneEnabled template (SLA0044) was used as a reference for the
 * memory split and option bytes, not copied.
 *
 * Boot: Reset_Handler -> SystemInit() (2 s debug window, then SAU/IDAU, NVIC
 * ITNS, NS FPU access from partition_stm32u585xx.h; RCC back to MSIS 4 MHz) ->
 * main():
 *   - STEP3 builds only: secure owns the system clock (MSIS 48 MHz, VOS range 1)
 *     and locks it with RCC_SECCFGR; the NS app must use the same RCC config;
 *   - SRAM3 (0x20040000, 512 KB) non-secure via GTZC MPCBB3;
 *   - GPIO pins the NS app drives released to non-secure;
 *   - GTZC illegal-access interrupts on, recorded in secure RAM;
 *   - SecureFault enabled;
 *   - jump to the NS image at 0x08100000 (bank 2, non-secure by SECWM2).
 * Never touches PA13/PA14 (SWD), DBGMCU or low-power modes.
 */
#include <arm_cmse.h>
#include "stm32u5xx.h"
#include "secure_nsc.h"

#define NS_VTOR 0x08100000UL

typedef void (*ns_entry_t)(void) __attribute__((cmse_nonsecure_call));

/* Last GTZC illegal-access flags, readable with a debugger (secure RAM). */
volatile uint32_t tzic_sr[4];
volatile uint32_t tzic_count;
/* System clock the secure side set up, reported to NS by SECURE_SysclkHz(). */
volatile uint32_t secure_sysclk_hz = 4000000UL;

#ifdef STEP3
/* MSIS range 0 = 48 MHz as SYSCLK. VOS range 1 first (reset is range 4, 25 MHz
 * max), then 1 flash wait state (range 1: 0 WS up to 32 MHz, 1 WS up to 64 MHz).
 * No PLL, no EPOD boost. Then the clock tree configuration becomes secure-only:
 * NS writes to these RCC bits are ignored (and flagged by TZIC). */
static void clocks_secure_owned(void)
{
    RCC->AHB3ENR |= RCC_AHB3ENR_PWREN;
    (void)RCC->AHB3ENR;
    PWR->VOSR = (PWR->VOSR & ~PWR_VOSR_VOS) | PWR_VOSR_VOS; /* VOS = 0b11: range 1 */
    while ((PWR->VOSR & PWR_VOSR_VOSRDY) == 0U) {}

    FLASH->ACR = (FLASH->ACR & ~FLASH_ACR_LATENCY) | FLASH_ACR_LATENCY_1WS;
    while ((FLASH->ACR & FLASH_ACR_LATENCY) != FLASH_ACR_LATENCY_1WS) {}

    /* SYSCLK is already MSIS (reset value); MSISRANGE may change while MSISRDY=1. */
    RCC->ICSCR1 = (RCC->ICSCR1 & ~RCC_ICSCR1_MSISRANGE) | RCC_ICSCR1_MSIRGSEL;
    while ((RCC->CR & RCC_CR_MSISRDY) == 0U) {}

    RCC->SECCFGR |= RCC_SECCFGR_MSISEC | RCC_SECCFGR_SYSCLKSEC |
                    RCC_SECCFGR_PRESCSEC | RCC_SECCFGR_PLL1SEC;
    SystemCoreClock = 48000000UL;
    secure_sysclk_hz = 48000000UL;
}
#endif

static void release_pins(void)
{
    RCC->AHB2ENR1 |= RCC_AHB2ENR1_GPIOAEN | RCC_AHB2ENR1_GPIOCEN | RCC_AHB2ENR1_GPIOEEN |
                     RCC_AHB2ENR1_GPIOFEN | RCC_AHB2ENR1_GPIOHEN | RCC_AHB2ENR1_GPIOIEN;
    (void)RCC->AHB2ENR1;
    /* GPIO pins reset to secure (SECCFGR = all ones). Clear the NS app's pins.
     * Pin map: UM2839 and the board BSP (b_u585i_iot02a.h, b_u585i_iot02a_ospi.h). */
    GPIOA->SECCFGR &= ~((1UL << 9) | (1UL << 10));   /* USART1 TX/RX (ST-LINK VCP) */
    GPIOC->SECCFGR &= ~(1UL << 13);                  /* B3 user button */
    GPIOH->SECCFGR &= ~((1UL << 6) | (1UL << 7));    /* LD6 red, LD7 green */
    /* MX25LM51245G octal NOR on OCTOSPIM port 2 (AF5): CLK PF4, DQS PF12,
     * NCS PI5, IO0..3 PF0..3, IO4..7 PH9..12. */
    GPIOF->SECCFGR &= ~(0xFUL | (1UL << 4) | (1UL << 12));
    GPIOH->SECCFGR &= ~(0xFUL << 9);
    GPIOI->SECCFGR &= ~(1UL << 5);
    /* Step 3 SPI1 loopback on the Arduino header: SCK PE13 (D13), MISO PE14
     * (D12), MOSI PE15 (D11). */
    GPIOE->SECCFGR &= ~(0x7UL << 13);
    /* GPIO clocks stay on; the NS side may re-enable them anyway. */
}

static void sram3_non_secure(void)
{
    RCC->AHB1ENR |= RCC_AHB1ENR_GTZC1EN;
    RCC->AHB2ENR1 |= RCC_AHB2ENR1_SRAM3EN;
    (void)RCC->AHB2ENR1;
    /* 32 registers x 32 blocks x 512 B = 512 KB: all of SRAM3 non-secure, and
     * unprivileged access allowed. PRIVCFGR resets to all ones (privileged only):
     * GPDMA channels are unprivileged by default, so their writes to SRAM3 were
     * silently dropped (step 3: DMA RX buffers stayed zero). */
    for (uint32_t i = 0; i < 32U; i++) {
        GTZC_MPCBB3->SECCFGR[i] = 0U;
        GTZC_MPCBB3->PRIVCFGR[i] = 0U;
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
#ifdef STEP3
    clocks_secure_owned();
#endif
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
