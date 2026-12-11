# L5c：用户态与驱动隔离（设计 + L5c-1 完成记录）

> 规划 §0.5 / `docs/l5/driver-sdk-design.md` §2 里 L5c 的验收是两句话：
> **「用户态 UART 驱动」** 和 **「驱动崩溃可重启」**。
> 这两条都要先有「用户态」，所以 L5c 先拆成三步做。

## 1. 三步切分

| 步骤 | 内容 | 验收 |
|---|---|---|
| **L5c-1** ✅ | 进 ring3：自建 GDT + TSS + 页表 U 位 + `iretq`；DPL3 的系统调用门；特权指令被拦 | QEMU 实跑：帧里 CS==0x2B、`cpl=3`、`outb` 触发 #GP |
| **L5c-2a** ✅ | **带错误码的异常能正常返回** + 用户态崩溃后**内核继续跑** | #GP 之后串口出现 `K`（回到 ring0 继续点），QEMU 不复位 |
| **L5c-2b** ⬜ | 页权限细分、独立用户镜像、用户栈单独一页、页分配器 | 用户态只能碰自己那几页 |
| **L5c-3** ⬜ | 用户态 UART 驱动 + 驱动重启 | 规划原文那两条 |

**为什么先做 L5c-1**：没有「真的在 ring3」这个事实，后面谈隔离是空话。
而 ring3 需要三件事同时成立（GDT 用户段、TSS.RSP0、页表 U 位），缺一个就是三重故障，
所以这一段必须单独验收。

**为什么接着做 L5c-2a**：异常桩如果不能返回，那所有用户态错误都只能"停机"，
谈不上"杀掉进程、内核继续"。而带错误码的向量（#DF/#GP/#PF…）帧布局不一样，
桩要专门处理——这是 `#[interrupt]` 的 ABI 细节，必须用测试锁住。

## 2. 为什么必须自建 GDT

加载器的 GDT 只有 5 项（null / 32 位代码 / 32 位数据 / 64 位代码 / 数据，见 `boot/loader.s`），
**没有 DPL3 的段**。ring3 的 CS/SS 必须在 GDT 里有 DPL3 的描述符。

关键技巧：**新 GDT 的前 5 项与加载器逐字节一致**，所以 `lgdt` 之后 **CS/SS 不需要重载**
（当前 CS=0x18、SS=0x20 在新表里仍然有效）。然后在后面追加：

| 选择子 | 内容 |
|---|---|
| 0x28 | 用户 64 位代码 `0x00AFFA000000FFFF`（DPL3） |
| 0x30 | 用户数据 `0x00AFF2000000FFFF`（DPL3） |
| 0x38 | TSS（16 字节描述符：limit=0x67、type=0x9、present） |

`ltr $0x38` 装 TSS。**TSS 里 RSP0 在偏移 4（不是 8 对齐）**，必须按字节写。

## 3. 页表：U/S 位要三级都开

加载器的页表是「恒等映射前 1GiB、PD 用 2MiB 页」，标志位 `0x83` =
`P|RW|PS`，**没有 U/S**。CPL3 访问时，硬件要求**每一级**的 U 位都为 1，
否则第一次取指就是 #PF。

L5c-1 的做法（在 Man 里直接改页表）：

```man
let pml4 = cr3 & ~0xFFF          // PML4[0] | U
let pdpt = *(pml4 + 0) & ~0xFFF   // PDPT[0] | U
let pd   = *(pdpt + 0) & ~0xFFF   // PD[1]  | U   ← 0x200000..0x400000（内核镜像）
```

然后重写 CR3 刷 TLB。

**这是妥协，必须说清楚**：把内核所在的那 2MiB 整页标成 U=1，等于 ring3
可以读写整个内核镜像。L5c-1 只验证「能进/能回、特权检查生效」，
**不是真隔离**。真隔离需要：

- 独立的用户镜像（不在内核页里）；
- 页分配器 + 每页权限；
- 用户栈单独一页、内核栈只在 TSS.RSP0。

这些是 L5c-2。

## 4. 进 ring3 与 syscall 门

从 ring0 返回到 CPL3 的 `iretq` 要**弹 5 个 qword**（多了 RSP/SS）：

```man
asm!("pushq $0; pushq $1; pushq $2; pushq $3; pushq $4; iretq",
     in(reg) ss, in(reg) sp, in(reg) flags, in(reg) cs, in(reg) rip)
```

顺序是 SS、RSP、RFLAGS、CS、RIP（RIP 最后压、最先弹）。
`flags` 用 `0x2`（IF=0）——这个内核没配 PIC/APIC，开中断没好处。

系统调用用 `int 0x80`，门 flags 用 `0xEE`（P | DPL3 | 中断门）。
**DPL3 是重点**：DPL0 的门从 ring3 调用会触发 #GP，那 syscall 一步都走不了。

handler 拿到的帧是 5 项（RIP/CS/RFLAGS/RSP/SS），所以内核里定义：

