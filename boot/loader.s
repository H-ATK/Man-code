# M2：32 位多引导加载器 → 建页表 → 开长模式 → 打印 L
# 打印 B 在 32 位，打印 L 在 64 位；"BL" 同时证明两段都执行了。

.section .multiboot, "a"
.align 4
.long 0x1BADB002          # magic
.long 0                   # flags
.long -(0x1BADB002)       # checksum

.section .text
.global _start32
.code32
_start32:
    cli
    movw $0x3F8, %dx
    movb $0x42, %al          # 'B' at 32-bit
    outb %al, %dx

    # ---- GDT：null / 32 代码 / 32 数据 / 64 代码 / 数据 ----
    lgdt gdt_ptr

    # ---- 页表：恒等映射前 1GiB，PD 用 2MiB 页 ----
    movl $pdpt, %eax
    orl  $3, %eax
    movl %eax, pml4          # PML4[0] -> PDPT

    movl $pd, %eax
    orl  $3, %eax
    movl %eax, pdpt          # PDPT[0] -> PD

    movl $pd, %edi
    movl $0x83, %eax         # P | RW | PS(2MiB)
    xorl %ecx, %ecx
1:
    movl %eax, (%edi)
    addl $0x200000, %eax
    addl $8, %edi
    incl %ecx
    cmpl $512, %ecx
    jb   1b

    # ---- CR3 / CR4.PAE / EFER.LME / CR0.PG ----
    movl $pml4, %eax
    movl %eax, %cr3

    movl %cr4, %eax
    orl  $0x20, %eax         # PAE
    movl %eax, %cr4

    movl $0xC0000080, %ecx
    rdmsr
    orl  $0x100, %eax        # LME
    wrmsr

    movl %cr0, %eax
    orl  $0x80000000, %eax   # PG
    movl %eax, %cr0

    ljmp $0x18, $long_mode   # 到 64 位代码段

.code64
long_mode:
    movw $0x20, %ax
    movw %ax, %ds
    movw %ax, %es
    movw %ax, %ss
    movw %ax, %fs
    movw %ax, %gs

    movq $stack_top, %rsp

    movw $0x3F8, %dx
    movb $0x4C, %al          # 'L' at 64-bit
    outb %al, %dx
2:
    jmp 2b

.section .data
.align 8
gdt:
    .quad 0x0000000000000000   # 0x00 null
    .quad 0x00CF9A000000FFFF   # 0x08 32 位代码
    .quad 0x00CF92000000FFFF   # 0x10 32 位数据
    .quad 0x00AF9A000000FFFF   # 0x18 64 位代码
    .quad 0x00CF92000000FFFF   # 0x20 数据
gdt_end:
gdt_ptr:
    .word gdt_end - gdt - 1
    .long gdt

.section .bss
.align 4096
pml4:  .skip 4096
pdpt:  .skip 4096
pd:    .skip 4096
.align 16
stack: .skip 16384
stack_top: