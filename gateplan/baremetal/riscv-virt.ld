/* riscv32/riscv64 virt, `-bios none`: QEMU loads the kernel ELF at
 * 0x8000_0000 and the ns16550-compatible UART the harness writes to sits at
 * 0x1000_0000 on this machine. No runtime firmware runs before `_start`.
 */
MEMORY
{
  RAM (rwx) : ORIGIN = 0x80000000, LENGTH = 256M
}

ENTRY(_start)

SECTIONS
{
  .text : {
    KEEP(*(.text.start))
    *(.text .text.*)
    *(.rodata .rodata.*)
    . = ALIGN(8);
  } > RAM

  .data : {
    . = ALIGN(8);
    *(.data .data.*)
    . = ALIGN(8);
  } > RAM

  .bss (NOLOAD) : {
    . = ALIGN(8);
    *(.bss .bss.*)
    *(COMMON)
    . = ALIGN(8);
  } > RAM

  /* 64 KiB of stack, top symbol the naked entry sets the pointer to: the
   * emulator enters this image with the stack register unset. */
  .stack (NOLOAD) : {
    . = ALIGN(16);
    . += 64K;
    __stack_top = .;
  } > RAM

  /DISCARD/ : { *(.comment) *(.eh_frame) }
}
