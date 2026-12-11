# x86_64 引导设计（L5b 前置）

> 规划 §0.5 L5b 已定 **x86_64 长模式**（`[u8; 4096]` IDT、16 字节门、`iretq`）。
> 但当前**没有任何 x86_64 镜像能启动**。这份文档解决「怎么启动」。

---

## 0. 事实（已实测，不是推测）

| 事实 | 证据 |
|---|---|
| 默认 `--freestanding` 产出 ELF64 | `readelf -h` → `ELF64 / X86-64` |
| QEMU `-kernel` 加载该镜像失败 | 退出码 1，串口零字节 |
| 加 multiboot2 头（magic `0xE85250D6`、checksum `0x17ADAF12`）仍失败 | 同上 |
| 能启动的只有 ELF32（`--target i386-unknown-none`） | 全部 QEMU 测试都显式指定它 |

**根因**：QEMU 的 multiboot 加载器只接受 **ELFCLASS32**。
`-kernel` 报的 `Cannot load x86-64 image, give a 32bit one` 就是这条。
而 multiboot(v1/v2) 协议本身也规定**入口是 32 位保护模式**。

**结论：64 位内核必须先由 32 位代码接手，再自己切长模式。**
多引导器只负责"把镜像放到 1MB 并跳到 32 位入口"。

---

## 1. 可选路径（都实测过可用性）

### 路径 A：32 位加载器 + 内嵌 64 位 blob（**推荐**）

```text
kernel64.elf  (ELF64, x86_64-unknown-none)
   ↓ objcopy -O binary
kernel64.bin  (纯二进制)
   ↓ 被 loader.s 的 .incbin 引用
loader.elf    (ELF32, 带 multiboot1 头) ← QEMU -kernel 能加载
   ↓
multiboot 跳到 32 位入口 → 建页表 → 开长模式 → jmp 到内嵌的 64 位内核
```

- **工具全都有**：clang / ld.lld / llvm-objcopy / QEMU，不需要 GRUB、不需要 OVMF。
- **风险低**：QEMU 加载 ELF32 是今天已验证的通路。
- **代价**：多一层构建步骤；两个链接脚本；`loader.s` 是手写汇编（约 80 行）。

### 路径 B：UEFI 应用（OVMF）

- QEMU 自带 `edk2-x86_64-code.fd`（已确认存在）。
- 需要 `--target x86_64-unknown-uefi` + **PE32+ 链接**（`lld-link`），
  lanc 目前没有 PE 输出通路，要新加一条后端路径 + FAT 镜像分层。
- **收益**：绕过 16/32 位遗留，天然 64 位。
- **代价**：新输出格式 + 镜像打包工具链，比 A 大。

### 路径 C：GRUB + ISO

- 本机**没有** `grub-mkrescue`/`xorriso`（已确认）。
- 需要额外安装，且 Windows 上组合工具链麻烦。
- **不选**。

---

## 2. 选定路径 A，分五个里程碑

每个里程碑都能**单独验证**，不做"一把梭"。

### M1：32 位加载器能启动并打印 ✅ 已完成

- 手写 `boot/loader.s`（32 位、multiboot1 头、`outb` 打印 `B`）。
- 用 clang `-target i386-unknown-none` 汇编、`ld.lld -T boot/loader.ld` 链接。
- 验收：QEMU 串口输出 `B`。

> 这一步**不涉及 Man 语言**，纯验证引导链路。

### M2：加载器切长模式并打印 ✅ 已完成

- 建页表（PML4 + PDPT + PD，2MiB 页，恒等映射前 1GiB）。
- `CR4.PAE` → `CR3` → `EFER.LME` → `CR0.PG`。
- 加载 64 位 GDT，`ljmp $0x08, $long_mode`。
- 64 位段里改数据段、设 `rsp`、`outb` 打印 `L`。
- 验收：QEMU 串口输出 `BL`（两个字符证明两段都执行了）。

### M3：把 Man 的 64 位内核作为 blob 嵌入 ✅ 已完成（2026-12-11）

- `lanc --freestanding --image-base 0x200000` 产 `kernel64.elf`，`llvm-objcopy -O binary` 成 blob
  （这是 M3 当时的**手工**命令；M4 起由 `lanc --boot-image` 内部完成，那个组合现在会显式报错）。
- `loader.s` 里 `.incbin` 它，`jmp *_kernel_blob` 跳过去；`loader.ld` 把 `.kernel` 放在 2 MiB。
- Man 内核 `boot/kernel64.man`：`#[entry]` + 一次真实函数调用（有栈帧）+ `asm!` 打印 `M`。
- 验收：QEMU 输出 `BLM`；已进自动化测试 `crates/lanc/tests/boot.rs`，
  一条命令的复现路径 `scripts/boot-m3.ps1 -Run 4`。
- 过程与坑见 `docs/l5b/boot-m3-handoff.md`（**`.eh_frame` 孤儿段把入口挤离基址**）。

