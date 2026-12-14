/* aegis TZ spike: non-secure callable entry points (placed in .gnu.sgstubs veneers). */
#include <arm_cmse.h>
#include "secure_nsc.h"

#ifdef STEP3
#define SECURE_VERSION 0x00010100UL
#else
#define SECURE_VERSION 0x00010000UL
#endif

extern volatile uint32_t secure_sysclk_hz;
static volatile uint32_t ping_count;

__attribute__((cmse_nonsecure_entry)) uint32_t SECURE_GetVersion(void)
{
    return SECURE_VERSION;
}

__attribute__((cmse_nonsecure_entry)) uint32_t SECURE_Ping(uint32_t x)
{
    ping_count++;
    return x + 1U;
}

__attribute__((cmse_nonsecure_entry)) uint32_t SECURE_SysclkHz(void)
{
    return secure_sysclk_hz;
}
