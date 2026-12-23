/* microbit (nRF51822, Cortex-M0): 256 KiB of flash at 0x0000_0000 and
 * 16 KiB of SRAM at 0x2000_0000. The reset handler sets the stack at the top of
 * that SRAM, which is a board fact of the machine QEMU models for thumbv6m.
 * The old harness of this tree ran here with an exception log and no console;
 * this one reports through semihosting, so the console of the run is not the
 * only evidence.
 */
MEMORY
{
  FLASH (rx) : ORIGIN = 0x00000000, LENGTH = 256K
  RAM (rwx)  : ORIGIN = 0x20000000, LENGTH = 16K
}

ENTRY(_start)

SECTIONS
{
  .text : {
    KEEP(*(.vector_table))
    KEEP(*(.text.start))
    *(.text .text.*)
    *(.rodata .rodata.*)
    . = ALIGN(4);
  } > FLASH

  .data : {
    . = ALIGN(4);
    _sdata = .;
    *(.data .data.*)
    . = ALIGN(4);
    _edata = .;
  } > RAM AT > FLASH

  .bss (NOLOAD) : {
    . = ALIGN(4);
    _sbss = .;
    *(.bss .bss.*)
    *(COMMON)
    . = ALIGN(4);
    _ebss = .;
  } > RAM

  /DISCARD/ : { *(.comment) *(.ARM.attributes) }
}
