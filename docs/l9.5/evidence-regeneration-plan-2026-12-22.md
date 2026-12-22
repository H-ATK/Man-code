# 证据重生成计划（候选 commit 证据包；2026-12-22 草案）

> 角色：并行 AI-2 `verify-release`（task-3 二期）。**只计划，不执行**：不抢门、不跑 cargo/构建/QEMU/VM、不覆盖主线证据文件；本线本轮未重生成任何证据（只读审计/计划脚本除外）。
> 触发：首期审计 `REL-06`/`GL11D-06` 发现**证据过期 + 元数据漂移**（`verify-release-readiness` 审计 11 条 drift；`verify-evidence-regen-plan` 当前口径 9 条 drift——两者范围不同，以各自 JSON 为准）；`GL09-09`/`GL10-S3`/`GL11D-05/06` 依赖候选 commit 新证据。
> 机器可读计划：`scripts/verify-evidence-regen-plan.ps1` → `docs/l9.5/verify-evidence-regen-plan-2026-12-22.json`（14 项：过期/缺/待重生成；含命令/依赖/耗时/owner/断言/顺序；`-Execute` 拒绝）。
> 关联：`release-checklist-2026-12-22.md`（R-01..R-04/R-08/R-13）、`ci-gap-recommendations-2026-12-22.md`（CI-R1/R2/R8）、`release-independent-review-plan-2026-12-22.md`（候选证据包是评审对象）、`parallel-verify-requests-p2-2026-12-22.md`（M-01/M-02/M-07、E-11/E-14、F-01/F-03/F-05）。

## 0. 结论摘要

- **当前状态**：`conformance-report`（`4dd21e9`/2026-12-20）、`real-bench*`（`30c05ef6`/2026-12-21）、`linux-host-audit`（`30c05ef6`）、`linux-elf-repro`（`cde047e`/2026-12-15）、`h3-soak`（2026-12-21）、`h2-nightly`（2026-12-20）**全部早于当前树**；`manifest` 的 grammar/rules/samples/groups/linux_elf_repro 与报告不一致；`dist/out` 旧产物与 sums 不一致；SBOM/许可旧 MIT。→ **不能作为候选发布证据**。
- **目标**：在候选 commit C 上重生成"候选证据包"，满足 `evidence-regeneration-plan` 的验收断言（报告 commit==C、计数一致、drift 清零、独立评审、clean env、P0=0）。
- **当前窗口**：主线 B4-R2/后续轮可能正在进行（门/锁期间只读）；**重生成需要 cargo/构建/QEMU/夜间窗口** → 必须由 Lead 协调候选冻结与窗口（E-14）；本线只做只读项（linux-host-audit、verify-release-readiness、install-verify-artifacts 审计），不抢门。
- **完成判据**：`verify-evidence-regen-plan` 的 `stale_count=0`、`consistency_drift=[]`；`verify-release-readiness` 无 `DEFECT`（或剩余 DEFECT 有 owner 处置）；独立评审完成；发布检查表 R-01..R-16 签核。

## 1. 需重生成/刷新的证据清单

> 逐项字段（命令/依赖/耗时/owner/输出）以 JSON 为准；下表为摘要。耗时只写证据里**真实记录过**的值；未记录写"未记录"。