```man
struct Frame5 { rip: u64, cs: u64, rflags: u64, rsp: u64, ss: u64 }
```

`#[interrupt(128)] fn syscall(frame: *const Frame5)` —— 桩已经把帧指针放在第一个参数里
（L5b-4 的 ABI）。

## 5. 踩到的两个坑

**① `asm!` 在块尾被当成右值 → 输出静默丢失**

```man
fn addr(which: usize) usize {
    let mut p: usize = 0
    if which == 0 {
        asm!("leaq l.foo(%rip), $0", out(reg) p)   // ← 这是 if 分支的"尾表达式"
    }
    return p
}
```

块尾表达式走的是"值"的路径，于是被降成 `_4 = asm!(...)`。
而 `Rvalue::Asm` 的 codegen 只发 `call void asm "leaq ..., $0", ""()`：
**没有输出约束、`$0` 悬空**，`p` 永远拿不到地址，到 llvm-as 才炸成
`invalid operand in inline asm`。

修法（和 `while` 尾部调用那个 P0 是同一族）：
- 降级侧：**所有"值被丢弃"的位置（语句、块尾、循环体尾、unsafe 块尾）统一走
  `lower_tail_or_stmt`**，`asm!` 一律按 `Statement::Asm` 发；
- codegen 侧：`Rvalue::Asm` 也走 `emit_stmt`，不再丢操作数。

回归测试：`asm_with_output_in_a_block_tail_keeps_its_output_operand`。

**② 普通函数的符号名带 `l.` 前缀**

`asm!("leaq user_main(%rip), ...")` 链接期报 `undefined symbol: user_main`——
codegen 给 Man 函数发的符号是 `l.<name>`（`define void @l.user_main`），
只有 `#[interrupt]` 生成的桩是 `<name>_isr`（无前缀）。

所以取普通函数地址要写 `leaq l.user_main(%rip)`。这条和 `<fn>_isr` 一样是
**codegen 契约**，写错在汇编/链接期报错（不是静默错值）。

## 6. 实测（QEMU x86_64）

```text
串口：BLG U3 CS= 000000000000002B SS= 0000000000000033 RIP=00000000002014A2
      P
QEMU -d int：
  v=80 e=0000 i=1 cpl=3 IP=002b:00000000002014a0   ← syscall 来自 CPL3
  v=0d e=0000 i=0 cpl=3 IP=002b:00000000002014b7   ← ring3 的 outb 被 #GP 拦下
```

`BLG` = 加载器 + 自建 GDT（`sgdt` 回读 limit==71）；
`U3` = 帧里 CS==0x2B（用户代码段 | RPL3）；
`P` = 特权指令被拦。进程没自己退出 → 没有三重故障。

## 6. L5c-2a：带错误码的异常与"杀掉用户态"

### 6.1 错误码向量：帧布局不一样

Intel SDM 规定这些向量 CPU 会**多压一个错误码**（在 RIP 之前）：
`#DF(8) #TS(10) #NP(11) #SS(12) #GP(13) #PF(14) #AC(17) #CP(21) #VC(29) #SX(30)`。

所以桩必须做两件事（`emit.rs` 的 `has_error_code`）：

| | 无错误码（如 #DE=0） | 有错误码（如 #GP=13） |
|---|---|---|
| 传给 handler 的帧指针 | `leaq 80(%rbp)` | `leaq 88(%rbp)`（跳过错误码，仍以 RIP 打头） |
| 返回前 | 弹 10 个寄存器直接 `iretq` | 弹 10 个寄存器 + `addq $8, %rsp` 再 `iretq` |

漏掉 `addq $8` 的后果：`iretq` 会把错误码当成 RIP 弹进栈里 → 返回地址错位，
轻则跳飞，重则三重故障。

### 6.2 杀掉用户态而不是停机

handler 拿到的帧是 `*mut Frame5`（`cpl3→cpl0` 是 5 项）。"杀进程"就是**改帧**：

```man
(*frame).rip = kill_point     // ring0 里的继续点
(*frame).cs  = 0x18           // 回内核代码段
(*frame).rflags = 0x2
(*frame).rsp = KSTACK_TOP     // 用内核栈
(*frame).ss  = 0x20
```

handler 正常返回 → 桩 `iretq` → **回到 ring0 的 `kill_point`**，内核继续跑。
真内核里这里是"销毁进程 + 调度下一个"；现在只有一个进程，所以回到继续点。

### 6.3 实测

```text
串口：BLGU3 CS= 000000000000002B SS= 0000000000000033 RIP=00000000002015F2
      P RIP=0000000000201607
      K
QEMU：v=80 … cpl=3            ← syscall
      v=0d … cpl=3 IP=…201607 ← ring3 的 outb
```

