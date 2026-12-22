# Linux full v1 交接包：补丁建议 + GHA 草案 + preflight/skip audit + 审计快照（2026-12-22 晚）

> 角色：并行 AI-2 `verify-release`（task-7 恢复后交付，供主线 M-08/L-01 直接取用）。**全部为草案/建议；未改测试/核心/CI；未在 Linux/GHA 实跑**；不动 `.github/**`。
> 交接对象：主线（测试适配 A-02..A-06、GHA 落地/首跑）、Lead（决策/验收）、本线（审计/证据/追踪）。
> 依赖/边界：Linux full 走 **GitHub Actions Linux full**（`docs/l9.5/env-audit-and-ci-decision-2026-12-22.md`）；本机无 Linux 宿主；QEMU 本机可用但不作 Linux full；真机/clean VM/Fedora/arm64/离线仍 `ENV_BLOCKED`。

## 0. 交付清单（本线范围；只读/草案）

| 文件 | 用途 |
|---|---|
| `linux-test-portability-spike-2026-12-22.md` + `linux-test-portability-scan-2026-12-22.json` + `scripts/linux-verify-portability-scan.ps1` | 分类/行号/最小定义/风险（三期已交；测试文件自 `e45db80a` 未变，行号仍有效） |
| **`linux-test-portability-patch-proposals-2026-12-22.md`** | **A-02..A-06 精确 before/after 补丁建议**（+A-08/A-10/A-11/A-12 首跑验证项；A-01/A-07/A-09/A-13 保持；A-14 见脚本） |
| **`ci-linux-full-job-draft-2026-12-22.yml`** | **GHA job 配置草案**（独立 workflow 方案 A / 并入 ci.yml 方案 B；LLVM 23.1.7 + QEMU + OVMF + preflight + `cargo test --workspace --no-fail-fast -- --nocapture` + ignored 复跑 + skip audit + 工件） |
| **`scripts/linux-verify-preflight.sh`** | 工具 preflight（required fail-fast；optional `lld-link`/OVMF 警告；`--github-env` 导出 `MAN_OVMF_CODE/VARS`；不跑 cargo/QEMU） |
| **`scripts/linux-verify-skip-audit.sh`** | 日志跳过/覆盖审计（passed/failed/ignored、`跳过` 行、与 evidence-counts 覆盖差额、expected skip 清单；`--max-skip`/`--strict`） |
| `verify-release-readiness-2026-12-22-evening.json`、`verify-evidence-regen-plan-2026-12-22-evening.json`、`verify-install-artifacts(-stage)-2026-12-22-evening.json` | 17:22 只读审计快照（HEAD `d965d547`）：F 未落地/漂移/产物状态（见 §3） |
| `verify-evidence-package-index-2026-12-22.md`、`parallel-verify-requests-p3-2026-12-22.md` | 独立评审事实索引 + F/M/L/E 追踪（已按恢复更新） |

## 1. 主线执行步骤（建议顺序；细则见补丁文档）

1. **应用 A-02、A-03、A-04**（3 处小改；`cfg!(windows)` 分支保持 Windows 行为；本机 Windows 可 `cargo test -p lanc --test cli --test checks` 回归；门/锁规则照旧）。
2. **应用 A-06**（OVMF `find_ovmf()` + `-drive` 用探测路径；Windows 候选项与旧硬编码一致；Linux 命中 `/usr/share/OVMF/...` 或 `MAN_OVMF_*`）。
3. **GHA 草案**：Lead 定放置（独立 `linux-full.yml` 推荐 / 或 ci.yml 新 job）与触发/成本；主线落地；`scripts/linux-verify-preflight.sh`、`scripts/linux-verify-skip-audit.sh` 随同入库（若暂不入库，可在 GHA 里内联同逻辑——但建议入库可复现）。
4. **首跑**（GHA 窗口；不占本机/主线门）：看 preflight（required missing? `lld-link`? OVMF?）→ `cargo test --workspace`（编译/Linux 专属失败）→ skip audit（跳过/覆盖差额）→ ignored 复跑（QEMU smoke/H1）。
5. **首跑后修复**：按失败清单处理 A-05/A-08/A-10/A-11/A-12（先看日志再改；不弱化断言）；工具名/包名/OVMF 文件名不同则调 preflight 候选或安装包。
6. **回填**：实际工具版本/耗时/跳过/失败到主线台账 + 本交接文档（或另起 `linux-test-portability-handoff-*` 续篇）；本线更新审计/覆盖。
7. **通过判据（L-01）**：GHA job 全绿（cargo 无 failed；ignored 复跑通过）；preflight 无 required missing；skip audit 无异常覆盖差额、无超预期 skip（expected：`host_debug…` 1；缺 OVMF/lld-link 时 UEFI 测试）；记录 commit/run id/工具版本/跳过行；**独立评审/Lead 核对**。通过前 Linux 全量保持未执行/未通过；GAP-25 仍 PARTIAL。

