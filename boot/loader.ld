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
     **这个地址是唯一来源**：`lanc --boot-image` 解析这一行，用同一个数
     给内核写链接脚本。加载器是**跳**过去的，不是重定位，偏一个字节就跳飞。
     加载器自身文件约 9 KiB，离 2 MiB 还很远，不会重叠。 */
  . = 0x200000;
  .kernel : { *(.kernel) }
}
