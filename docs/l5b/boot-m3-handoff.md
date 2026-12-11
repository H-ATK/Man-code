# M3 交接：把 Man 64 位内核嵌进加载器

> 前置已完成：`docs/l5b/boot-x86_64-design.md` 的 **M1/M2**（32 位加载器 → 长模式，QEMU 输出 `BL`），
> 并有自动化测试 `crates/lanc/tests/boot.rs`（2 条）。
> 本文只讲 M3：目标让 QEMU 输出 `BLM`。

---

## 0. M3 的目标

```text
loader.elf (ELF32) ── multiboot ──> QEMU
   │ 32 位段：打印 B
   │ 建页表、切长模式，打印 L
   └ 64 位段：jmp 到内嵌的 Man 内核 → Man 打印 M
```

验收：**串口恰好输出 `BLM`**。

---

## 1. 三个必须解决的问题（按依赖排序）

> **⚠️ 2026-12-11 08:10 核对：问题 1 和问题 2 已经实现了。**
>
> - `crates/lanc/src/main.rs:412` 已有 `let mut image_base: u64 = 0x100000;`
>   且 `--image-base` 参数在 437–445 行解析，链接脚本用 `linker_script(image_base)`。
> - `crates/l-codegen-llvm/src/emit.rs:125–139` 的引导桩**已经按 `ptr32` 分支**：
>   32 位 `movl ... %esp`、64 位 `movq ... %rsp`，并且两边都做了 BSS 清零
>   （`__bss_start`/`__bss_end` + `rep stosb`）。
>
> **所以 M3 只剩问题 3（`.incbin`）和第 2 节的加载器改动。**
> 新窗口开工前先跑一遍 `cargo test -p lanc --test boot` 确认基线，
> 不要重做 1、2 —— 那会白改并可能把已有的 32/64 分支改坏。

### 问题 1：Man 内核要能链接到 2MiB（✅ 已实现，见上）

现在 `lanc --freestanding` 用固定链接脚本，镜像基址 **0x100000**（1MiB）。
但加载器自己就在 1MiB，blob 不能放同一处。

**做法**：给 `lanc` 加 `--image-base <hex>`，默认 `0x100000`（保持现有行为），
M3 用 `--image-base 0x200000`。

- 落点：`crates/lanc/src/main.rs` 的 `linker_script(base)` 已经有 base 参数，
  只是硬编码调用；改成从参数取即可。
- 验收：`llvm-readelf -h kernel64.elf` 的入口在 0x2xxxxx。

### 问题 2：64 位入口桩是 32 位指令（✅ 已实现，见上）

`crates/l-codegen-llvm/src/emit.rs` 的引导桩：

```llvm
define void @_start() naked {
  call void asm sideeffect "movl $$__stack_top, %esp; jmp l.<entry>", ""()
  unreachable
}
```

`movl ... %esp` 是 32 位寄存器。在 x86_64 目标下这条指令**不存在**
（应当是 `movq ... %rsp`）。今天没暴露，是因为所有 QEMU 测试都跑 i386。

**做法**：桩按目标指针宽度生成：

| 目标 | 指令 |
|---|---|
| 32 位 | `movl $__stack_top, %esp; jmp l.<entry>` |
| 64 位 | `movq $__stack_top, %rsp; jmp l.<entry>`（且 16 字节对齐） |

- 落点：`emit.rs` 里生成桩的地方拿不到目标位宽，需要把 `Target`/指针宽度
  传进 `emit_module`（现在已有 triple 参数，可从 triple 判断或显式传）。
- **M3 必须先修这个**，否则 blob 里第一条指令就是无效指令。

### 问题 3：`.incbin` 的路径怎么给汇编器

`loader.s` 要引用编译产物 `kernel64.bin`，但汇编时路径不定。

**做法**（最简单、无新语法）：构建脚本把 blob 写进临时目录，
**把 `loader.s` 也复制进去**，以该目录为 cwd 调 clang，
`.incbin "kernel64.bin"` 就自然解析。

```asm
.section .kernel, "a"
.align 4096
_kernel_blob:
    .incbin "kernel64.bin"
_kernel_end:
```

**不要**为此给 `asm!` 加 `.incbin` 支持——那是加载器的事，不是语言特性。

---

## 2. 加载器侧的改动

`boot/loader.s` 的 64 位段，把「打印 L」改成「打印 L，然后跳进内核」：

```asm
.code64
long_mode:
    ...                        # 设数据段、设 rsp（已有）
    movw $0x3F8, %dx
    movb $0x4C, %al            # 'L'
    outb %al, %dx
    movq $_kernel_blob, %rax
    jmp  *%rax                 # 进 Man 内核
```

`boot/loader.ld` 在 `.text` 之后加一段（或用已有 `.bss` 之前的空位）：

```ld
  .kernel : { *(.kernel) }
```

注意：`.kernel` 段会被链接进 ELF32，**加载器总大小会变成 1MiB + 内核大小**，
QEMU multiboot 会把它整体加载到 1MiB 起。内核 blob 的链接基址（2MiB）
与实际装载位置**必须一致**——所以 `.kernel` 段在 loader.ld 里要显式
`. = 0x200000;`，并保证 loader 自身不超过 2MiB（现在约 20KB，安全）。

---

## 3. 实施顺序（每步可验证）

| 步 | 动作 | 验收 |
|---|---|---|
| 1 | 修引导桩：按目标发 `movl/movq` | i386 测试仍全绿；x86_64 IR 里是 `movq` |
| 2 | 加 `--image-base` | `readelf -h` 入口在指定地址 |
| 3 | 内核链到 2MiB → `objcopy -O binary` | 产出 `kernel64.bin`，大小 > 0 |
| 4 | loader 加 `.kernel` 段 + `jmp *_kernel_blob` | QEMU 输出 `BLM` |
| 5 | 把这个流程写进 `scripts/`（M4 的前身） | 一条命令复现 |

---

## 4. 已知风险

1. **内核 blob 里的绝对地址**：链接基址必须和实际装载地址完全一致，
   差一个字节就跳飞。写死 `. = 0x200000` 两边对齐。
2. **栈**：内核的 `__stack_top` 在它自己的 `.bss`（2MiB 段内），
   与加载器的栈（1MiB 段内）不冲突；切过去之前 `rsp` 由加载器设，
   内核桩再设自己的。
3. **`-mno-sse` 必须继续生效**（L4.5 的教训：`movsd` 一执行就 `#UD`）。
4. **不许在 32 位段里出现 64 位指令**：`ljmp` 之前只能是 32 位编码。
5. QEMU 加载的是**整个 ELF32**（loader + blob），blob 里的 64 位代码
   在加载阶段不被解释，只当数据搬运——这点没问题。

---

## 5. M3 完成后离 L5b 还差什么

M3 只证明「Man 代码能在长模式里跑」。
L5b-3（`#[interrupt]` + IDT + `lidt`）还要：

- `lanc --boot-image`（M4）：一条命令出可启动镜像
- 默认 `--freestanding` 与可启动架构对齐（M5）：消除「默认产出不能启动」
- 然后才是 `#[interrupt]` 桩、IDT 4096 字节、`sidt` 回读校验

**不要在 M3 之前写中断代码**——写完无法验证。
