/* NUCLEO-U5A5ZJ-Q, TZEN=1, non-secure image (see ../secure/secure.ld and README):
 * code: flash bank 2, non-secure alias, SECWM2 none secure -> all 2 MB NS;
 *       the secure image sets VTOR_NS = 0x08200000 (aligned for the 141+16 vectors).
 * data: SRAM3, made non-secure by the secure image via GTZC MPCBB3 (832 KB). */
MEMORY
{
  FLASH : ORIGIN = 0x08200000, LENGTH = 2048K
  RAM   : ORIGIN = 0x200D0000, LENGTH = 832K
}
