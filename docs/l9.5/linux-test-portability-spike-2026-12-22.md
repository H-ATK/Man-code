# Linux 测试可移植性 spike 分析（Linux full 最小可执行定义；M-08/L-01 支持；2026-12-22 三期）

> 角色：并行 AI-2 `verify-release`（task-7 三期主交付）。**静态分析；未执行**：不跑 `cargo`/测试/QEMU/构建/VM/CI；不改测试/核心/CI；未宣称 Linux full 已通过。**14:00 暂停**：本文件为在途分析的可提交边界（静态盘点+最小方案），**Linux 实跑/首轮修复/适配实施留待晚上恢复后由主线/Lead 推进**。
> 依据：用户 2026-12-22 决定「GAP-25 Linux 全量 = GitHub Actions Linux full + 主线测试可移植性 spike」（`docs/l9.5/env-audit-and-ci-decision-2026-12-22.md`）；`verify-release` 三期任务。
> 配套（机器可读）：`scripts/linux-verify-portability-scan.ps1` → `docs/l9.5/linux-test-portability-scan-2026-12-22.json`（76 个 lanc 测试文件 + 45 个其他 crate 测试文件 + 单元测试 + 工具/行号/适配清单/风险/工作量；**静态标记 + 人工核对**，非执行结果）。
> 关联：`ci-gap-recommendations-2026-12-22.md`（CI-R1..R11）、`release-checklist-2026-12-22.md`（§2 第 6 条 / R-13）、`parallel-verify-requests-p3-2026-12-22.md`、`verify-evidence-package-index-2026-12-22.md`。

## 0. 结论摘要（先看）

1. **好消息：测试集已为 Linux 做了大量准备**（不是从零移植）：`tests/dap.rs` 已 `#![cfg(windows)]`（L7，107 tests 自动排除）；`checks.rs` 已有 `cfg(unix)` 进程组/`kill`（L20-45）、`cfg!(windows)` 产物名（L1311-1316 等）；`cli.rs` 多处 `if cfg!(windows)` 产物名（L2387/2587/2782/3317/3648/3769/4267）；QEMU/LLVM 工具缺失时大量测试**显式跳过并打印 `跳过：…`**（`checks.rs` 73 处、`boot.rs` 15 处等）；`lanc` 非 Windows 宿主链接已走 `ld.lld`（`src/main.rs:1665-1668`），现有 Linux CI job 已有 `lanc build`+hello smoke（历史绿灯）。
2. **静态盘点（快照 HEAD `e45db80a`；计数取 `evidence-counts` 快照 `e143a7c4`/13:21：总 1753、ignored 6；以 JSON 为准）**：
   - `crates/lanc/tests`：**76 文件 / 924 tests** → `HOST_TOOLCHAIN_REQUIRED` 46f/215t、`MIXED_ADAPT` 4f/470t（checks 385、cli 65、conformance 15、real_bench 5）、`QEMU_REQUIRED` 14f/40t、`LINUX_READY_NO_TOOLS` 7f/83t、`EXCLUDED_WINDOWS_ONLY` 1f/107t（dap）、`IGNORED_NIGHTLY` 3f/5t、`LLVM_TOOLS_REQUIRED` 1f/4t（symbols）。
   - 其他 crate 集成测试：**45 文件 / 657 tests** → 37f/520t 纯 Rust；8f/137t 可选外部工具（`l-types/layout` clang、`l-codegen-llvm/{drop,emit,oom}` llvm-as、`manc/{audit,cli}` llvm-as/clang、`man-lsp/protocol` 无工具）。
   - 单元测试：`bin:lanc` 68（含 `src/dap.rs` 19 个纯 helper 单测——未引用 `cfg(windows)` 函数；`find_tool`/`artifact_extension` 已 `cfg!(windows)` 分支）；其余 crate lib 测试（man-codegen-llvm 79、man-frontend 9、man-sema 4、man-lsp 7、l-types 2 等）纯 Rust。
