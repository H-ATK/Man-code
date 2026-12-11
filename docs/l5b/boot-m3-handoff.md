# M3 完成记录：把 Man 64 位内核嵌进加载器

> **2026-12-11：M3 已完成。** QEMU 串口输出 `BLM`，并已进自动化测试
> `crates/lanc/tests/boot.rs`（4 条）。
>
> 本文原为"交接给下一个窗口"；现在改成「做完的方式 + 踩过的坑 + M4 起点」。
> 上一条记录里"问题 1（`--image-base`）/ 问题 2（64 位引导桩）已实现"的核对仍然有效。

---

## 0. 结论

```text
loader.elf (ELF32) ── multiboot ──> QEMU
   B  32 位保护模式（multiboot 入口）
   L  长模式（页表 + GDT + far jump 之后）
   M  Man 内核（boot/kernel64.man，链接在 2 MiB）
```

复现（两条，都期望 `BLM`）：

```powershell
scripts\boot-m3.ps1 -Run 4        # 手工：一条命令出镜像并启动
cargo test -p lanc --test boot    # 自动化：4 条，含 QEMU 实跑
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

1. **内核链接地址 == `loader.ld` 里 `.kernel` 的地址 == `lanc --image-base`**，三处同一个数。
   差一个字节就是跳进垃圾；没有任何重定位会救你。
2. **`.incbin` 在汇编时按当前目录解析**：`loader.s` 必须和 `kernel64.bin` 同目录
   （脚本和测试都是先复制过去再汇编，不是加 `-I`）。
3. **blob 不含 `.bss`**（NOBITS）。内核 `_start` 桩自己 `rep stosb` 抹零，
   所以内核的栈/全局不依赖 loader 的善意。
4. **`.kernel` 段在 ELF32 里是纯数据**，加载阶段不被解释；`objcopy -O binary`
   之后它是平铺字节。
5. **`-mno-sse` 继续生效**（L4.5 的教训：`movsd` 一执行就 `#UD`）。
6. 加载器自身约 9 KB，离 2 MiB 很远；以后加东西要留意 **loader 不能长到 2 MiB**。

---

## 4. M4 的起点

M3 只是证明「Man 代码能在长模式里跑」。M4 要把它收成一条命令：

```text
lanc --boot-image -o image.elf kernel.man
```

内部就是 `scripts/boot-m3.ps1` 的流水线（两步编译 + objcopy + 链接），
搬进 `main.rs`。验收：单条命令 → 单个可启动 ELF；现有 QEMU 测试改用它。

之后才是 M5（默认 `--freestanding` 与可启动架构对齐）→ L5b-2 `static mut`
→ L5b-3 `#[interrupt]` + IDT → L5b-4 除零捕获。

**仍然不要在 M5 之前写中断代码**——写完无法验证。
