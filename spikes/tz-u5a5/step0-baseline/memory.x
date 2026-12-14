/* STM32U5A5ZJT6Q, TZEN=0: 4 MB flash (2 banks), non-secure aliases.
 * RAM is SRAM1 only (768 KB). SRAM3/SRAM5 sit contiguously above it but SRAM5
 * is not clocked out of reset; with the stack at the top of SRAM5 the first
 * push faulted before any log output. */
MEMORY
{
  FLASH : ORIGIN = 0x08000000, LENGTH = 4096K
  RAM   : ORIGIN = 0x20000000, LENGTH = 768K
}
