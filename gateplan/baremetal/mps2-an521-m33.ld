/* Bare-metal harness: QEMU `mps2-an521` (dual Cortex-M33, ARMv8-M Base/Mainline).
 *
 * Measured scheme: QEMU does not reset a bare image from the Cortex-M vector
 * table for this board, so the runner loads the ELF at address 0 and sets PC/SP
 * from its own `_start`/`_stack_top` symbols through the GDB stub. The vector
 * table stays first in flash, the image lives at 0x0, and the stack lives at
 * the top of the board RAM at 0x8000_0000.
 */
MEMORY
{
  FLASH (rx) : ORIGIN = 0x00000000, LENGTH = 4M
  RAM (rwx)  : ORIGIN = 0x80000000, LENGTH = 16M
}
_stack_top = ORIGIN(RAM) + LENGTH(RAM);
ENTRY(_start);
SECTIONS
{
  .vector_table ORIGIN(FLASH) : { KEEP(*(.vector_table)) } > FLASH
  .text : {
    KEEP(*(.text.start))
    *(.text .text.*)
    *(.rodata .rodata.*)
  } > FLASH
  .bss (NOLOAD) : {
    . = ALIGN(4);
    *(.bss .bss.*)
    *(COMMON)
    . = ALIGN(4);
  } > RAM
  ASSERT(SIZEOF(.bss) + 64K <= LENGTH(RAM), "bss plus stack must fit measured RAM")
  ASSERT(SIZEOF(.data) == 0, "no initialized statics: no startup code copies .data")
}
