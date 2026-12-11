# x86_64 引导：M3/M4/M5 完成记录

> **2026-12-11：M3（内核嵌进加载器）、M4（`lanc --boot-image`）、
> M5（默认 freestanding 可启动）都已完成。**
> QEMU 串口输出 `BLM`，自动化测试 `crates/lanc/tests/boot.rs`（9 条，含 QEMU 实跑）。
>
> 本文原为"交接给下一个窗口"；现在改成「做完的方式 + 踩过的坑 + L5b-2 起点」。
> 上一条记录里"问题 1（`--image-base`）/ 问题 2（64 位引导桩）已实现"的核对仍然有效。

---

## 0. 结论

```text
loader.elf (ELF32) ── multiboot ──> QEMU
   B  32 位保护模式（multiboot 入口）
   L  长模式（页表 + GDT + far jump 之后）
   M  Man 内核（boot/kernel64.man，链接在 2 MiB）
```

复现（都期望 `BLM`）：

```powershell
lanc --freestanding -o kernel.elf boot\kernel64.man   # M5：默认产可启动镜像
lanc --boot-image   -o kernel.elf boot\kernel64.man    # 等价（显式写法）
scripts\boot-m3.ps1 -Run 4                             # 出镜像 + QEMU + 断言 BLM
cargo test -p lanc --test boot                         # 自动化：9 条，含 QEMU 实跑
```

---

## 1. 实际落地

| 文件 | 改动 |
|---|---|
| `boot/kernel64.man` | 新增。Man 的 64 位内核：`#[entry] fn _start()` 调 `uart_put()` 写 `M` 后 `loop {}`。**故意留出真实的函数调用**，这样有栈帧，能顺带证明 64 位栈可用 |
| `boot/loader.s` | 64 位段打印 `L` 之后 `movq $_kernel_blob, %rax; jmp *%rax`；末尾加 `.section .kernel` + `.incbin "kernel64.bin"`（`.align 4096`） |
| `boot/loader.ld` | 在 `.bss` 之后 `. = 0x200000; .kernel : { *(.kernel) }` |
| `crates/lanc/src/main.rs` | `linker_script()` 丢弃 `.eh_frame`（见 §2 的坑）；加 `__image_start` 符号 |
| `scripts/boot-m3.ps1` | 新增。一条命令走完「lanc → objcopy → clang → ld.lld → QEMU」，`-Run <秒>` 直接启动并断言 `BLM` |
| `crates/lanc/tests/boot.rs` | M1/M2 的 2 条 → 4 条：`BL` 那条升级为 `BLM`，另加「入口 == 基址」「`.kernel` 在 2 MiB 且大小等于 blob」两条结构性断言 |

`--image-base` 和 64 位引导桩在本次开工前**已经实现**（`main.rs` 解析、`emit.rs` 按 `ptr32` 分支），
本次只核实、未重做——重做会把已工作的 32/64 分支改坏。

---

## 2. 踩到的坑：`.eh_frame` 是孤儿段，把入口挤离了基址

第一次跑出来是 **`BL`**，不是 `BLM`：加载器跳过去之后没回来，串口就停在那儿。

**根因（不是猜的）：**

```text
$ llvm-readelf -S kernel64.elf
[ 1] .eh_frame  PROGBITS  0000000000200000   <-- 排在 .text 前面！
[ 2] .text      PROGBITS  0000000000200040   <-- _start 在这里

$ llvm-readelf -h kernel64.elf
Entry point address: 0x200040                  <-- 入口 ≠ 基址
```

`linker_script()` 只写了 `.text/.rodata/.data/.bss`，`.eh_frame` 没有规则，
`ld.lld` 就把它当**孤儿段**插在当前地址（基址）上，`.text` 整体后移 `0x40`。

**为什么危险**：加载器是 `jmp *_kernel_blob`——跳到的是 **blob 起点**，不是 ELF 入口。
blob 起点因此不再是代码，而是 52 字节的 unwind 表。CPU 把 `.eh_frame` 当指令执行，
表现只有「卡住不回话」——**没有报错、没有崩溃日志**，属于规划 §1 禁止的静默错位。

**修法（两层，缺一不可）：**

