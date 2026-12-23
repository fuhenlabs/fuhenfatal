/* aarch64 virt, cortex-a53: QEMU maps RAM at 0x4000_0000 and `-kernel`
 * enters at the ELF entry point. The PL011 UART the harness writes to lives at
 * 0x0900_0000 on this machine, which is a board fact, not a portable address.
 */
MEMORY
{
  RAM (rwx) : ORIGIN = 0x40000000, LENGTH = 256M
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
