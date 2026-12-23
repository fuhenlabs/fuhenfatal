/* Cortex-M boards QEMU models with flash at 0x0: microbit (M0), mps2-an385
 * (M3), mps2-an500 (M7) and mps2-an505 (M33). The vector table must sit at
 * address 0 because the core reads the initial SP and the reset PC from there
 * before any code runs; every fault vector parks in `hang` so a stray exception
 * cannot execute data and silently pass.
 *
 * Memory measured on this machine, not assumed: the SSRAM of these boards is
 * writable at 0x0000_0000 for an385/an500. an505 (M33) keeps its top region
 * non-writable in secure state, which is why that target is compiled here and
 * measured honestly in the register.
 */
MEMORY
{
  FLASH (rx) : ORIGIN = 0x00000000, LENGTH = 4M
  RAM (rwx)  : ORIGIN = 0x00000000, LENGTH = 4M
}

ENTRY(Reset)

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
