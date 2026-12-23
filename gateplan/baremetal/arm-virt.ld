/* armv7a virt (cortex-a7): RAM at 0x4000_0000 on `qemu-system-arm -M virt`.
 * Declared for the compilation and, when the console of this board is validated,
 * for the runtime row; until then the target keeps the honest state the protocol
 * gives it.
 */
MEMORY
{
  RAM (rwx) : ORIGIN = 0x40000000, LENGTH = 256M
}

ENTRY(_start)

SECTIONS
{
  .text : { *(.text .text.*) *(.rodata .rodata.*) . = ALIGN(4); } > RAM
  .data : { . = ALIGN(4); *(.data .data.*) . = ALIGN(4); } > RAM
  .bss (NOLOAD) : { . = ALIGN(4); *(.bss .bss.*) *(COMMON) . = ALIGN(4); } > RAM
  /DISCARD/ : { *(.comment) *(.ARM.attributes) }
}
