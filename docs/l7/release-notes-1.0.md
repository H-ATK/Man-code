# Man 1.0 发布说明（草案，冻结前随每轮更新）

> 本文件是 1.0 的**对外说明底稿**：计划、限制、waiver 都写在这里，发布时直接取用。
> 冻结前还不是最终版；状态日期 2026-12-12。

## 1. 版本与范围

- 语言：**Man**（编译器 `lanc`），edition **1**（`mans.toml` 只接受 `edition = "1"`）。
- 目标：Windows x86_64（Tier 1）、Linux x86_64（Tier 1）；aarch64 / riscv32 / riscv64 /
  thumbv8m / wasm32 / UEFI 见目标矩阵（`docs/l7/release-design.md`）。
- 工具链：`lanc`（编译/LSP/DAP/fmt/pkg/doc）、标准库、`mans.toml`/`mans.lock`。

## 2. 性能（22 对基准 vs `clang -O2`）

| 指标 | 值 |
|---|---|
| 中位 speed | **1.002** |
| ≥1.00 的项 | **14 / 22** |
| <0.95 的项 | **1（shifts，已 waiver，见 §2.1）** |

证据：`docs/l7/bench-2026-12-12-r51.md`（第 51 轮，达标门含边缘项复测）。

### 2.1 已批准的 waiver：`shifts`

- **现象**：`shifts` 微基准 Man 86ms vs C 66ms（speed **0.771**），其余 21 项 ≥0.966。
- **根因**（实测反汇编）：LLVM 后端的寄存器分配让 x 的依赖链变成 3 拍/迭代
  （`xorl %ecx,%edx` 后还要 `movl %edx,%ecx`），C 原地 `xorl` 是 2 拍。
  `--loop-vec-width 0`（85.8ms）与交换 `xor` 操作数（77.7ms）都试过，仍 <0.95。
- **影响**：只影响「移位 + 64 位掩码 + 累加」这类标量循环；不涉及正确性
  （退出码与 C 一致）。
- **批准**：用户 2026-12-12 按 OQ-17-01 批准；已进 `scripts\bench.ps1` 的
  `$Waivers = @{ shifts = 0.75 }`（下限 0.75）。
- **理由全文**：`docs/l7/waiver-shifts.md`。
- **复查条件**：L8 之后有 profile/计数器证据、或 LLVM 升级后重测；某轮 ≥0.95 就删掉条目。

## 3. 编译与体积（22 对 vs `rustc -O`）

| 指标 | 中位 | 最差 | 门限 |
|---|---:|---:|---|
| 编译时间 Man/rustc | **0.75×** | 1.03–1.12× | ≤2× |
| 二进制体积 Man/Rust | **0.901×** | 0.905× | ≤110% |

证据：`docs/l7/build-time-rustc-2026-12-12.md`，复现 `scripts\compile-bench.ps1`。

## 4. 安全与失败语义

- 安全子集内不存在 UB：溢出（F-4：`-O0` 检查 / `-O2` 有定义回绕）、除零、移位越界、
  数组越界、`f as iN` 的 NaN/越界全部走 panic 或显式诊断（`docs/l0/01-failure-model.md`）。
- `unsafe` 是能力边界：`asm!`、裸指针解引用、`static mut` 访问都要求 `unsafe`；
  user 域禁 `unsafe` 绕过（D39）。

## 5. 已知限制（发布时必须保留）

- **发布包未签名**（D48 裁决）：只提供 `SHA256SUMS` 与 SPDX SBOM，**不是签名**。
- `lanc dap` v1 只支持 Windows x64 的行断点/继续/单步/寄存器/单帧；
  **没有**局部变量、运行中 `pause`、多帧回溯。
- Linux 宿主的验收范围见 `docs/l7/acceptance-18.8.md`（安装/doctor/new/run/lsp/卸载；
  完整 `cargo test` 需要带工具链的 Linux 机器）。
- 安装器：Inno Setup 未编译、deb/rpm 未打包（本仓库机器缺工具），CI 矩阵文本未在 GitHub 实跑。
- 语言面：无泛型/trait/方法/切片/`String`/`?`/闭包（L8/L9 的 1.x 内容）。

## 6. 兼容性与迁移

- `edition = "1"` 是唯一接受的版本；未来 edition 2 由 `lanc migrate` 处理（未实现）。
- 诊断码是契约（18 章全表），JSON 诊断为 0 基行列 + UTF-16 列（对齐 LSP）。
