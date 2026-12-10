/* M1：单段布局，入口在 1MiB（多引导规范要求） */
ENTRY(_start32)

SECTIONS
{
  . = 0x100000;
  .text : { *(.multiboot) *(.text) }
  .rodata : { *(.rodata .rodata.*) }
  .data : { *(.data .data.*) }
  .bss : { *(.bss .bss.*) *(COMMON) }
}