/* M1：单段布局，入口在 1MiB（多引导规范要求） */
ENTRY(_start32)

SECTIONS
{
  . = 0x100000;
  .text : { *(.multiboot) *(.text) }
  .rodata : { *(.rodata .rodata.*) }
  .data : { *(.data .data.*) }
  .bss : { *(.bss .bss.*) *(COMMON) }

  /* M3：内嵌的 64 位 Man 内核（boot/loader.s 的 .incbin）。
     这个地址必须等于 lanc 的 `--image-base`：
     加载器是**跳**过去的，不是重定位，偏一个字节就跳飞。
     加载器自身约 20 KiB，离 2 MiB 还很远，不会重叠。 */
  . = 0x200000;
  .kernel : { *(.kernel) }
}
