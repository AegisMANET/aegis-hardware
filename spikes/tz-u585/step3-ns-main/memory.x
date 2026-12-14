/* B-U585I-IOT02A, TZEN=1, non-secure image (see ../secure/secure.ld and README):
 * code: flash bank 2, non-secure alias, SECWM2 none secure -> all 1 MB NS;
 *       the secure image sets VTOR_NS = 0x08100000.
 * data: SRAM3, made non-secure by the secure image via GTZC MPCBB3 (512 KB). */
MEMORY
{
  FLASH : ORIGIN = 0x08100000, LENGTH = 1024K
  RAM   : ORIGIN = 0x20040000, LENGTH = 512K
}