有三个独立证据说明这条链是真的：
1. `#GP` 打印的 `RIP=0x201607` 与 QEMU 日志里的故障 IP **逐字节相同** → 帧偏移跳对了；
2. `K` 出现在最后 → 内核在用户态崩溃后**确实继续执行**了；
3. 进程没自己退出 → 没有三重故障。

## 7. L5c-2b：按 4KiB 页隔离 + 重启用户任务

### 7.1 为什么不能整页放行

L5c-1 为了先跑通，把内核那 **2MiB** 整页标成 U=1。后果：ring3 能读写整个内核镜像——
"隔离"是假的。2MiB 页（`PS=1`）无法细分，所以必须先换成 4KiB 页表。

### 7.2 做法

```
PD[1]（0x200000..0x400000, PS=1, 0x83）
   ↓ 换成
PT（4096 字节，512 × 8）：恒等映射那 2MiB，**默认 supervisor**
   ↓ 只给两页置 U
用户代码页（含 user_main） + 用户栈页（USTACK，4096 对齐、整页）
```

页表本身是 `.bss` 里的 `#[repr(align(4096))] static mut PT: [u8; 4096]`。
铺表 → 置两页 U → `PD[1] = PT | P|RW|U`（PD 这级的 U 只允许"走进去"，具体放行由页表项决定）
→ 重写 CR3 刷 TLB。

**为什么这样是精确的**：ring3 能取指（代码页 U=1）、能压栈（栈页 U=1），
但读 IDT/GDT/TSS/数据页都是 supervisor → #PF。

### 7.3 ring3 代码要裸

第一轮和第二轮要干不同的事，参数（模式、内核页地址）得传进去。但 ring3 不是被 `call`
进去的，是 `iretq` 跳进去的——寄存器/栈是我们自己摆的。所以用户入口写成 `#[naked]`：

```man
#[naked]
fn user_main() {
    asm!("movq (%rsp), %rbx; movq 8(%rsp), %rax; int $$0x80; cmpq $$1, %rax; \
          jne 2f; movw $$0x3F8, %dx; movb $$0x21, %al; outb %al, %dx; \
          2: movb (%rbx), %al; 1: jmp 1b")
}
```

- `(%rsp)` = 内核页地址，`8(%rsp)` = 模式（内核在 `launch_user` 里放好）；
- 模式 1 → `outb`（特权指令，必须 #GP）；模式 2 → 读内核页（必须 #PF）；
- `#[naked]` 是必须的：编译器生成的序言会往栈上写、还会打乱寄存器。

### 7.4 重启

`user_killed` 打印 `K`，`ROUND += 1`，`ROUND < 2` 就再 `launch_user(ROUND+1)`。
这就是"驱动崩溃可重启"的骨架：**崩了 → 收尸 → 拉起下一个**。
（现在没有进程表/调度器，只有一个任务和一个计数器。）

### 7.5 实测

```text
串口：BLG IDT=0000000000213000
      U3 CS= …002B SS= …0033 RIP=…     ← 第 1 轮 syscall
      P RIP=0000000000202117            ← outb → #GP
      K
      U3 CS= …002B SS= …0033 RIP=…     ← 第 2 轮（重启）
      F PF=0000000000213000 RIP=…       ← 读 IDT 页 → #PF
      K
QEMU：v=80 … cpl=3
      v=0d … cpl=3 IP=…202117
      v=80 … cpl=3                      ← 第二轮 syscall：真的重新跑起来了
      v=0e e=0005 cpl=3 CR2=0000000000213000
```

`e=0005` = `P|U`：#PF 的原因是"**用户态碰了 present 的 supervisor 页**"，
而 `CR2` 与开头打印的 `IDT` **逐字节相同** → 用户读的正是内核那页。

### 7.6 现在的边界（别当成"完整隔离"）

| 边界 | 说明 |
|---|---|
| 用户代码和内核代码在**同一个地址空间** | 没有独立进程镜像；只是页权限不同 |
| 用户代码页仍是内核 `.text` 的一页 | ring3 可以 *执行* 那页里的其它函数（读不到数据，但能跳进去） |
| 页表是静态数组，不是分配器 | 只能映射这一处；真进程要 page-frame allocator |
| 没有进程表 | `ROUND` 是个计数器，不是调度 |

这些是"真正的进程"要补的，**不在 L5c-3 的验收里**（L5c-3 要的是用户态 UART 驱动 + 重启）。

## 8. L5c-1/2a/2b 不含什么

| 不含 | 原因 / 留给谁 |
|---|---|
| 页权限细分、独立用户镜像、页分配器 | **L5c-2b**：现在把内核那 2MiB 整页标成 U=1，ring3 可读写内核 |
| 真正的"进程"概念（多进程/调度） | L5c-3 之后；现在只有一个用户态，崩溃就回内核继续点 |
| 用户态驱动、驱动重启 | L5c-3 |
| 时钟中断 / APIC | 规划里异常够用；硬件中断另说 |
| `int 0x80` 的参数传递约定（syscall ABI） | L5c-3 做驱动时再定（现在只验证通路） |
