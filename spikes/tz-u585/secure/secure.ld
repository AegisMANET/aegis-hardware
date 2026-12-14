/* aegis TZ spike: secure image layout for STM32U585AI (B-U585I-IOT02A) with TZEN=1.
 * Secure flash: bank 1 (SECWM1 0..0x7F, 128 x 8 KB), secure alias 0x0C000000.
 *   code     0x0C000000 .. 0x0C0FDFFF
 *   NSC      0x0C0FE000 .. 0x0C0FFFFF (8 KB, veneers; the IDAU marks the secure
 *            alias region NSC, as in ST's template)
 * Secure RAM: first 64 KB of SRAM1, secure alias 0x30000000 (MPCBB1 secure by default).
 * Non-secure: bank 2 0x08100000 (code), SRAM3 0x20040000 512 KB (data). */
MEMORY
{
  FLASH (rx)  : ORIGIN = 0x0C000000, LENGTH = 0xFE000
  NSC   (rx)  : ORIGIN = 0x0C0FE000, LENGTH = 0x2000
  RAM   (rwx) : ORIGIN = 0x30000000, LENGTH = 64K
}

ENTRY(Reset_Handler)
_estack = ORIGIN(RAM) + LENGTH(RAM);
_Min_Heap_Size = 0x0;
_Min_Stack_Size = 0x800;

SECTIONS
{
  .isr_vector : { . = ALIGN(4); KEEP(*(.isr_vector)) . = ALIGN(4); } > FLASH

  .text :
  {
    . = ALIGN(4);
    *(.text) *(.text*) *(.glue_7) *(.glue_7t) *(.eh_frame)
    KEEP (*(.init)) KEEP (*(.fini))
    . = ALIGN(4);
    _etext = .;
  } > FLASH

  .rodata : { . = ALIGN(4); *(.rodata) *(.rodata*) . = ALIGN(4); } > FLASH
  .ARM.extab : { *(.ARM.extab* .gnu.linkonce.armextab.*) } > FLASH
  .ARM : { __exidx_start = .; *(.ARM.exidx*) __exidx_end = .; } > FLASH
  .preinit_array : { PROVIDE_HIDDEN (__preinit_array_start = .); KEEP (*(.preinit_array*)) PROVIDE_HIDDEN (__preinit_array_end = .); } > FLASH
  .init_array : { PROVIDE_HIDDEN (__init_array_start = .); KEEP (*(SORT(.init_array.*))) KEEP (*(.init_array*)) PROVIDE_HIDDEN (__init_array_end = .); } > FLASH
  .fini_array : { PROVIDE_HIDDEN (__fini_array_start = .); KEEP (*(SORT(.fini_array.*))) KEEP (*(.fini_array*)) PROVIDE_HIDDEN (__fini_array_end = .); } > FLASH

  .gnu.sgstubs : { . = ALIGN(32); *(.gnu.sgstubs*) . = ALIGN(32); } > NSC

  _sidata = LOADADDR(.data);
  .data :
  {
    . = ALIGN(4);
    _sdata = .;
    *(.data) *(.data*) *(.RamFunc) *(.RamFunc*)
    . = ALIGN(4);
    _edata = .;
  } > RAM AT> FLASH

  .bss :
  {
    . = ALIGN(4);
    _sbss = .; __bss_start__ = _sbss;
    *(.bss) *(.bss*) *(COMMON)
    . = ALIGN(4);
    _ebss = .; __bss_end__ = _ebss;
  } > RAM

  ._user_heap_stack :
  {
    . = ALIGN(8);
    PROVIDE ( end = . ); PROVIDE ( _end = . );
    . = . + _Min_Heap_Size;
    . = . + _Min_Stack_Size;
    . = ALIGN(8);
  } > RAM

  /DISCARD/ : { libc.a ( * ) libm.a ( * ) libgcc.a ( * ) }
  .ARM.attributes 0 : { *(.ARM.attributes) }
}