3. **剩余的硬缺口很小且集中**（详见 §3/§4）：
   - `cli.rs:1896-1907` 与 `checks.rs:1677-1678` 硬编码 `target/demo.exe`（Linux 是 `target/demo`）→ 少量 cfg 适配；
   - `checks.rs:3770-3800` `link_section_survives_host_pe`（PE 语义）→ `#[cfg(windows)]`；`checks.rs:6792` `tier2_uefi_pe_link`（需 `lld-link`）；`checks.rs:6863` `tier2_uefi_boots_in_ovmf`（OVMF 路径硬编码 `C:\Program Files\qemu\share\edk2-*.fd` L6876-6878/6938）；
   - `conformance.rs:1537` `-g` 可复现已非 Windows 跳过；`conformance.rs:1482/1591` 宿主/freestanding 可复现需 Linux 首跑确认 ELF 确定性；`conformance.rs:1091` 需 QEMU aarch64/riscv64/riscv32；
   - `checks.rs:2036-2093/13724-13728` 把 lanc 拷为 `bin/lanc.exe` 运行（Linux 上 ELF 命名 `.exe` 预计可执行；首跑确认；否则改 host 名）；
   - **工具链可用性**：`clang`、`ld.lld`、`lld-link`、`llvm-as`、`llvm-dwarfdump`、`llvm-readobj`、`llvm-readelf`、`llvm-nm`、`llvm-objcopy`、`llvm-objdump`；QEMU `x86_64`/`aarch64`/`riscv64`/`riscv32`；OVMF；`sh`/`kill`。**缺工具=测试跳过（pass）→ 必须 preflight 工具并统计 `跳过` 行，避免"绿"掩盖覆盖缺失**（A-14）。
   - **QEMU 在 GHA 无 KVM（TCG）**：固定超时/时序可能 flaky；需首跑实测（风险 R-02）。
4. **Linux full v1 最小可执行定义（建议，交 Lead/主线评审；未执行）**：`ubuntu-latest` + Rust 1.100.1 + **LLVM 23.1.7（建议与 Windows 同版）** + QEMU 4 目标 + OVMF 可选；工具 preflight fail-fast → `cargo test --workspace --no-fail-fast`（排除项：DAP 107 已 cfg、fuzz/stress 5 为 `#[ignore]` 另走 H1/H2/H3 步骤）→ 仅需 A-02/A-03/A-04 小适配（+A-05/A-06 可先 skip）→ 记录跳过/日志/工件。**Linux DAP 后端、PE/MSVC、真机/clean VM/Fedora/arm64/target 包不在 v1**（独立项目/后续）。
5. **未完成（留待恢复后）**：Linux 实跑（`cargo test --workspace`）、首轮失败清单与修复、A-02..A-06 实施（主线）、Linux GHA job YAML（主线/Lead）、`evidence-counts` 的 Linux 快照/跳过计数审计、`verify-evidence-package-index` 之外的事实补充。

> 分类口径：**静态标记 + 人工核对**（`QEMU`/`clang`/LLVM 工具/外部命令/`.exe`/`run`/`build`/`test` 等）；`tests` 数取 `evidence-counts` 快照（Windows；DAP 107 在 Linux 为 0）；**精确"实际运行/跳过/失败"必须 Linux 实跑后回填**。标注"预计/需首跑确认"处均未验证。

## 1. 盘点与分类（76 + 45 + 单元）

> 完整逐文件（markers/行号/class/reason）见 `linux-test-portability-scan-2026-12-22.json` 的 `lanc_tests` / `other_tests` / `unit_tests`；下表按类汇总（`t` = evidence-counts 快照 tests）。

### 1.1 `crates/lanc/tests`（76 文件 / 924 tests）