1. **源头**：`linker_script()` 加 `/DISCARD/ : { *(.eh_frame .eh_frame.*) }`。
   裸机镜像没有 unwinder，这段本来就是死重量（blob 从 144 → 80 字节）。
2. **契约**：把「入口 == 镜像基址」变成被断言的属性——
   `crates/lanc/tests/boot.rs::kernel_entry_equals_image_base` 与
   `scripts/boot-m3.ps1` 的同一检查。以后再冒出别的孤儿段，会**响亮地失败**。

**已证伪的想法**：`clang -fno-asynchronous-unwind-tables -fno-unwind-tables`
对 `.ll` 输入**无效**——实测带不带这两个 flag，目标文件字节完全一样。
所以没有保留它们（留着等于假装起作用）。

**负例已验证**：把 `boot/loader.ld` 的 `. = 0x200000;` 改成 `0x201000`，
`loader_boots_the_man_kernel_in_long_mode` 立刻失败（实际 `BL`），
改回来即恢复。测试**能失败**，不是摆设。

---

## 3. 写死的约束（别踩第二次）

1. **内核链接地址只有一个来源：`boot/loader.ld` 里 `.kernel` 前面的 `. = 0x200000;`**。
   `lanc --boot-image` 解析它、用同一个数给内核写链接脚本；两个脚本各自写一份就会漂。
   差一个字节就是跳进垃圾；没有任何重定位会救你。
   链接器还有 `ASSERT(ADDR(.text) == base)` 与 `ASSERT(!DEFINED(_start) || _start == base)` 兜底。
2. **`.incbin` 在汇编时按当前目录解析**：`loader.s` 必须和 `kernel64.bin` 同目录
   （脚本和测试都是先复制过去再汇编，不是加 `-I`）。
3. **blob 不含 `.bss`**（NOBITS）。内核 `_start` 桩自己 `rep stosb` 抹零，
   所以内核的栈/全局不依赖 loader 的善意。
4. **`.kernel` 段在 ELF32 里是纯数据**，加载阶段不被解释；`objcopy -O binary`
   之后它是平铺字节。
5. **`-mno-sse` 继续生效**（L4.5 的教训：`movsd` 一执行就 `#UD`）。
6. 加载器自身约 9 KB，离 2 MiB 很远；以后加东西要留意 **loader 不能长到 2 MiB**。

---

## 4. M4 已完成：`lanc --boot-image`（2026-12-11）

M3 证明「Man 代码能在长模式里跑」；M4 把它收成一条命令：

```powershell
lanc --boot-image -o image.elf kernel.man
```

内部就是 §1 的流水线，不是第二套实现：`crates/lanc/src/image.rs` 里
`IR → kernel64.elf（链在 2 MiB）→ objcopy → loader.s + blob → ELF32`。
`scripts/boot-m3.ps1` 现在只是「调这条命令 + 跑 QEMU 断言 BLM」的薄壳。

### 三个决定（都不是随手选的）

1. **加载器嵌进编译器**（`include_str!("../../../boot/loader.s")`）。
   装完的 `lanc` 没有源码树，`--boot-image` 不能去磁盘上找 `boot/`。
   `boot/` 里的文件仍是唯一源码；编进二进制的是它的快照。
2. **基址唯一来源是 `boot/loader.ld`**。`lanc` 解析 `.kernel` 段之前**最近的**
   那个 `. = 0x...;`（跳过加载器自己的 `0x100000`），照这个数给内核写链接脚本。
   所以基址只写一次，两边不会各写一份然后漂掉。
   `--image-base` 与 `--boot-image` **互斥**：显式报错，不静默忽略一半。
3. **「入口 == 基址」升级成链接期 `ASSERT`**（`linker_script()` 末尾）：
   ```ld
   ASSERT(_start == 0x200000, "入口必须等于镜像基址：检查是否有孤儿段排在 .text 前面")
   ```
   M3 只能等 QEMU 卡住才发现；现在 `ld.lld` 当场报错，连镜像都不会产出。

### 顺手修掉的一个坑

`--boot-image` 的最后一步要在临时目录里汇编（`.incbin` 按 cwd 解析），
所以 `-o image.elf` 这种**相对路径**必须先 `std::path::absolute`，
否则产物会静默掉进 `%TEMP%`——用户以为没生成。