## 1.5 主线 B4-R4 对照（`afd2f32f` 已提交；Linux 首跑 `d78d3c94` 未进测试阶段；新 run 待回填）

> 观察：主线 B4-R4 `afd2f32f`（2026-12-22；Windows 门 1749/0/6/146 行/912.6s + evidence OK）已含：
> `.github/workflows/ci.yml` 新增 `linux-full` job（+131 行；ubuntu + LLVM 23.1.7 + QEMU/OVMF + preflight fail-fast + `cargo test --workspace --no-fail-fast` + ignored QEMU/H1 + skip 审计 + 日志 artifact；**`continue-on-error: true` 观察期**）、
> `crates/lanc/tests/checks.rs`（A-03/A-04/A-06）、`crates/lanc/tests/cli.rs`（A-02）；Windows 测试数不变 1749。
> 即主线已直接采用 spike A-02/A-03/A-04/A-06 方向，并走 **方案 B（并入 ci.yml）**。
> **Linux 首跑（`d78d3c94` 回填）**：**未进测试阶段**——preflight 缺 `qemu-system-riscv64`/`qemu-system-riscv32`（只装 `qemu-system-misc` 不够；Ubuntu 24.04 需 **`qemu-system-riscv`** 包）；已修（apt 追加 `qemu-system-riscv`）；**新 run 待回填；Linux job 尚未绿、尚未跑测试**；`continue-on-error` 观察期不变。→ 工具包修正已同步本交接包草案（`ci-linux-full-job-draft` 的 apt 行加 `qemu-system-riscv`；`linux-verify-preflight.sh` 注释）。
> **Linux full 尚未通过**；本交接包/脚本作为对照与首跑审计，不重复实施。以下为**首跑前可关注的 3 点（建议，不阻塞）**：

1. **skip 可见性（A-14）**：主线 job 主跑为 `cargo test --workspace --no-fail-fast > linux-full-test.log 2>&1`（**默认 capture**），随后 `grep -c '跳过'` —— libtest 默认 capture 会吞掉通过测试的 `eprintln!("跳过：…")`，因此该计数大概率为 0，**不能证明无跳过**。建议：主跑加 `-- --nocapture`（本交接包草案做法；若日志过大可只对工具依赖 bin 做一次 nocapture 审计跑），或至少用 `scripts/linux-verify-skip-audit.sh` 的**覆盖差额**（passed+ignored vs evidence-counts：DAP 107 预期排除）作为补充信号；preflight 已做 required 工具 fail-fast（好）。
2. **UEFI 预期 skip 记录**：主线 preflight 对 `lld-link`/OVMF 只 `::warning`；首跑请把 `lld-link`/OVMF 是否存在、`tier2_uefi_pe_link`/`tier2_uefi_boots_in_ovmf` 是否跳过写入首跑记录（expected skip 清单）；如 Ubuntu OVMF 文件名不在候选内，可加 `MAN_OVMF_CODE/MAN_OVMF_VARS` env 回退（本交接包 A-06 建议含 env；`linux-verify-preflight.sh --github-env` 可探测）。
3. **观察期口径**：`continue-on-error: true` 合理（首跑未验证前不阻塞 Windows oracle）；但**绿 ≠ Linux full 通过**：需首跑后核对跳过/覆盖/耗时/工具版本、Lead/独立评审核对，再由 Lead 决定移除 `continue-on-error` 并计入 L-01/GAP-25；在此之前不写"Linux full 通过"。

> 主线另引用了 `docs/l9.5/linux-full-ci-job-2026-12-22.md`（观察时未见；以主线后续提交为准）；本交接包不替代主线说明文档；A-05/A-08/A-10/A-11/A-12 仍按 §6 首跑验证。

## 2. 预期 skip / 覆盖（首跑基线；由主线/Lead 核定后收紧）