| 类 | 文件数 / tests | 文件（t=测试数） | Linux full v1 处置 |
|---|---|---|---|
| **LINUX_READY_NO_TOOLS** | 7 / 83 | atomics(5), audit_cap(2), borrow_soundness(44), drop_frontend(9), fmt(7), lsp(8), miscompile_probes(8) | 直接跑（纯 `--check`/`--emit`/LSP/IR 断言；无外部工具标记） |
| **HOST_TOOLCHAIN_REQUIRED** | 46 / 215 | array_elem_flags(14), array_init(2), box_field_move(6), box_heap(7), cap_lifecycle(3), closure_owned_capture(7), const_array_len(3), const_assert(3), const_enum(3), const_eval_float_cast(3), const_eval_ops(3), const_fn(8), const_len_expr(3), const_nested_read(3), const_static(6), const_static_repair(5), const_strings(18), dyn_storage(3), enum_drop(3), enum_elements(3), field_moves(3), for_borrow(4), foreach_ownership(3), hashmap(5), init_flow(11), layout_builtins(3), layout_generic_len(3), layout_in_len(3), method_receiver(6), move_borrow(3), move_out_of_ref(2), nll(2), nll_driver(3), partial_init(2), ref_container_borrow(2), replace_drop(2), replace_swap(4), test_cmd(26), tuple_struct(2), tuple_syntax(6), user_bytes_checked(2), user_copy(3), user_overlap_addr(2), user_ptr(3), user_range(2), user_rw_checked(2) | 装 `clang`+`ld.lld` 后跑（`lanc --run`/`build`/`lanc test`）；预期 Linux-ready；首跑验证 |
| **QEMU_REQUIRED** | 14 / 40 | boot(10), cap_qemu(1), fp_context(1), interrupts(1), isr_async(3), isr_shared(1), mans_lib(4), qemu(3), shared(1), shared_enum(3), target32_heap(2), target32_layout(3), user_addr_limit_32(3), usermode(4) | 装 QEMU（x86_64/aarch64/riscv64/riscv32）+ `clang/ld.lld/llvm-objcopy`；缺工具跳过（A-14 要求 preflight/统计）；首跑看 TCG 时序 |
| **MIXED_ADAPT** | 4 / 470 | checks(385), cli(65), conformance(15), real_bench(5) | 逐项适配（§3/§4；见 JSON `adaptations` A-01..A-14） |
| **EXCLUDED_WINDOWS_ONLY** | 1 / 107 | dap(107) | 已 `#![cfg(windows)]`（L7）→ Linux 自动排除；DAP Linux 后端=独立项目 |
| **IGNORED_NIGHTLY** | 3 / 5 | fuzz_h1(2), fuzz_h2(2), stress_h3(1) | 不进默认 `cargo test`；Linux full 按 H1/H2/H3 独立步骤（对齐 Windows gate/夜间） |
| **LLVM_TOOLS_REQUIRED** | 1 / 4 | symbols(4) | 装 `llvm-nm`/`llvm-readelf`；缺则跳过 |

### 1.2 其他 crate 集成测试（45 文件 / 657 tests）

- **纯 Rust、无需外部工具（37 文件 / 520 tests）**：l-borrow(2)、l-frontend(6)、l-hir(11)、l-mir(4)、l-types(1: layout 以外)、man-frontend(6)、man-sema(6)、l-codegen-llvm(1: ty) 等 → 直接跑。
- **可选外部工具（8 文件 / 137 tests）**：`crates/l-types/tests/layout.rs`（37；clang 交叉校验，缺则跳过；L428/472/479）；`l-codegen-llvm/{drop,emit,oom}.rs`（3+16+4；`llvm-as`，缺则跳过）；`man-codegen-llvm/ty`? 见 JSON；`manc/tests/{audit,cli}.rs`（36+19；旧原型 `manc`：`llvm-as`/`clang` 可选，缺则跳过；`.exe` 临时名）；`man-lsp/tests/protocol.rs`（6；spawn `man-lsp`，无工具）→ 装工具后跑；`manc` 为 legacy 原型，首跑若失败由 Lead 决定适配/单列（不静默）。
- 单元测试：`bin:lanc` 68（含 19 个 DAP 纯 helper 单测、`find_tool`/`artifact_extension` 已分支）；其余 crate lib 纯 Rust → 直接跑。