### 验收

- `lanc --boot-image boot/kernel64.man` → 源码旁边 `kernel64.elf`；
- QEMU 串口 `BLM`（`boot_image_runs_the_man_kernel_in_long_mode`）；
- 产物 ELF32、`.kernel` 在 `0x200000`（`boot_image_is_elf32_with_the_kernel_at_the_loader_base`）；
- 会拆散两半、或让模式自相矛盾的组合全部显式报错
  （7 种：`--image-base`×2 / `--emit-ir` / i386 target / `--run` / `--kernel-only`×2）；
- 默认产物在源码旁边（`boot_image_defaults_to_the_source_stem`）。

**断言的负例也验过**（不是只验通过路径）：临时在链接脚本里插一行
`.pad : { LONG(0) }` 让 `.text` 后移，真实流水线当场失败、**不产镜像**：

```text
ld.lld: error: 镜像的 .text 必须从基址开始：检查是否有孤儿段排在它前面
ld.lld: error: 入口必须等于镜像基址：有符号排在 _start 前面？
```

恢复后立即正常。也就是说 M3 那次「静默卡住」现在会在链接期就响。

## 5. M5 已完成：默认 freestanding 与可启动架构对齐（2026-12-11）

M5 的题目**不是新功能**，是消除一个陷阱：

> 默认 `lanc --freestanding` 产 ELF64，但那个产物 **QEMU 不能启动**。
> 默认值不可启动，等于默认值在骗人。

现在：

```text
lanc --freestanding            → 可启动镜像（ELF32 + 32 位加载器 + 内嵌 64 位内核）
lanc --freestanding --kernel-only → 内核 ELF64（嵌入/检查用；不套加载器）
lanc --boot-image              → 显式要可启动镜像（M4，等价路径）
```

### 语义矩阵（这次定死的）

| 开关 | 产物 | 说明 |
|---|---|---|
| 无 | 宿主机 exe（链接 CRT/libc） | 原有行为 |
| `--freestanding`（x86_64） | 可启动镜像 | **M5 的默认对齐** |
| `--freestanding --kernel-only` | 内核 ELF64 | 只要内核 |
| `--freestanding --target i386-…` | i386 裸 ELF | 用户自带 multiboot 头的老场景 |
| `--boot-image` | 可启动镜像 | 显式；与 `--kernel-only` 互斥 |

显式报错（不静默忽略）的组合：`--image-base` + 可启动镜像、`--run` + 可启动镜像、
`--kernel-only` 单独用、`--kernel-only` + `--boot-image`。

### 测试的搬动

**QEMU 测试全部切到 x86_64**，不再用 `--target i386-unknown-none` 冒充：

- `checks.rs` 约 20 条运行时测试（除法/溢出/if-else/数组/asm 操作数/指针/全局/panic）
  改用默认 target；`boot()` 里断言加载器前缀 `BL` **必须存在**，
  再把内核输出交回去做**精确相等**——不是"包含"。
- `qemu.rs` 三条：`BLM` / `BL`（内核不写东西）/ `-O0 == -O2`。
- `cli.rs` 5 条检查内核 ELF 的测试改用 `--kernel-only`（它们要看的是内核，不是外壳）。
- `checks.rs::static_global_lands_in_the_elf_with_its_size` 同样改 `--kernel-only`。
- 内核源码里的 `_multiboot_header` 全部删掉：头是加载器的事，
  内核里再放一个会让镜像出现第二个 `0x1BADB002`。

### 验收

- `boot.rs::freestanding_defaults_to_a_bootable_image`：默认 `--freestanding` 的产物
  QEMU 实跑输出 `BLM`。
- `boot.rs::kernel_only_produces_the_raw_kernel_elf`：ELF64 / x86-64 / 入口 `0x100000`。

## 6. 下一步：L5b-2

M1–M5 到此结束，引导链**真的能启动、默认值不再骗人**。接下来才是语言特性：

**L5b-2 `static mut`** → L5b-3 IDT/GDT/`lidt`（`#[interrupt]` 桩已有）→ L5b-4 除零捕获。

**不要跳过 M5 直接写中断**——默认产物还不可启动时写中断，写完无法验证。
现在 M5 过了，这条闸门解开。
