/* loongarch64 on QEMU -M virt.
   RAM runs from 0x0, but 0x0-0x00100000 holds the firmware boot_info block,
   so the payload is linked at 0x00200000 where the virt firmware jumps. */
OUTPUT_ARCH(loongarch)
ENTRY(_start)
MEMORY {
  RAM : ORIGIN = 0x00200000, LENGTH = 0x07e00000
}
_estack = ORIGIN(RAM) + LENGTH(RAM);
SECTIONS {
  . = 0x00200000;
  .text : { *(.text._start) *(.text .text.*) *(.rodata .rodata.*) } > RAM
  .data : { *(.data .data.*) } > RAM
  .bss : { *(.bss .bss.*) *(COMMON) } > RAM
  /DISCARD/ : { *(.note*) *(.comment*) }
}