| ID | 证据（输出） | 生成脚本 | 当前 commit/日期（快照） | 状态 | 依赖 | 已记录耗时 | Owner |
|---|---|---|---|---|---|---|---|
| EV-CONFORMANCE | `docs/l9.5/conformance-report.json` | `scripts/conformance-report.ps1` | `4dd21e9` / 2026-12-20T21:57 | STALE | cargo+LLVM/clang+QEMU（目标机 15 次） | wall 284.6s（conformance 段 274.65s） | 主线 |
| EV-REALBENCH-DEBUG | `docs/l9.5/real-bench-report.json` | `scripts/real-bench.ps1`（`MAN_LANC=target\debug\lanc.exe`） | `30c05ef6` / 2026-12-21T00:30 | STALE | cargo build（debug）+ clang 对照 | 未记录 | 主线 |
| EV-REALBENCH-RELEASE | `docs/l9.5/real-bench-report-release.json` | `scripts/real-bench.ps1`（release 编译器） | `30c05ef6` | STALE | `cargo build --release -p lanc` + clang | 未记录 | 主线 |
| EV-H3-SOAK-1 | `docs/l9.5/h3-soak-report.json` | `scripts/stress-h3-soak.ps1 -Iterations 5 -Scale 1.0` | 2026-12-21T07:22（无 git_head） | STALE（日期旧） | cargo build（debug）；H3 不进 check.cmd | 32.14s | 主线 |
| EV-H3-SOAK-2 | `docs/l9.5/h3-soak-report-scale2.json` | `scripts/stress-h3-soak.ps1 -Iterations 3 -Scale 2.0` | 2026-12-21T07:23 | STALE | 同上 | 33.29s | 主线 |
| EV-H3-OVERNIGHT | `docs/l9.5/h3-soak-night.json`（未生成） | `scripts/stress-h3-soak.ps1 -Hours 8 -Scale 1.0` | — | MISSING（未跑） | 过夜窗口（~8h） | 未跑 | 主线 + Lead 窗口 |
| EV-H2-NIGHTLY | `docs/l9.5/h2-nightly-<date>.json` | `scripts/fuzz-long.ps1 -H2SeedBase <新基>` | 2026-12-20（单批 30 例） | STALE（需多批/新基） | cargo + clang；~10min/批 | 642.3s/批 | 主线 + Lead 窗口 |
| EV-ELF-REPRO | `docs/l9.5/linux-elf-repro.json` | `scripts/linux-elf-repro.ps1 -RunSmoke` | `cde047e` / 2026-12-15T19:43 | STALE（很旧） | cargo + musl target/rust-lld + QEMU/Alpine | build1 13.64 + build2 13.41 + smoke 53.49s | 主线 |
| EV-LINUX-AUDIT | `docs/l9.5/linux-host-audit.json` | `scripts/linux-host-audit.ps1` | `30c05ef6` / 2026-12-21T01:16 | STALE | 只读（无 cargo） | 未记录（秒级） | **本线**（只读可重跑） |
| EV-COUNTS | `docs/l9.5/evidence-counts.json` | `scripts/evidence-counts.ps1 -Update` | `e143a7c4` / 2026-12-22T13:21 | STALE | cargo（`--list`）；测试稳定后 | 未记录 | 主线 |
| EV-MANIFEST | `status/manifest.json` 字段 | 主线手动/脚本 | manifest.commit `a76930d7`；grammar 64/26、groups 211 | STALE/漂移 | 依赖 conformance/elf/counts | — | 主线 |
| EV-ARTIFACTS | 候选资产集 + `SHA256SUMS*` | `dist/package.ps1 -Full`（候选 C）；`install-verify-artifacts.ps1 -Strict` 审计 | `dist/out` 旧（2026-12-12/13） | STALE | cargo build release + LLVM bin + 上传（网络） | 未记录 | 修复/发布线 |
| EV-SBOM-LICENSE | 新产物/SBOM 许可 MITNC | `dist/sbom.ps1`、`dist/linux/make-rpm.py` 修正后重打包 | 旧 MIT | MISSING（F-01） | 代码/脚本改动 + 重打包 | — | 修复/发布线 |
| EV-VERIFY-AUDIT | `docs/l9.5/verify-release-readiness-<日期>.json` | `scripts/verify-release-readiness.ps1` | `30b947d8` / 13:04 | STALE | 只读 | 秒级 | **本线** |

> 注：表中 commit/日期取自 `verify-evidence-regen-plan-2026-12-22.json` 的实际读取值（快照 HEAD `008a7da8`，B4-R2 收口后；以重跑为准）；`EV-LINUX-AUDIT`/`EV-VERIFY-AUDIT` 本线可只读重跑；其余主线/修复产物**本线不覆盖**（除非 Lead 明确窗口与 owner 转移）。

## 2. 候选 commit 证据包（定义与验收断言）

**定义**：候选 commit C（Lead/主线确定；`git rev-parse HEAD` 与 tree 记录）+ 以下**全部**在 C 上生成/绑定的证据与资产：