- **DAP 107 tests**：`tests/dap.rs` `#![cfg(windows)]` → Linux 0 tests（预期 cfg 排除，不是 skip 行）；`lanc dap` 非 Windows 返回"只支持 Windows x64"（`src/dap.rs:163-168`）。
- **`host_debug_executable_build_is_reproducible`**：非 Windows 显式跳过（1；预期；Phase 2 可加 Linux `-g` ELF 可复现）。
- **UEFI**：`tier2_uefi_pe_link` 缺 `lld-link` 时跳过；`tier2_uefi_boots_in_ovmf` 缺 OVMF 时跳过（A-06 + preflight 后应能跑；若 OVMF 文件名不同/不想 v1 阻断 → 记录 expected skip）。
- **fuzz_h1(2)/fuzz_h2(2)/stress_h3(1)**：`#[ignore]`，不进默认；GHA 显式跑 QEMU smoke + H1 120；H2 夜间/发布前另跑（非 v1 阻断）；H3 夜间/发布前。
- **其他 `跳过：没有 <工具>`**：preflight 通过后应≈0；若出现，核对 PATH/`MAN_LLVM`/QEMU 包，不当作通过。
- 覆盖差额：`evidence-counts` 快照（`e143a7c4`：tests 1753、ignored 6；含 DAP 107）→ Linux 期望 `passed+ignored` 约 `1753-107-cfg-windows少量/树漂移`；`linux-verify-skip-audit.sh` 用 `expected_min=snapshot-107-20` 作下限告警（首跑后按实际基线收紧）。**实际数字以首跑日志为准，不手写**。

## 3. 17:22 只读审计快照（恢复后、修复前；HEAD `d965d547`；未跑 cargo/QEMU/VM）

> 命令：`scripts\verify-release-readiness.ps1 -Json docs\l9.5\verify-release-readiness-2026-12-22-evening.json`；`verify-evidence-regen-plan.ps1 -Json …-evening.json`；`install-verify-artifacts.ps1 -Json …-evening.json`（+`-PackageDir dist\stage`）。只读；不抢门。

- **F-01/F-03/F-05/F-06（17:22 快照：尚未落地；17:57 post-F-01 更新见下条）**：`dist` 最近提交仍为修复 AI 290/287（无 F 修复提交）；`install-verify-artifacts` 对 `dist/out` 仍 **8 findings**（full/portable 与 sums 不符、commit 旧、SBOM/旧 LICENSE=MIT、Inno 未列）；`dist/stage` 仍 **3 findings**（旧 MIT、SBOM MIT、commit `9ccf705`）；`license_sbom.mismatch=true`；`artifacts.sums_consistent=false/stale=true`。→ **F-01 优先**（修复已恢复）；F-01 完成后本线复跑 `install-verify-artifacts` + `verify-release-readiness` 核 `license_sbom`；F-03/F-05/F-06 需候选资产+窗口。
- **F-01 已提交 `0ad68c9d`（修复 AI 463；SBOM/RPM/夹具/本地 stage 许可统一 MITNC）+ 证据 `docs/l6/repair-463-f01-release-license-mitnc-2026-12-22.md`/`repair-index-463-502.md`/acceptance §0.4；本线 17:57 复核（`*-postf01.json`；HEAD `cd285e26`）**：`license_sbom.mismatch=False`；`REL-01` DEFECT→**EVIDENCE_PRESENT**（DEFECT 5→4；EVIDENCE_PRESENT 0→1）；`dist/stage` license/SBOM MIT findings **清零**（残余 = `file-hash-mismatch` LICENSE/sbom.spdx.json + commit `9ccf705` → **F-03 重建/重生成 manifest**）；`dist/out` 旧 zip 仍 **8 findings**（旧 MIT/SBOM/sums/commit、Inno 未列）→ **F-03 重建前不是有效候选资产集**；`EV-SBOM-LICENSE` 仍 MISSING（待 F-03 后重生成）；`REL-02` 仍 DEFECT；F-02/F-04/F-05/F-06/F-07 待。**事实结论：F-01=许可/元数据修复已在源码+本地 stage 落地（有提交+证据）；旧资产 hash/sums/commit/MIT 与 `EV-SBOM-LICENSE` 属 F-03 重建范围；F-01 关闭由 Lead/修复确认，F-03 保持开放直到重建+证据；不替 independent-review 下结论。**
- **M-02 已落**（B4-R3 `e7249d7e`）：manifest grammar `69` 规则/`95` 样本、groups `226`、tests `1749`、conformance `108+118=226`、报告 commit 标 stale；**M-01 证据重生成仍未做** → readiness drift 10 条（含 grammar 69/95 vs 报告 65/77；conformance `4dd21e9`；real-bench/linux-audit `30c05ef6`；elf `cde047e`；h3/h2 日期；manifest commit `66f84b78` vs HEAD）；EV 计划 drift 8 条（groups 已对齐）；14 项中 stale 12 + missing 2（`EV-H3-OVERNIGHT`/`EV-SBOM-LICENSE`）。
- **R-06 已落**（`66f84b78`）：check.ps1 新 blocking Step + ci.yml Windows step；CI 实跑待回填。**Linux full job 未落/未跑**（本交接包为草案）。
- **readiness 汇总**：31 项：EVIDENCE_PRESENT 0 / PARTIAL 17 / MISSING 2 / ENV_BLOCKED 6 / BLOCKED 1 / DEFECT 5（`GL10-S4`/`GL11D-06`/`REL-01`/`REL-02`/`REL-06`）；Gate-L `NOT_PASSED`；P0 GAP-25/07/03 PARTIAL；GAP-31 OPEN；`release_gate_ready=false`。
- **独立评审**：`bf31096b` 已提交（`independent-review` 报告/发现；结论/级别/处置归评审员与 Lead；本线只提供事实索引、不代读/不代判/不改其文件）。