### 1.3 工具清单（Linux 需安装/预检；详见 JSON `tools`）

| 工具 | 用途（测试） | Linux 建议 |
|---|---|---|
| `clang`、`ld.lld` | `lanc --run`/`build`/`test` 宿主链接；Man↔C 差分；目标机编译 | **LLVM 23.1.7 Linux 包**（与 Windows/release 同版；含全部工具）或 apt `clang lld llvm`（版本/名称风险） |
| `lld-link` | `checks.rs:6792` UEFI PE 链接 | LLVM 23.1.7 包自带；apt `lld` 的 unversioned `lld-link` 待验证 |
| `llvm-as`、`llvm-dwarfdump`、`llvm-readobj`、`llvm-readelf`、`llvm-nm`、`llvm-objcopy`、`llvm-objdump` | IR/DWARF/符号/section/反汇编/启动镜像断言；缺则相关测试跳过 | 同上（apt `llvm` 可能只装版本化名 → 需 preflight/验证） |
| `qemu-system-x86_64` | x86_64 内核/ISR/Cap/用户态/UEFI 启动 | `qemu-system-x86` |
| `qemu-system-aarch64` / `qemu-system-riscv64` / `qemu-system-riscv32` | 目标机运行（conformance/checks/target32 等） | `qemu-system-arm` / `qemu-system-misc` |
| OVMF/edk2 固件 | `checks.rs:6863` UEFI 真启动 | apt `ovmf`（`/usr/share/OVMF/`）+ 路径适配；否则预期 skip（Windows gate 已覆盖） |
| `sh`/`kill`/`taskkill` | `install_sh`（L2275）、进程树清理（L20-45 已 cfg 分支）；DAP 的 tasklist/taskkill/powershell 在 cfg(windows) 文件 | Linux 自带；无需改 |

## 2. Linux full 最小可执行定义（建议；交 Lead/主线评审；**未执行**）

### 2.1 v1（申请作为 L-01 的 GitHub Actions Linux full 验收目标）

1. **环境**：`ubuntu-latest`（x64）；Rust 1.100.1 固定；**LLVM 23.1.7 Linux 包**（推荐；与 Windows/release 同版，含 `clang/ld.lld/lld-link/llvm-as/llvm-dwarfdump/llvm-readobj/llvm-readelf/llvm-nm/llvm-objcopy/llvm-objdump`；~2GB，可缓存/自托管；若用 apt：须验证 unversioned 工具并 preflight）；QEMU `x86_64/aarch64/riscv64/riscv32`；`ovmf`（可选，UEFI 真启动）。
2. **preflight（fail-fast）**：`command -v` 断言上述工具（`lld-link`/`ovmf` 若要求 UEFI 覆盖则必装，否则列入 expected skip）；缺关键工具即失败，**不静默跳过**。
3. **主体**：`cargo test --workspace --no-fail-fast`（默认测试；DAP 107 已由 `#![cfg(windows)]` 排除；fuzz/stress 5 个 `#[ignore]` 不进默认）。
4. **Linux full 附加步骤（与 Windows gate 对齐的最小集）**：① 显式复跑 `checks.rs` 的 ignored 测试 `global_address_is_valid_at_runtime`（L5581；需 QEMU，串行）；② H1 结构 fuzz（小档/按 Lead 定）；③ H2 差分小档（夜间另计）；H3 夜间/发布前另计（`stress-h3-soak`）。
5. **证据**：job 日志 + test summary + **跳过/`跳过` 计数** + 工具版本 + commit/run id + 工件；作为 **Linux 宿主原生全量**证据（GAP-25/L-01），**不等于**真机/clean VM/Fedora/arm64/1.0 完成。
6. **最小适配（主线，预计小改）**：A-02（`cli.rs:1896-1907` demo.exe→host 产物名）、A-03（`checks.rs:1677-1678` 同样）、A-04（`checks.rs:3770-3800` PE 测试 `#[cfg(windows)]`）；A-05/A-06 UEFI 可先 skip；A-10/A-11/A-12 首跑确认。**合计预计约 1–3h 适配 + 首跑迭代**（相对/不写工期）。
7. **通过判据（L-01）**：Linux full job 在候选 commit C 上绿；DAP 107 为唯一预期 cfg 排除（+ 明确列出的 expected skip，如缺 OVMF）；无工具导致的意外跳过；`跳过` 行归档；独立评审/Lead 核对；GAP-25 其余项另行关闭。**在通过前：Linux 全量保持"未执行/未通过"；GAP-25 仍 PARTIAL（P0 不得 waiver）**。

