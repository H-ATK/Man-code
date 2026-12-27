# EFI stub + QEMU-OVMF 设计可行性（task-143 项；task-122 输入；只读调研，不改核心/不实现/不关闭）

> 角色：verify-release（夜间窗口 task-143；2026-12-27）。**只读调研 + 方案/可行性**；**未实现 EFI stub/kernel UEFI 启动**；不关 Gate、不宣称 UEFI/GL-11d/Gate-L/1.0 通过；物理 UEFI 真机仍 ENV_BLOCKED/需用户；无付费（本地/公开）。
> **结论**：**可行，分阶段**。关键“未知”已被现有代码消除：①Man 已有 `x86_64-unknown-uefi` 目标（IR→COFF→PE32+ `.efi`）；②现有测试 **`tier2_uefi_boots_in_ovmf` 已证明 Man 产 `.efi` 能被 OVMF 加载并执行**（q35 + pflash + vvfat ESP + `-debugcon` 收到 0x55）；③内核是位置固定（0x200000）的 64 位 ELF，`#[entry]` 桩自己建栈/清 `.bss`，只要求已进长模式并跳到入口（`boot/kernel64.man` 注释 + `boot/loader.s`）。**缺口仅剩 EFI 侧“加载内核 + ExitBootServices + 跳转”的 stub/loader**；不需要改语言/语法，不必改内核逻辑。物理 UEFI / Secure Boot / 真实硬件不在本可行性范围。

## 1. 已核实的现状（代码/资产）

| 组件 | 现状（证据） |
|---|---|
| UEFI 目标/代码生成 | `--target x86_64-unknown-uefi`：`tier2_uefi_codegen`（`checks.rs:6822` 附近）验证 IR→COFF x86_64；`efi_main` 符号测试（`checks.rs:4086` 附近）。**不启动**。 |
| UEFI PE 链接 | `tier2_uefi_pe_link`（`checks.rs:6876` 附近）：clang `-target x86_64-unknown-uefi -c` → `lld-link /entry:main /subsystem:efi_application /nodefaultlib` → PE32+（`Magic 0x20B`、`IMAGE_SUBSYSTEM_EFI_APPLICATION`）；**注释明确“不启动”**。 |
| **OVMF 真启动（app 级）** | **`tier2_uefi_boots_in_ovmf`（`checks.rs:6948` 起）已存在**：Man 源 `uefi_boot.man`（`asm!` 往 `0xE9` 写 `0x55`）→ UEFI IR→COFF→`.efi`→`EFI/BOOT/BOOTX64.EFI`；QEMU `-machine q35 -m 256`、`-drive if=pflash,...edk2-x86_64-code.fd` + OVMF vars、`-drive format=raw,file=fat:rw:<esp>`、`-net none -display none -serial none -debugcon file:debug.log -global isa-debugcon.iobase=0xE9 -no-reboot`；轮询 `debug.log` 收到 `0x55`（≤90s）→ 断言。验证 Man `.efi` 被固件加载并执行（**仅 app 级；不是内核启动**）。 |
| 内核/引导 | `lanc --boot-image`：`boot/kernel64.man`（`#[entry] fn _start()`；`_start` 桩自建栈/清 `.bss`；写 COM1 0x3F8 `'M'`；循环）+ `boot/loader.s`（32 位 multiboot 加载器：建页表→长模式→打印 `'B'`/`'L'`→`jmp _kernel_blob`；`_kernel_blob` 嵌在 0x200000，`boot/loader.ld` 指定地址）。**BIOS/`-kernel` 路径**。 |
| 工具/资产 | 本机：`qemu-system-x86_64` 9.2.94、`C:\Program Files\qemu\share\edk2-x86_64-code.fd` + `edk2-i386-vars.fd`；clang/lld-link/llvm-readobj 在 LLVM 23.1.7（`C:\Users\20823\llvm\bin`）；Linux CI：linux-full 装 ovmf 包并按平台探测 OVMF 路径（A-06）。 |
| 现有口径 | task-122（EFI stub + QEMU-OVMF）待做；`verify-gate-l-other-key-blocks` / external-audit index：**UEFI 真机 ENV_BLOCKED；EFI stub 未实现**；GL-11d 未过。 |

## 2. 目标（最小可验收）

