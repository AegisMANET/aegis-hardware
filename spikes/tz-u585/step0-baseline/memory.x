/* STM32U585AII6Q, TZEN=0: 2 MB flash (2 banks), non-secure aliases.
 * RAM is SRAM1 only (192 KB). SRAM2/SRAM3 follow it contiguously, but on the
 * U5A5 the same full-span layout put the stack in a block that was not clocked
 * out of reset and the first push faulted before any log output
 * (../tz-u5a5/README.md); SRAM1 is always on. */
MEMORY
{
  FLASH : ORIGIN = 0x08000000, LENGTH = 2048K
  RAM   : ORIGIN = 0x20000000, LENGTH = 192K
}
