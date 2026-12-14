/* TF-M v2.3.1 non-secure layout for stm/b_u585i_iot02a (BL2 on, 2 images).
 * Derived from platform/ext/target/stm/b_u585i_iot02a/partition/{flash_layout.h,region_defs.h}:
 *   NS partition offset = FLASH_AREA_0_OFFSET (0x60000) + FLASH_S_PARTITION_SIZE (0x80000) = 0xE0000
 *   NS_CODE_START = 0x08000000 + 0xE0000 + BL2_HEADER_SIZE (0x400)          = 0x080E0400
 *   NS_CODE_SIZE  = FLASH_NS_PARTITION_SIZE (0x100000) - 0x400 - BL2_TRAILER_SIZE (0x2000) = 0xFDC00
 *   NS_DATA_START = 0x20000000, NS_DATA_SIZE = NS_TOTAL_RAM_SIZE            = 0x20000 (128 KB of SRAM1)
 * If TF-M is bumped, re-check with: tfm/check-ns-layout.sh
 * NS_CODE_START is 1 KB aligned, which VTOR_NS needs for the U585's 157-entry vector table. */
MEMORY
{
  FLASH : ORIGIN = 0x080E0400, LENGTH = 0xFDC00
  RAM   : ORIGIN = 0x20000000, LENGTH = 0x20000
}