### 2.2 Phase 2（v1 绿后）
- Linux ELF `-g` 可复现断言（替换/扩展 `conformance.rs:1537` 的 Windows-only 跳过）；Linux `fmt`/`clippy`（与 Windows gate 对齐）；conformance 报告在 Linux 的工件化；OVMF UEFI 真启动 Linux 适配（A-06）；H2/H3 夜间；PE↔ELF 等价覆盖（如 Linux 宿主 `link_section` ELF 断言）。

### 2.3 明确不在 Linux full v1（独立项目/后续/环境）
- **Linux DAP 后端**（`lanc dap` 需 ptrace 后端；`src/dap.rs:163-168` 明示只支持 Windows x64；107 tests 已排除）；
- PE/MSVC/PDB/`/Brepro`/`/debug` 专属断言（Windows gate 覆盖）；
- 真机/干净 VM/Fedora/RHEL/离线/Windows arm64/target 包 §18.4b（`ENV_BLOCKED`，另见环境清单）；
- macOS host；多机/多核性能。

## 3. 行号级适配/门控清单（静态核对；快照 HEAD `e45db80a`，行号随主线改动可能漂移；详见 JSON `adaptations`）

| ID | 文件:行 | 类型 | 建议（主线实施） |
|---|---|---|---|
| A-01 | `crates/lanc/tests/dap.rs:7`；`crates/lanc/src/dap.rs:163-168` | 已排除（Windows-only） | 保持 `#![cfg(windows)]`；DAP Linux 后端另立项；不写 Linux DAP 通过 |
| A-02 | `crates/lanc/tests/cli.rs:1896-1907` | 适配 | `demo.exe`/输出断言按 `cfg!(windows)` 取 `target/demo(.exe)`（同文件 L2387 等已有写法） |
| A-03 | `crates/lanc/tests/checks.rs:1677-1678` | 适配 | BOM 测试同样改 host 产物名（参考 L1311-1316） |
| A-04 | `crates/lanc/tests/checks.rs:3770-3800` | 门控/适配 | `link_section_survives_host_pe`（PE 语义）→ `#[cfg(windows)]`；Linux 由 `link_section_survives_freestanding_elf`（L3805）覆盖；可另加 Linux 宿主 ELF 断言 |
| A-05 | `crates/lanc/tests/checks.rs:6792-6858` | 工具 | `tier2_uefi_pe_link` 需 `clang`+`lld-link`+`llvm-readobj`；LLVM 23.1.7 包/预检；缺则 expected skip |
| A-06 | `crates/lanc/tests/checks.rs:6863-6938`（OVMF 路径 L6876-6878/6938） | 路径/门控 | Linux 探测 `OVMF_CODE*`/`OVMF_VARS*` 或 env；找不到则 expected skip（Windows gate 覆盖）；可 Phase 2 适配 |
| A-07 | `crates/lanc/tests/conformance.rs:1537-1540` | 已跳过 | `-g` 宿主可复现已非 Windows 跳过；Phase 2 可加 Linux ELF `-g` |
| A-08 | `crates/lanc/tests/conformance.rs:1482-1530, 1591-1660` | 首跑验证 | 宿主/ freestanding 两次构建同哈希在 Linux（ELF/ld.lld）是否成立；失败再按平台分支，不未跑先改 |
| A-09 | `crates/lanc/tests/checks.rs:14286, 14534` | 已门控 | Windows 大小写/重复条目测试已 `#[cfg(windows)]`；Linux 保持原样 |
| A-10 | `crates/lanc/tests/checks.rs:2036-2093, 13724-13728`；`cli.rs:1559,1671` | 首跑验证 | 以 `bin/lanc.exe` 名运行 ELF（预计可执行；D16 排除 self exe）；不稳则改 host 名 `bin/lanc` |
| A-11 | `crates/lanc/src/main.rs:1665-1668, 1683` | 首跑验证 | 非 Windows 宿主走 `ld.lld`（源码注明未在 Linux 实测）；`-g`/freestanding/target32/UEFI/`--emit-asm` 等路径需首跑 |
| A-12 | `crates/lanc/tests/checks.rs:2275-2370` | 首跑验证 | `install_sh_installs_and_uninstalls` 在 Linux 原生 `sh` 可用（预计通过） |
| A-13 | `crates/lanc/tests/checks.rs:5581` | ignored | `global_address_is_valid_at_runtime` `#[ignore]`；Linux full 需显式复跑（同 Windows gate） |
| A-14 | 全部测试 | 跳过审计 | 大量 `跳过：…` 在缺工具时仍 pass；Linux job 必须 preflight + 统计/上报跳过 + expected-skip 清单（DAP 107、`-g` 1、UEFI 若无 OVMF 等） |