QEMU OVMF（q35、pflash、ESP=vfat/vvfat）加载 `EFI/BOOT/BOOTX64.EFI`（stub）→ stub 加载 Man 内核 ELF 到其链接地址（0x200000）→ `ExitBootServices` → 进入 64 位内核入口 → **串口/调试口出现内核标记 `'M'`**（可加 stub 自己的 `'U'`/`'E'` 前缀以便区分），并退出 QEMU。**成功判据**：OVMF 启动 + 内核 `_start` 实际执行（非仅 PE 链接/非仅固件加载）。

## 3. 方案比较（不改语言；均可复用现有 clang/lld-link/OVMF 资产）

| 方案 | 做法 | 优点 | 风险/工作量 | 建议 |
|---|---|---|---|---|
| **A. 薄 EFI loader stub（推荐先做）** | 一个 PE32+ EFI app（C 或汇编 stub，`clang -target x86_64-unknown-uefi -c` + `lld-link`；或 Man `--target x86_64-unknown-uefi` + `asm!`）嵌入/读取 `kernel64.elf`；用 UEFI Boot Services `AllocatePages`/`AllocatePool` 就位到 0x200000（或按其 PT_LOAD 地址），复制段；`ExitBootServices`；跳到内核入口。ESP 放 `BOOTX64.EFI` + `kernel.elf`（或把 ELF 嵌为 PE 数据段）。 | 内核零改动；复用现有 UEFI 工具链/OVMF 测试模式；可先 stub 写 `0xE9`/串口证明“stub 跑起来”，再加内核装载（分步可验）；无需 UEFI 协议大而全（只需内存映射/分配/文件或内嵌数据）。 | 需正确 `ExitBootServices`（先取内存映射）、把内核 `.bss` 清零/栈由内核自建、确认 0x200000 可分配或已恒等映射（OVMF 64-bit 恒等映射通常覆盖低内存；需 `AllocatePages(AllocateAddress)` 并在失败时报告）；MS x64 ABI/入口寄存器约定；内核当前只写 COM1，OVMF 下串口可用；需确认 `ExitBootServices` 后不再用固件。 | **推荐**（先 S0 再 S1）。stub 先 C/asm 更稳；后续可换/并行 Man 版。 |
| B. 内核直接做成 UEFI app | 用 `x86_64-unknown-uefi` 编译 `#[entry]`/`efi_main` 内核，UEFI 入口即 `_start` 逻辑；不经过 ELF 装载。 | 少一个 loader；复用现有 UEFI codegen。 | 需 UEFI 入口 ABI（`efi_main(ImageHandle, SystemTable)`）与现有 `#[entry]` 约定/端口 I/O/栈建立冲突或需适配；改动内核/编译器约定；回归 BS/BIOS 路径；**更贴近“改语言/内核”**，范围大。 | 暂不优先（除非目标改为“内核本身是 UEFI app”）。 |
| C. 内核 ELF + 独立 EFI 引导镜像（混合） | 把 `kernel64.elf` 作为数据嵌入同一 PE；stub 解析内嵌 ELF。 | 单文件分发（BOOTX64.EFI 即完整引导）；不依赖 ESP 文件读取协议。 | 同 A 的装载/退出工作；ELF 嵌入/解析（或由脚本生成 C 数组/`.incbin`）。 | A 的变体；S2 可做（先在 ESP 放文件，稳定后嵌入）。 |

**最小步骤（建议 S0–S4；不写工期）**：
- **S0（harness 先行，低成本）**：复用 `tier2_uefi_boots_in_ovmf` 的 OVMF 参数，把一个“stub 骨架”（写 `0xE9` 的 `'S'` 或 COM1 `'S'`）作为 BOOTX64.EFI 启动 → 证明新 stub 工具链/ESP/OVMF 参数在本机可重复；输出证据 JSON。
- **S1（内核装载）**：stub 从 ESP 读 `kernel.elf`（或嵌入）→ 装载至 PT_LOAD/0x200000 → `ExitBootServices` → 跳 `_start`；串口观察 `'M'`（内核）。允许先 `0xE9` 打点 `U`/`E`/`K` 定位卡点；失败可保留 UEFI 文本输出（ConOut）以便诊断（`ExitBootServices` 前）。
- **S2（断言/证据）**：QEMU 运行 → 串口/`debug.log` 断言 `M`（及 stub 标记）；输出 `efi-ovmf-verify.json`（OVMF/固件 sha、stub/kernel sha、QEMU 参数、日志）；Windows + linux-full 均可跑（OVMF 已装/可探测）。
- **S3（收口/边界）**：保留 BIOS 路径回归；文档列清“QEMU-OVMF 虚拟，不是物理 UEFI/真机”；物理 UEFI、Secure Boot、SMP/DMA/IOMMU、真实驱动仍 ENV/USER；不把 EFI stub 完成写成 GL-11d/Gate-L 通过。
- **S4（可选）**：把 `--boot-image`/打包脚本扩展为 `--efi-image` 或 `scripts/efi-*`；stub 用 Man 实现（语言自举展示）另议。

