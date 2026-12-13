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

- 安全子集内不存在 UB：溢出（D70：所有 -O 级别检查；`unchecked` 假设不溢出；`Wrapping<T>` 回绕）、除零、移位越界、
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

---

## 9. 现状快照（2026-12-12 第 57 轮，随每轮更新）

| 项 | 事实 | 证据 |
|---|---|---|
| 测试 | `scripts\check.cmd` **exit 0 / 935 条** | 本机 |
| 性能门 | 中位 **1.001**；唯一 <0.95 是 shifts 0.766，**已批准 waiver**（下限 0.75） | `bench-2026-12-12-r51.md`、`waiver-shifts.md` |
| 编译/体积 | 22 对 rustc：编译中位 **0.75×**、体积中位 **0.901×** | `build-time-rustc-2026-12-12.md` |
| Windows | 全功能（含 dap v1、便携包、doctor D1–D16） | `acceptance-18.8.md` |
| Linux | QEMU+Alpine：CLI/doctor(含 LSP)/`--check`/`--emit-ir`/`fmt`/`lanc build`+运行/`install.sh` 往返/deb 安装卸载 **全过** | `linux-host-smoke-2026-12-12.md`、`deb-packaging-2026-12-12.md` |
| 产物分发 | 滚动预发布 `dev-latest`：portable.zip + `man-lang_0.1.0_amd64.deb` + SHA256SUMS | `publish-artifacts.ps1` 实跑 |
| 签名 | **不签名**（D48）；sha256/SBOM 不是签名 | 本文件 §4 |
| CI | `.github/workflows/ci.yml` **未实跑**（本机无 docker/act/WSL 发行版） | `ci-verification-2026-12-12.md` |
| 未做（1.x） | rpm、coverage-guided fuzz、Debian 原生宿主不带 force 安装、Linux 全量测试口径（OQ-17-04）、fuzz 口径（OQ-17-05） | `freeze-gaps-2026-12-12.md` |

## 10. 1.0 冻结记录（2026-12-12；2026-12-13 按 D70 重开）\n\n> **D70 重开**：F-4 改为默认全检查，P0-26 待实现；本节冻结记录降为历史，不作为当前发布承诺。

**冻结性质**：带 waiver 的 1.0 冻结（不是所有环境项全绿）。OQ-U-01/02/03 已裁决。

**支持的安装面**（均在该提交上真跑过，命令与证据见下）：

| 平台 | 形式 | 证据 |
|---|---|---|
| Windows x86_64 | 便携包 zip（**slim**：依赖系统 LLVM，按 D53 标 **developer preview**） | `docs/l7/acceptance-18.8.md`（#10/#13/#15 PASS） |
| Linux x86_64 | `install.sh` 安装/卸载（**slim**，同上） | `docs/l7/linux-host-smoke-2026-12-12.md` §6（EXIT=0 往返） |
| Linux x86_64 | deb 包（**slim**，同上） | `docs/l7/deb-packaging-2026-12-12.md`（dpkg 真装真跑真卸） |

**1.0 不含（列 1.x，各有触发条件）**：Inno/MSI 安装器、rpm、VM/arm64 安装验收、
GitHub Actions 实跑（`ci.yml` 文本已写、静态校验通过，**未实跑**，不得写"CI 通过"）。

**已知限制**：`shifts` 性能项按 OQ-17-01 waiver（下限 0.75）；Linux 全量测试按 OQ-U-01
保持 Windows-only（1.x 移植）；coverage-guided fuzz 列 1.x（OQ-U-02）；
**不签名**（D48，SHA256/SBOM 不是签名）。

**门禁记录**：冻结基准代码树 `b512603`；`scripts\check.cmd` **exit 0 / 935 条**；
`git status --porcelain` 为空。证据索引：`docs/l7/freeze-checklist.md` §5/§6。

## 11. D53 口径更正（2026-12-12，规划更新后复核）

**D53**：语言安装器**默认 full 自包含**（私有 LLVM/LLD 到 `MAN_HOME/lib/man/llvm`，带 std/sysroot/CRT）；
17 章 **P-9** 明确：1.0 若只发 slim（依赖系统 LLVM），只能标 **developer preview**；
**full 自包含安装器完成前，不得宣称"开箱即用/生产"**。

**当前仓库事实（未做 D53）**：
- `dist/package.ps1` 仍只打 **slim**（不打包 LLVM/LLD；注释里写明"Intentionally NOT done"）；
- `find_tool()` 只查 `PATH`（**没有** `MAN_LLVM` → `MAN_HOME/lib/man/llvm/bin` 的查找顺序）；
- 所以本文件 §10 的安装面全部是 **slim 包**，按 P-9 标 **developer preview**。`find_tool` 的 D53 查找顺序（`MAN_LLVM` → `MAN_HOME/lib/man/llvm/bin` → `PATH`）**已于 2026-12-12 实现**（含 3 条回归测试）；缺的是 **full 包体本身**（LLVM/LLD/sysroot/CRT 打包 + 干净 VM 验收）。

**结论**：1.0 冻结是"**slim + waiver 的开发者预览冻结**"，不是"生产就绪"；
D53 的 full 自包含安装器（私有 LLVM/LLD + sysroot/CRT + 干净 VM 验收）列为 1.x 首要任务。