### M4：`lanc` 一条命令出可启动镜像 ✅ 已完成（2026-12-11）

- `lanc --boot-image [-o 输出.elf] <文件.man>`：内部走 M3 的流水线
  （两步编译 + objcopy + 链接），落在 `crates/lanc/src/image.rs`。
- 加载器用 `include_str!` **嵌进编译器**：装完的 `lanc` 没有源码树也能产镜像。
- 基址**唯一来源**是 `boot/loader.ld`（解析 `.kernel` 之前最近的 `. = 0x...;`）；
  `--image-base` 与可启动镜像互斥，显式报错而不是静默忽略一半。
- 验收：单条命令 → 单个可启动 ELF；`crates/lanc/tests/boot.rs` 全部改用这条命令。

### M5：默认 freestanding 与可启动架构对齐 ✅ 已完成（2026-12-11）

- **消除矛盾**：默认 `--freestanding` 是 x86_64，但旧产物（裸 ELF64）QEMU 起不来。
- 现在 `lanc --freestanding` 在 **x86_64 上直接产可启动镜像**（走 M4 的流水线）。
  默认值不再是陷阱。
- 留一个显式出口 `--kernel-only`：**只要内核 ELF，不套加载器**
  （嵌入/检查/内核符号表用）。它是 `--freestanding` 的修饰，不能单独用，
  且与 `--boot-image` 互斥。
- `--image-base` 与可启动镜像互斥（基址来自 `loader.ld`）；
  要自定义基址就 `--freestanding --kernel-only --image-base ...`。
- `--run` 与可启动镜像互斥：ELF32 裸机镜像宿主机执行不了，报错而不是静默忽略。
- **QEMU 测试全部切到 x86_64**：`checks.rs` 约 20 条运行时测试与 `qemu.rs`
  不再传 `--target i386-unknown-none`；它们现在的断言是「加载器 `BL` + 内核输出」，
  前缀由 `boot()` 断言，内核输出仍做精确相等。
- 验收：`crates/lanc/tests/boot.rs::freestanding_defaults_to_a_bootable_image`
  （默认 `--freestanding` 的产物 QEMU 实跑输出 `BLM`）。

---

## 3. 关键约束（写死在代码里，别踩第二次）

1. **多引导头必须在前 8KiB（v1）/ 32KiB（v2）内且对齐**。
2. **入口是 32 位保护模式**：入口处不能有任何 64 位指令。
3. **页表**：2MiB 页要求 PD 项置 `PS`(bit 7)，标志 `0x83`（P|RW|PS）。
4. **`EFER.LME` 是 MSR**：`rdmsr/wrmsr`，`0xC0000080` bit 8；写之前 `CR4.PAE=1`。
5. **`CR0.PG` 置位那一刻**，下一条指令必须已在映射内（恒等映射保证）。
6. **切长模式后**：段寄存器不再是基址语义，数据段设 0 即可。
7. **64 位栈**：`rsp` 必须指向可写内存（4KiB 对齐）。
8. **不许依赖 SSE**（沿用 L4.5 的 `-mno-sse`）。
9. **镜像入口必须等于链接基址**：加载器跳的是 blob 起点，不是 ELF 入口。
   漏写规则的**孤儿段**（实测 `.eh_frame`）会被 `ld.lld` 插在 `.text` 前面，
   把入口挤到 `基址 + 0x40`，表现为「没有任何输出、只是卡住」。
   M3 的修法：链接脚本 `/DISCARD/` 掉 `.eh_frame`，并用测试断言
   `entry == image_base`（`kernel_entry_equals_image_base`）。

---

## 4. 与 L5b 的关系

```text
M1 → M2 → M3 → M4 → M5 → 然后才是 L5b-3（#[interrupt] + IDT + lidt）
```

**M1–M2 不依赖 Man 语言**，可以立刻做、立刻验证。
**M3–M4 才需要和 lanc 对接。**

L5b-2 的 `static mut IDT`、`[u8; 4096]` 已经就绪；
但 `lidt` 之后能不能"回读校验"（规划验收项 `sidt`），
要等 M3 之后才有 64 位运行时。

---

## 5. 验收总表

| 里程碑 | 验收 | 依赖 |
|---|---|---|
| M1 | QEMU 输出 `B` | 无 | ✅ 2026-12-11 |
| M2 | QEMU 输出 `BL` | M1 | ✅ 2026-12-11 |
| M3 | QEMU 输出 `BLM` | M2 + lanc | ✅ 2026-12-11 |
| M4 | 单命令出镜像；全部 QEMU 测试改用它 | M3 | ✅ 2026-12-11 |
| M5 | 默认 `--freestanding` 产物可启动 | M4 | ✅ 2026-12-11 |
| L5b-3 | `sidt` 回读 base == IDT 地址、limit == 4095 | M5 |