## 4. 关键风险/待确认（S0/S1 必须先实验）

1. **内存落点**：内核链接在 0x200000；UEFI 下须 `AllocatePages(AllocateAddress)` 或确认该范围在 `ExitBootServices` 前可占用；OVMF 64-bit 页表恒等映射范围需实测（S1 第一步可仅打印/测试映射，或 `GetMemoryMap` 后选地址并重定位——但内核固定链接 0x200000，最简是 `AllocateAddress`）。
2. **ExitBootServices**：必须先 `GetMemoryMap` 再调用；若固件内存映射变化需重试；退出后不得调用 Boot Services；内核只用端口 I/O，不依赖固件。
3. **ABI/入口**：Man `#[entry]` 生成 `_start`（自建栈/清 bss）；stub 只需 `jmp` 到其入口（ELF `e_entry`），不需要调用约定参数；stub 自身入口为 MS x64 ABI（`efi_main`/`main` 视链接 `/entry`）。
4. **固件输出/断言**：现有测试用 `isa-debugcon 0xE9`；内核写 COM1 0x3F8 → 用 `-serial file:` 捕获；两者都可，断言以实际收到字节为准；OVMF 启动时间（TCG）≤90s 轮询。
5. **PATH/工具**：Windows 用 `C:\Program Files\qemu\share\edk2-*`；Linux 用 OVMF 包（A-06 已适配）；`lld-link` Windows/Linux 可用性（现有测试已处理/跳过，需 fail-fast 防静默假通过）。
6. **不做的**：物理 UEFI 真机、Secure Boot、真实硬件/SMP/IOMMU/驱动（ENV/USER）；不改内核语义/语言；不承诺“UEFI 全支持”。

## 5. 结论 / 建议给 Lead（task-122 排期）

- **可行性：高**（Man `.efi` 已在 OVMF 真启动；内核入口/链接地址明确；缺的只是一个薄 loader；工具/固件资产齐）。
- **建议**：task-122 拆 **S0（骨架 boot 复现）→ S1（kernel ELF 装载+ExitBootServices+串口 M）→ S2（断言/JSON/CI 双平台）→ S3（文档/边界/回归）**；S0/S1 可并行于 B13/mainline（不动核心，仅 `scripts/`+`boot/`/测试；需 Lead 授权写 `boot/`/tests/CI）。**先做 S0/S1 spike** 验证 0x200000 分配与 ExitBootServices；若失败，备选 B/重定位方案。
- **边界**：本文件是**只读可行性调研**，未实现、未跑 OVMF 新实验；不改变 task-122 待做状态；不宣称 UEFI/GL-11d/Gate-L 通过；物理 UEFI 仍 ENV/USER；无付费。

## 6. 证据（只读核对）

- `crates/lanc/tests/checks.rs`：`tier2_uefi_codegen`（~6822）、`tier2_uefi_pe_link`（~6876）、**`tier2_uefi_boots_in_ovmf`（~6948–7030）**；`efi_main` 符号测试（~4086）。
- `boot/kernel64.man`（入口/栈/清 bss/COM1 `'M'`）、`boot/loader.s`（multiboot→长模式→`'B'`/`'L'`→jmp 0x200000）、`boot/loader.ld`。
- 资产：`C:\Program Files\qemu\share\edk2-x86_64-code.fd`、`edk2-i386-vars.fd`（存在）；Linux CI OVMF（`linux-full-ci-job-2026-12-22.md` A-06）。
- 现状口径：`verify-gate-l-other-key-blocks-t115-2026-12-27.md`（UEFI ENV/EFI stub 待）；`independent-review-external-human-audit-package-gate-l-2026-12-27.md`（task-122 未做）；`docs/l9.5/gl-09-10-11d-verify-plan-2026-12-22.md` E-07（物理 UEFI ENV）。
