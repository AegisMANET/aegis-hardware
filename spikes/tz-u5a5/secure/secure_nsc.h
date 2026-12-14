/* aegis TZ spike: functions the secure image exports to non-secure code (NSC veneers). */
#ifndef SECURE_NSC_H
#define SECURE_NSC_H
#include <stdint.h>

/* Secure image version, 0xMMmmpppp. */
uint32_t SECURE_GetVersion(void);
/* Returns x + 1, counting calls in secure RAM: a veneer smoke test. */
uint32_t SECURE_Ping(uint32_t x);

#endif
