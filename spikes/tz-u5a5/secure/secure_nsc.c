/* aegis TZ spike: non-secure callable entry points (placed in .gnu.sgstubs veneers). */
#include <arm_cmse.h>
#include "secure_nsc.h"

#define SECURE_VERSION 0x00010000UL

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