其他：`checks.rs` 中 QEMU 测试 ~43（启发式，见 JSON markers/行号；缺 QEMU 跳过）；LLVM 工具测试 ~14；clang 直接对比 1（`slice_sum_matches_c` L7441；Linux clang 可用）；`boot.rs` 依赖 `clang/ld.lld/llvm-objcopy`（L87-96）与 QEMU x86_64；`symbols.rs` 依赖 `llvm-nm`/`llvm-readelf`；`real_bench.rs` 的 `find_clang` 有 `C:\Users\20823\llvm\bin\clang.exe` 兜底但 PATH 兜底可用（L40-60），`.exe` 临时产物名在 Linux 为 ELF 可执行，读 Windows RSS 报告仅契约测试（不是 Linux RSS 证据）。

## 4. 风险（相对优先级）与工作量

| 风险 | 级别 | 说明/缓解 |
|---|---|---|
| 测试集在 Linux 首轮**编译失败**（cfg/未用符号） | 高 | 先 `cargo test --workspace --no-run`/首轮定位；预计少量 cfg/警告（DAP 单测已静态核对不引用 gated 函数）；不改语义 |
| QEMU TCG（GHA 无 KVM）时序 | 高 | 首跑实测；QEMU 测试可独立 job/降并发（`--test-threads`）/按实测调超时；不预设改断言 |
| LLVM 工具/版本差异（Windows 23.1.7 vs apt 18/19；unversioned 名称） | 高 | **优先 LLVM 23.1.7 Linux 包**（同版）；或 apt + preflight 验证；缺工具失败/expected skip |
| 宿主链接路径（`ld.lld`）在 Linux 未实测（`-g`/freestanding/target32/UEFI/asm） | 中–高 | 首跑 conformance/boot/symbols/target32；按失败项分支/修复；Windows gate 不退化 |
| 硬编码 `.exe`/PE/OVMF 路径（A-02..A-06） | 中 | 小改/门控；PE/UEFI 可先 Linux skip |
| "绿"掩盖跳过（缺失工具仍 pass） | 中–高 | preflight + `跳过` 统计 + expected-skip 清单（A-14） |
| 旧原型 `manc`/`man-*` 在 Linux 的差异 | 低–中 | 随 workspace 纳入；首跑确认；legacy 问题由 Lead 决定适配/单列（不静默） |
| 并发/临时目录/进程清理差异（`%TEMP%`→`/tmp`、sweep、install_sh） | 中 | checks 已有 cfg(unix)/kill 分支；首跑确认；孤儿由测试/CI 超时处理 |
| job 时长/成本（Linux full + QEMU TCG；H2/H3 夜间另计） | 中 | 先测时长；拆 job/缓存；nightly 独立 workflow；不塞主线门 |
| 口径：把 Linux full 绿当 GAP-25 全关/1.0/真机全验 | 高 | Linux full 仅 Linux 宿主证据；其余项另行；不写已通过/已发布 |