1. `conformance-report.json`（完整 conformance/差分/探针/文法/目标机）— `commit==C`（或 M-07 后 `candidate` 校验）。
2. `real-bench-report.json` + `real-bench-report-release.json` — `git_head==C`/`candidate`；`all_checksum_match=true`。
3. `h3-soak-report*.json`（短；过夜 `h3-soak-night.json` 如做）+ `h2-nightly-*.json`（多批/新种子基）。
4. `linux-elf-repro.json`（`equal=true`+smoke）、`linux-host-audit.json`（`git_head==C`）。
5. `evidence-counts.json`（tests 与 manifest 一致；逐二进制声明核对）。
6. `status/manifest.json` 与上述报告一致（grammar rules/samples、groups total、linux_elf_repro、report 指向；tests/round/updated_at）。
7. 候选资产集（full/portable/deb/rpm/Inno/tar + `SHA256SUMS`/`SHA256SUMS-linux`）+ `release-provenance.json`（F-05，若有）+ `install-verify-artifacts -Strict` 审计 OK；SBOM/许可=MITNC。
8. `verify-release-readiness` 复跑（本线）：`drift=[]`、`DEFECT` 清零/有 owner 处置、`release_gate_ready` 按实际（Gate-L 未过则仍 false）。
9. 独立评审报告（审计级；`release-independent-review-plan`）+ 发现处置。
10. clean VM/Fedora/clean Linux/离线/升级回滚 证据（或如实标未验/阻塞；不影响"证据包自洽"，但影响发布签核）。
11. 发布前检查表逐项签核（Lead/用户）。

**验收断言**（完整列表见 JSON `assertions`）：
- 报告/证据 `commit`/`git_head`（或生成日期对应树）== C；C 后无 `crates/`/`tests`/证据脚本变更；
- `conformance-report`: `status=ok`、`tests_failed=0`、计数与报告一致、`commit==C`；
- `real-bench`: `all_checksum_match=true`；`median_definition`/样本/RSS 齐全；`git_head==C`；
- H3/H2：报告/日志归档；失败如实记录；过夜/多批如未做→如实标未跑（不写通过）；
- `linux-elf-repro`: `equal=true`+smoke；`commit==C`；`linux-host-audit`: `git_head==C`，Linux 全量仍如实未执行；
- `evidence-counts` 与 `manifest.tests` 一致；`manifest` 字段与报告一致；
- `verify-release-readiness`: drift 为空、无 stale DEFECT（或剩余有 owner/处置）；
- SBOM/许可=MITNC；候选资产与 sums 一致；`install-verify-artifacts -Strict` OK；
- 独立评审（审计级）覆盖 C；发现闭环；
- clean env/故障注入：执行并回填或如实标未验；
- 发布检查表逐项 owner/证据/状态/阻塞/签核；P0=0 或如实未过；发布说明不写"已发布/可用/真机全验"。

## 3. 依赖与窗口

| 类别 | 需求 | 说明 |
|---|---|---|
| 候选冻结 | Lead/主线确定 C；之后不改代码/测试/证据脚本（文档/并行 AI 非证据文件除外，但报告绑定 C） | 若 C 后代码变化 → 重生成 |
| 门/锁 | **不并发主线全量门**；按 D91 同一时间只允许一个 `check.cmd`；重生成前确认无 `check.cmd`、按需抢 `ai-write.lock`；用后释放 | 本线只读项不需要锁；涉及 cargo/构建/写入主线证据的由主线/Lead 安排 |
| 工具链 | Windows x64 + Rust 1.100.1 + LLVM 23.1.7（clang/lld/llvm-as/llvm-dwarfdump）+ QEMU x86_64 + Alpine ISO/boot + `x86_64-unknown-linux-musl` target + rust-lld | 现有证据均在 Windows 宿主；`linux-host-audit` 记录 QEMU 可用、WSL/Docker 不可用 |
| 时间 | 短窗口（conformance+real-bench+H3 短+elf-repro+counts ≈ 分钟级~十余分钟，按记录值）；过夜窗口（H3 `-Hours 8`、H2 多批） | 过夜可与发布准备并行但**不与主线门并发**；夜间任务不进 `check.cmd` |
| 网络/凭据 | LLVM/QEMU/资产下载（如缺）；`gh`/token 核验 live CI/release（E-11） | 本机无 gh/token |
| 环境 | clean VM/Fedora/clean Linux/离线/破坏性演练（E-01..E-03/E-06/E-13）；独立评审环境（E-15） | 不属于证据"重生成"脚本，但属候选证据包/发布签核 |
| 归属 | 主线证据文件（conformance/real-bench/H3/H2/elf-repro/counts/manifest）由主线/Lead 安排；本线只读项 `linux-host-audit`、`verify-release-readiness` 可重跑；本线不覆盖主线文件 | 见 JSON `ownership` |

## 4. 与主线协调的顺序

> 与 JSON `sequence` 对应（10 步）；要点如下：