## 4. 需 Lead/用户决策（本阶段新增/保留）

- **新增（spike/handoff 触发）**：① LLVM 版本：**LLVM 23.1.7 Linux tar.xz（推荐，同 Windows/release；~2GB/下载）** vs apt clang/llvm（快但版本/工具名风险）；② UEFI：`lld-link`/OVMF 是否 v1 阻断（建议：不阻断；缺则 expected skip，后续补）；③ GHA 触发/成本：独立 workflow 仅 main+dispatch vs 每 push/PR；④ `--nocapture` 主跑（skip 可见 vs 日志大小）由主线首跑决定；⑤ H2/H3 是否进 Linux full v1（建议：不进；夜间另跑）；⑥ `manc`/legacy 是否纳入 Linux full；⑦ 接受 DAP 107 为 Linux 预期排除（Linux DAP 后端另立项）；⑧ Linux `fmt`/`clippy` 是否 v1（建议 Phase 2）；⑨ Linux `-g` ELF 可复现是否 v1（建议 Phase 2）。
- **保留**：L-03（GL-11d 真机/后置项口径）、L-04（发布检查表签核 owner）、L-06（环境提供）、L-07（证据重生成窗口/执行人）、L-08（`dist` 归属）、L-09（checklist 定稿）、L-10（破坏性故障注入窗口/P0/回滚定义）、L-11（arm64/target/§18.8 平台项范围）。
- **E**：E-14（证据重生成窗口）是 M-01 前置；E-13（故障注入环境）；E-01..E-12 环境仍 `ENV_BLOCKED`（真机/clean VM/Fedora/离线/arm64 等）。
- **L-01/L-02/L-05 已按 Lead 决策**（GHA Linux full + spike；独立评审已派并出报告；CI 增项批准、R-06 已落）。

## 5. 本线未完成/下一步（恢复后继续）

- **未做**：Linux/GHA 实跑（需主线/Lead 落地 job 后；本机不可）；F-01/F-03/F-05/F-06 复核（待修复提交后按窗口只读复跑）；M-01 证据重生成（待候选冻结/窗口）；A-02..A-06 实施（主线测试范围）；独立评审事实索引后续补充（评审员提问/新事实）；`conformance-report`/`real-bench` 等报告重生成。
- **本线可做的下一步**：F 修复提交后立即复跑 `install-verify-artifacts`/`verify-release-readiness` 并更新事实索引/P3；首跑后审计日志/跳过/覆盖并更新本交接包；维护 `verify-*`/`release-*`/`parallel-verify-*` 快照；按 Lead 窗口协助（不抢门、不跑 cargo 除非明确窗口/owner）。
- **诚实边界**：未宣称 Linux full 通过；未宣称 Gate-L 通过/1.0 完成/发布；未把未执行环境写通过；GAP-03/07/25（P0）不得 waiver（当前 PARTIAL）；A-05/A-06 的 `lld-link`/OVMF 包名、`--nocapture` 日志、QEMU TCG 时序均**待首跑验证**；`scripts/linux-verify-*.sh` 为草案（未在 Linux 执行；Windows 上仅做 bash 语法核对，若可用）。