**相对工作量（非工期承诺）**：A-02/A-03（S，约 0.5–1h；含回归）；A-04/A-05/A-06（S–M，1–3h）；A-14+Linux job（S–M，1–3h；CI 由主线/Lead）；首轮实跑+Linux 专属修复（M–L，未知，需实跑，预计数轮）；Linux DAP 后端/PE 等价/夜间全量（L，独立项目/分阶段，不在 v1）。

## 5. 下一步（恢复后；需 Lead/主线承接）

1. **主线**：按 §2/§3 实施 A-02..A-06（测试小改，不碰语义）；`cargo test --workspace --no-run`/首轮 Linux 实跑（在 GHA 或 Linux 宿主）；回填实际失败/跳过清单；评估 `C:\Users\20823\llvm` 同版 LLVM 23.1.7 安装方式（Linux 包/缓存）。
2. **Lead/主线**：新增 `ci` Linux full job（`ubuntu-latest`；工具安装/preflight/`cargo test --workspace --no-fail-fast`/ignored 复跑/H1-H2 小档/日志与跳过工件）；与 CI-R3/CI-R1 对齐；不占主线门。
3. **本线（恢复后）**：跟踪 Linux full 首跑结果，补 `跳过`/失败审计；更新 `verify-release-readiness`/`evidence-regen` 审计；F-01/F-05/F-06 完成后按窗口复跑审计；`verify-evidence-package-index` 维护；独立评审事实索引。
4. **用户/Lead 待决**：LLVM 版本选择（23.1.7 包 vs apt）；QEMU/UEFI（OVMF）是否 v1 阻断；Linux full 是否需要 `fmt`/`clippy` 对齐；`manc`/legacy 是否纳入 Linux full；是否接受 DAP 107 为 Linux 预期排除（Linux DAP 后端另行立项）；`-g` 可复现 Linux 扩展排期。

## 6. 诚实边界（未完成/未验证）

- **静态分析，未执行**：未跑 `cargo`/测试/QEMU/构建/VM/CI；所有"预计/首跑确认"未验证；分类为标记+人工核对近似；`tests` 数来自 `evidence-counts` Windows 快照（含 DAP 107；Linux 上 DAP 为 0）；**不写 Linux full 通过**。
- 未改测试/核心/CI；A-02..A-14 为**建议**，由主线实施；CI job 由主线/Lead 实施。
- 未覆盖：Linux DAP 后端、PE/MSVC 等价、真机/clean VM/Fedora/arm64/离线/target 包（环境仍 `ENV_BLOCKED`）。
- Linux full 通过 ≠ Gate-L 通过/1.0 完成/发布；GAP-25 P0 不得 waiver；**当前 GAP-25 仍 PARTIAL、Gate-L 未过、无发布**。
- **14:00 暂停**：本文件是 task-7 在途分析的可提交边界；Linux 实跑/首轮修复/适配实施/CI 落地留待晚上恢复后推进（未完成项见 §0.5/§5）。