1. **候选冻结**：主线在最终收口（B4 末轮/Lead 指定 RC）确定 C；Lead 记录 commit/tree；C 后不再改代码/测试/证据脚本。
2. **窗口**：Lead 宣布"证据重生成窗口"（门后/锁空闲；不会与主线门并发）；主线/本线按 owner 执行；本线不抢锁、不跑 cargo。
3. **主线**：测试/门 → `evidence-counts -Update`；`conformance-report`；`real-bench` debug+release；记录命令/耗时/失败（不挑结果）；可参考 CI-R2/CI-R1（CI 化建议）。
4. **本线（窗口内）**：`linux-host-audit`；`linux-elf-repro -RunSmoke`（如需本线跑需 Lead 明确窗口/owner）；H3 短 soak（如需本线跑同）；`install-verify-artifacts` 审计候选资产；`verify-release-readiness` 复跑 → 输出 drift/缺陷。
5. **夜间**：H3 `-Hours 8`、H2 多批/新种子基（主线 + Lead 窗口；失败如实归档）。
6. **主线**：刷新 manifest（M-02）并提交证据/状态。
7. **本线**：在最终 HEAD 复跑 `verify-release-readiness`/`verify-evidence-regen-plan` → 断言 `stale_count=0`/`drift=[]`；更新 `release-checklist` 状态（R-01..R-04 等）。
8. **并行**：F-01..F-07（发布线/修复）、独立评审（L-02/E-15）、环境类（E-01..E-03/E-06/E-13）。
9. **Lead/用户**：发布前检查表签核；发布决定；发布后验证（§checklist R-16）。
10. 若候选 C 变化：证据失效 → 增量/重新生成并复评/复签。

**禁止**：在主线门期间跑 cargo/构建/QEMU；未报窗口就抢锁/改主线证据；用旧 commit 报告冒充候选；挑失败样本/挑结果；把未跑项写通过；本线直接改主线证据文件（除非 Lead 明确转移）。

## 5. 风险与处置

| 风险 | 处置 |
|---|---|
| 候选冻结后仍有代码/测试改动 → 证据失效 | 冻结规则 + 报告绑定 C + 复跑 `verify-evidence-regen-plan` 检查 drift；改动则重生成 |
| 重生成 flaky（网络/LLVM 下载/H3 预算/real-bench 噪声） | 记录失败并重跑；不挑；H3 慢机预算风险见下；real-bench 单机/噪声已在报告披露（不宣称全面超越） |
| H3 过夜/CI 时长 | 先 `-Hours 1` + 周末/独立机器 `-Hours 8`；夜跑失败即记录；不与主线门并发 |
| Linux 全量不可得 | 如实标未执行；L-01 决策/里程碑；不得把 `linux-host-audit` 当 Linux 全量通过 |
| 证据文件/报告被本线误改 | 本线不覆盖主线文件；只读；JSON `ownership` 标明 |
| 元数据再次漂移 | `verify-evidence-regen-plan` + `verify-release-readiness` 复跑；CI-R6/R8（M-07）持续核对 |
| 过夜窗口与主线门冲突 | Lead 统一排期（E-14）；nightly 放独立 workflow/机器（CI-R1） |

## 6. 复现/检查命令

```powershell
# 只读计划与新鲜度（不跑 cargo/构建/QEMU；-Execute 拒绝）
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-evidence-regen-plan.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-evidence-regen-plan.ps1 -CandidateCommit <8sha>
# 只读发布准备度（含 drift/artifacts/license；不跑环境）
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-release-readiness.ps1
# 候选资产审计（干净 VM 前；期望 verdict=OK）
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\install-verify-artifacts.ps1 -ArtifactsDir <资产目录> -ExpectCommit <8sha> -Strict
```
（重生成命令见 §1 表与 JSON `items[].regen_command`；**本线未运行重生成**。）

## 7. 诚实边界

- 本文件是**计划**；**未重生成任何证据**；`stale_count`/`drift` 是当前快照，不是完成状态；`-Execute` 未实现（拒绝）。
- 未执行任何 cargo/构建/QEMU/VM/环境类验收；未运行过夜 H3/H2；未改主线证据/候选资产/SBOM。
- 不宣称 Gate-L 通过/1.0 完成/发布；P0 GAP-03/07/25 不得 waiver；候选证据包就绪 ≠ 发布就绪（还需独立评审、clean VM/Fedora、检查表签核、发布决定）。
- 本线可配合复跑只读审计/整理原始日志；重生成执行/owner 以 Lead 窗口与主线为准（L-07/E-14/M-01）。
