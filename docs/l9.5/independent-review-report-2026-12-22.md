# 独立评审报告：Gate-L / 1.0 就绪度与证据（L2 受限只读；2026-12-22）

> 评审员：独立评审 AI `independent-review`（`task-6`；用户 2026-12-22 批准“再派一只”，L-02）；向 Lead/用户报告。
> 评审对象：2026-12-22 当前树（HEAD `480a2aec` + 未提交 WIP；B4-R2 全量门进行中）；证据/状态/声明见 §0/§8。
> 关联：计划 `docs/l9.5/independent-review-plan-2026-12-22.md`；机读发现 `docs/l9.5/independent-review-findings-2026-12-22.json`；被审对象为 `status/manifest.json`、`HANDOFF.md`、`规划清单/Man三环Gate清单.md`、`设计文档/17/18/22`、`docs/l9.5/*`、`dist/**`、`.github/workflows/*`、`dogfood/**`、`docs/manual/**`。
> **最终结论（先说）：Gate-L 未过；1.0 未完成；不满足发布/验收条件；无正式发布。** 本报告不是 Gate-L 通过/发布声明，不替代 Lead/用户决定，不替代 P0 关闭证据/环境实跑/外部 L3 评审。

---

## 0. 快照、独立性与本次评级

### 0.1 快照（评审窗口 2026-12-22 13:27–13:52 +08:00）

| 项 | 值 |
|---|---|
| HEAD（评审期终点/提交时） | 快照 `e83d78a7`（13:48，docs-delivery 三期）；提交前复核 `e45db80a`（`fd97a71b` Lead 验收+**18 §1 25→32**+NPU/GPU/L10 清理；`431fcf93` F-05..F-07 待修；`e45db80a` 14:00 暂停）；**提交时 `45c11e59`**（B4-R3 收口：`66f84b78` R-06 最小 CI 接入 + M-02 manifest 刷新；`e7249d7e` 状态收口；`06970eb3` D104 NPU 设计；R3 收口后暂停、不自动开 B4-R4）；更早为 `8951e5c3`、`008a7da8`、`a76930d7`、`480a2aec`、`7a4fc56e`/`e143a7c4` |
| 代码基线 | `a76930d7`（B4-R2 收口；此前 `0f19c1d7` B4-R1）；`status/manifest.json` 已随 `008a7da8` 更新：tests=1749、commit=a76930d7、round=B4-R3/40、updated 13:46:14；**grammar 64/26、groups 211 仍与 conformance 报告 65/77、226 漂移**；`evidence-counts.json`：tests=1753/ignored 6/cargo_passed 1747/gate_expected 1749，commit=e143a7c4、generated 13:21:53 |
| 门/锁 | **B4-R2 全量门已通过并落盘**（评审窗口内）：precheck 13:22:18–13:30:06（≈468.5s）、全量门 13:30:06–13:45:20（≈913.2s；**1749/0/6/146 行；QUALITY GATE PASSED；EVIDENCE COUNTS OK**；完整 conformance）；记录于 `a76930d7`/`008a7da8` commit、台账、HANDOFF；**原始门日志未在仓库归档，本评审未重跑全量门**。评审开始时门在跑：本评审**未抢锁、未跑 cargo/check.cmd/QEMU/VM/构建/全量门、未杀进程、未启 worktree**；门后 13:46:32 短暂锁空闲被 verify-release P2 提交锁占用，随后 **13:47:40–13:48 锁空闲窗口**用现有 `lanc` 做了只读定向复核（dogfood 23/23、manual-verify 26/26、tutorial 19/19、contract-bi fail=1；见 §0.2） |
| 并行/后续 WIP | `docs-delivery` 三期 **已提交 `e83d78a7`**（`contract-bi.ps1`/`contract-ci.ps1`/`ci-integration-proposal-*`/`gl-07-bi-contract-*`/`gl-07-ci-gate-*`/`18` 未改）；`verify-release` 二期 **已提交 `8951e5c3`**（release/故障注入/独立评审计划/CI 缺口/证据重生成/F-M-L-E）；Lead 环境决定 `env-audit-and-ci-decision-2026-12-22.md`（`480a2aec`）。**13:48 后主线/Lead 未提交 WIP**：`.github/workflows/ci.yml`、`scripts/check.ps1`（R-06 最小接入：contract-all -CheckOnly + manual-verify + manual-tutorial-check）与 `17`/`19`/`22`/`24`/`三环`/`BOMB-01`/`全栈` 文档小改——**本评审未审/未复跑，不计入本报告判定** |
| B4-R2 门结果 | **已通过（记录值）**：1749/0/6/146、913.2s、完整 conformance、evidence-counts OK；`008a7da8` 更新 manifest（tests=1749、B4-R3 自动开始）；本评审未独立重跑，原始日志未归档（IR-04/IR-10）。**这是 GAP-25 增量，不改变 P0 GAP 未关闭/Gate-L 未过** |
| 评审前有效"独立评审" | 仅 `docs/l9.5/independent-review-2026-12-20.md`（R1–R20；单评审员只读；自述 "partly trustworthy / 不构成审计级"）；R21–当前树无评审 |

> 备注：本评审期间 HEAD 由 `7a4fc56e` → `480a2aec`（13:31:42）→ `a76930d7`（B4-R2 代码）→ `008a7da8`（B4-R2 收口 13:46:2x）；docs-delivery 三期、verify-release 二期与主线仍有 WIP。**快照后的变更不改变本报告对已核对事实的判定；候选 commit 冻结后需复评/增量复核**。

### 0.2 独立性、方法与限制

- **独立性**：本评审员是独立 AI 上下文；未参与代码/测试/证据/文档编写、提交、验收；不是主线/修复/`docs-delivery`/`verify-release`/Lead/用户；**不与被审线协商或共同改写结论**；只读，不改被审对象；只写 `docs/l9.5/independent-review-*`。发现只报 Lead/用户。
- **方法**：读规则/门/状态/证据 → 抽查 10 组关键声明 → 独立复算能复算的（契约检查、SHA-256、行数/测试计数、JSON 计数、工作流门控、Linux 可移植性粗计、R21 修复抽查）→ claim→evidence 矩阵 → 分级发现/风险/签署条件。
- **本次实际执行的只读复核**（非 cargo/QEMU/VM）：① 静态/证据：`scripts\contract-all.ps1 -CheckOnly`（8.9s；exit 0；fail=0/warn=1/info=5）、`Get-FileHash` 对照 `SHA256SUMS`、10 仓 `LICENSE` 哈希、`dogfood/editor-core` 行数/`#[test]` 计数、`gl-05`/`gl-06`/`gl-07`/`verify-*` JSON 独立解析、`ci.yml`/`release.yml`/`check.ps1` 只读核对、Linux 测试假设粗计、R21 修复代码/测试抽查（`init_flow.rs:866`、`emit.rs:6192`、`real_bench.rs:305`）、`build_html.py` 临时重建对照桌面 HTML（IR-13）。② **门后锁空闲窗口（13:47:40–13:48，现有 `target/debug/lanc.exe`；未跑 cargo/QEMU/VM）**：`lanc test dogfood\editor-core\src` → **23 passed / 0 failed**（exit 0，5.1s）；`manual-verify.ps1 -CheckOnly` → **26 passed / 0 failed → PASS**（exit 0，10.8s）；`manual-tutorial-check.ps1 -CheckOnly` → **19/19 [PASS]**（exit 0，4s；对当前已提交教程 md 复跑）；`contract-bi.ps1 -CheckOnly` → **exit 1；fail=1（18 §1 25 vs 32）/warn=1/info=3**（1.5s）。以上为只读定向检查，不写仓库。
- **未做/限制**：未跑 cargo/check.cmd/全量门/conformance/bench/soak/QEMU/VM/安装器/干净环境/真机/离线/破坏性注入；无 `gh`/token，不能查询 GitHub live CI/release；未做代码语义/安全全量审查；**不是外部人类/第三方 L3**。按 `release-independent-review-plan-2026-12-22.md` §2 的 8 条审计级判据，本次满足独立性/范围/claim→evidence/发现分级/限制声明/可归档/不可替代；**部分满足**“亲自运行”（只读定向检查+现有二进制，非独立环境构建/全量复现）；**不满足**“独立环境复现”与“发现响应闭环”；故定级 **L2 受限只读（L2-read-only，含门后只读定向复核）**，**不能单独关闭 GAP-31/GL-09/GL-11d 的“独立验证”**。是否接受本次为 L2 一部分、是否补执行级 L2/L3，由 Lead/用户决定（§9）。

---

## 1. 结论：Gate-L / 1.0 是否具备通过条件

**结论：不具备。Gate-L = NOT PASSED；1.0 = NOT COMPLETE；NOT READY TO RELEASE；无正式发布版本。**

| Gate-L 组成 | 当前判定 | 依据（独立核对） |
|---|---|---|
| 17 §3.6.2 1.0 门 9 条 | **未过**（#4 ❌；#1/#3/#5/#6/#7/#8/#9 部分/未验；#2 仅历史） | `17` L620–632；`release-checklist` §2；`readiness`（`release_gate_ready=false`） |
| P0 GAP-03/07/25 | **均未关闭**（PARTIAL；不得 waiver） | `22` L43/47/65、L428；`readiness.gate.open_p0`；`三环` L151/L185–187 |
| GL-01 安装/CI/Linux | 部分/环境阻塞：干净 VM、Fedora/RHEL、Linux 全量、离线、升级回滚未跑；CI 当前候选未核验 | `readiness` REL-03/REL-04/REL-07/GL11D-07/08；`env-audit`；`ci.yml:153–159` |
| GL-04a..f | 部分：a/c/d 部分；**b/e/f 未完成** | `三环` L94–100/L185–187；`22` |
| GL-05/06/07 | **未完成**：GL-05 示例/教程有实测但非“只读能写代码/全环境”；GL-06 D0 仅 1,114 行（<5k）；GL-07 四面对齐 0 fail，但 BI/CI/生成式未收 | `gl-05/06/07` 证据；`18` §9–§11；本报告 §4 |
| GL-08 平台契约 | host std/allocator/PlatformSpec/FFI 未实现 | `三环` L130–135；`gl-08-platform-contract-plan.md` |
| GL-09 地基硬化 | 未过：31 项审计 **0 EVIDENCE_PRESENT / 17 PARTIAL / 5 DEFECT / 2 MISSING / 6 ENV_BLOCKED / 1 BLOCKED** | `verify-release-readiness-2026-12-22.json` |
| GL-10 稳定性 | 未过：S-4 DEFECT（SBOM/许可、资产、回滚/离线）；S-5 缺；P0 损失未验 | `readiness` GL10-S4；`release-fault-injection`；`release-checklist` §4 |
| GL-11 | 多项部分；**GL-11d = OPEN**（真机/性能/独立验证）；GL-11e/f 未完成 | `三环` L175–181；`22` L71；`readiness` GL11D-* |
| COMMON-01 | 五项均未签核；COMMON-01-4 实际使用未达成；F-01 元数据仍冲突 | `common-01-evidence-2026-12-22.md` L11–15；`三环` §0.1 |
| §18.8 收口 | 干净 VM/Fedora/干净 Linux/离线/arm64/target 包未验 | `acceptance-18.8.md`（最新记录 2026-12-20）；`env-audit` |
| 独立评审 / GAP-31 | 仍 OPEN；本次为 L2 受限只读独立评审（非 L3；无响应闭环） | `readiness` GL09-11/GL11D-06；`release-independent-review-plan`；本报告 §0.2/§8 |

**声明真实性核对（状态口径）**：`HANDOFF`、`status/manifest.json`（`gates.gate_l` = NOT_PASSED、`release_status` = NO_RELEASED_VERSION）、`22`（GAP-03/07/25 均“🟡 部分”）、`三环`（Gate-L 未过/P0 未关闭）、`release-checklist`（九条结论/未签核）、`readiness`（`release_gate_ready=false`）**均如实写“未过/未完成/未发布”**；本次抽查**未发现把 Gate-L 通过/1.0 完成/发布写成既成事实**，也**未发现把 GAP-03/07/25 写成已关闭**（详见 §3/§4/§5）。存在的偏差是**反向的**（部分状态文本滞后/自相矛盾，见 IR-12）与**范围缩水风险**（把“语言核心/四面对齐/D0/`--check`”读成 Gate-L 或 GL-05/06/07 完成），已在 §4/§5 逐项限定。

> **增量说明（不计为 Gate-L/P0 关闭）**：评审窗口内 B4-R2 全量门通过并收口（`a76930d7`+`008a7da8`；1749/0/6/146/913.2s；tests 1747→1749；完整 conformance+evidence OK）。这是 GAP-25 性能/正确性增量与 B4 轮次收口，**不改变** P0 GAP-03/07/25 未关闭、17 §3.6.2 #4 未满足、Gate-L 未过/1.0 未完成的结论；其证据仍为记录值（原始日志未归档、未复跑），且 manifest grammar/groups 漂移仍在。

**不可关闭/不可 waiver（截至本报告）**：
1. **P0 GAP-03/07/25**（`22` L428；`三环` L151）；2. **P0 损失（数据损坏/静默错值/无法启动/无法回滚）**（`三环` L163；`release-checklist` §4.2）；3. 17 §3.6.2 九条全过（`17` L602/L632；当前 #4 未满足）；4. Gate-L 组成未全过（GL-04b/e/f、GL-08、GL-09/10/11、GL-05/06/07、COMMON-01、§18.8、独立评审）；5. 真机/干净环境未验不得写成通过（`env-audit`；`release-checklist` §6）。

---

## 2. 独立复算结果（本次亲自做的只读核对）

| 核对 | 结果 | 说明 |
|---|---|---|
| `contract-all.ps1 -CheckOnly` | **exit 0；diagnostics PASS（102 codes/28 extras/0 missing）；attrs PASS；keywords PASS；cli PASS；fail=0 warn=1 info=5 → PASS**（8.9s） | 独立复跑，支持 docs-delivery“18 章对齐 fail 9→0”的**四契约面**声明；用现有 `target/debug/lanc.exe`（R2 WIP 构建，mtime 13:23:19）；warn=`termcheck` 未进 help（R-03）；info 含 28 extras 分诊 |
| `gl-07-bi-contract-2026-12-22.*`（docs-delivery P3 WIP） | **fail=1**：18 §1“内建名索引（25）” vs §7“32 条（BI-01..BI-32）”；warn=1（6 个 `user_*` 未列 18 §7）；info=3；门后复跑 `contract-bi.ps1 -CheckOnly` → 同结果 exit 1（1.5s） | 与 18 原文一致；说明“18 对齐”不含 BI（IR-11） |
| `dist/out` 哈希 vs `SHA256SUMS` | deb **匹配**（`ce80dae4…`）；full **不匹配**（实际 `8dfcfb91…` vs sums `ac758e5f…`）；portable **不匹配**（实际 `f0f7f60f…` vs sums `baee3aba…`）；Inno 未列入 | 独立复算支持 F-03/REL-02；`acceptance-18.8` L60 也记录 full=`8dfcfb91…` 不在 sums |
| F-01 许可元数据 | `LICENSE` = `LicenseRef-MITNC-1.0`；`dist/sbom.ps1` L7/L37/L66–67 仍 MIT；`make-rpm.py` L67 `License: MIT`；`dist/stage/LICENSE` 仍 `MIT License`；`install-smoke.ps1:57` 夹具 `'MIT'` | 快照时**未修**（`dist/**` 无 WIP 改动；修复 AI 刚获放行） |
| GL-06 D0 行数/测试 | 5 文件合计 **1,114 行**（134+239+329+216+196；空行 83）；**23 个 `#[test]`**（3+4+6+5+5；`highlight.man:276` 的 `"#[test]"` 是字符串字面量，不计）；JSON totals 一致；生成 13:20:04，`git_head=711d8f2a` | 支持 1,114/23；**门后复跑 `lanc test dogfood\editor-core\src`：23 passed / 0 failed（exit 0，5.1s）** |
| GL-05 证据 | `manual-verify`: 26/26（17 current + 9 negative）；教程完整块 19/19（`--check`）；桌面 HTML 292,608 B @13:16:21；教程 `print "` 5 处**全在说明性文字/FAQ**，无代码块；`print(` 67 处 | 支持“26/26、19/19、旧 `print` 27→0（代码块）”；**门后复跑：`manual-verify -CheckOnly` 26 passed/0 failed（10.8s）、`manual-tutorial-check -CheckOnly` 19/19 [PASS]（4s，对当前已提交 md）**；19/19 仅 `--check` |
| GL-05 桌面 HTML 与最终教程一致性 | 用 `build_html.py` 对当前提交的教程 md 临时重建（输出到 `%TEMP%`，未改桌面/仓库）：**292,758 B / `99C2D1ED…`**；桌面 HTML：**292,608 B / `9D00933A…`**，**不匹配**；diff 恰 1 段：桌面仍是旧句“`--check` 只查语义，不需要链接”，当前 md/重建为“`--check` 不做链接…缺 handler 也会报 `E-NO-PANIC-HANDLER`（本教程完整代码块都已补上）”；门后对当前 md 复跑 tutorial-check **19/19 PASS** | **桌面 HTML 未包含提交（13:20:50）中教程的最后一次修订（md mtime 13:19:01）**；“HTML 已重建（13:16，292,608 B）”时点属实但已过期（IR-13）；代码块未受该段文字修订影响（19/19 对当前 md 复跑通过、diff 仅 1 段），交付的桌面 HTML 仍缺该段修订 |
| 故障注入 | `verify-fault-injection-cases`: total 29、destructive 18、read_only 11、**executed=0、not_executed=29**；29 例全部 `NOT_EXECUTED` | 支持 release 声明 |
| 证据过期/漂移 | conformance `commit=4dd21e9`/2026-12-20T21:57；real-bench/audit `git_head=30c05ef6`/12-21；elf-repro `cde047e`/12-15；h2 12-20；h3 12-21；manifest `commit=0f19c1d7`、grammar 64/26 vs 报告 65/77、groups 211 vs 226；regen plan **14 项：stale 12 / missing 2 / ok 0**、drift 9；readiness drift 11 | 支持“证据过期 + manifest 漂移”；当前候选未绑定 |
| Linux 全量可行性 | `ci.yml:153–159` 的 `cargo test --workspace` 仅 `runner.os == 'Windows'`；`crates/lanc/tests` **76 文件均用 `CARGO_BIN_EXE_lanc`（184 处）**；`qemu-system-x86_64` **61 处/12 文件**（与 ci-gap 一致）；`.exe` 310 处（ci-gap 粗计 300）、`clang` 129 处（粗计 114） | 支持“Linux 全量不是加一个 job、需测试可移植性 spike”的方向；粗计口径差异已如实标注（含注释/字符串） |
| R21 修复抽查 | `init_flow.rs:866` 循环覆盖 drop 断言存在（drop/switch 各 2 次、先 drop 后赋值）；`emit.rs:6192` `ENTRY_ALLOCA_MAX=4096`；`real_bench.rs:289–306` 真中位校验存在 | 支持 R21 对 2026-12-20 评审主要发现的响应（**未复跑**测试） |
| 历史标签 | git tags：`v0.1.0`–`v0.5.0`（2026-12-08/09；消息含“第一个可用的 Man 编译器”）、`dev-latest`（2026-12-12）；**无 v1.0 tag** | 与“无任何已发布版本/不打版本 tag”口径需澄清（IR-12；GitHub Releases 无 gh 不可查） |
| COMMON-01-1：10 仓 LICENSE 一致 | 桌面 10 个仓库（语言/编辑器/Pure/应用 UI/系统 UI/嵌入式 UI/四驱动库）`LICENSE` 的 SHA256 均为 `9D9CA1304A6DC11C…92F2BC`（我逐仓复算） | 支持“10 仓 LICENSE 一致/均为 MITNC-1.0”（`common-01-evidence` §1）；**与 F-01 打包元数据 MIT 冲突**（IR-07）；COMMON-01 仍**未签核** |

---

## 3. 发现（按严重度；证据/复现/owner 见各条）

> 机读版：`independent-review-findings-2026-12-22.json`。P0=Gate-L/发布阻断且不得 waiver；P1=阻断 P0 关闭/发布签核的关键缺口或真实缺陷；P2=影响状态/证据可信度或收口；P3=记录/澄清。

### IR-01 [P0/阻断] Gate-L 与 1.0 不具备通过条件（结论性）
- **判定**：`Gate-L NOT PASSED / 1.0 NOT COMPLETE / NOT READY TO RELEASE`。
- **证据**：17 §3.6.2 九条（`17` L620–632）；`readiness.gate`：`open_p0=[GAP-25,GAP-07,GAP-03]`、`gap_31=OPEN`、`release_gate_ready=false`、31 项 **0 EVIDENCE_PRESENT**；`三环` L185–187/L295；`22` L43/47/65/71；`manifest.gates.gate_l=NOT_PASSED`；`HANDOFF` L21。
- **核对**：状态文档/门清单均如实写“未过/未完成/无发布”；未发现把 Gate-L 写成通过。**支持**。
- **影响**：任何“Gate-L 已过/1.0 完成/可发布/可用”的表述均不成立；`release-checklist` §6 的允许/禁止写法应执行。
- **Owner**：主线 + Lead（状态/门）；用户（发布决定）。
- **建议**：保持 NOT PASSED；不签核；不对外宣称；候选冻结后按 §7 签署条件复评。

### IR-02 [P0/阻断] P0 GAP-03/07/25 均仍 PARTIAL；关闭证据不足；不得 waiver
- **核对**：`22` 三行均“🟡 部分”；`readiness.gap_summary`：gap_03/07/25 = PARTIAL；`三环` L151/L185–187“剩余 P0 未关闭/不得 waiver”；`HANDOFF` 与台账均把 P0 作为未完项。**未发现**把 GAP-03/07/25 写成“已关闭/已解决”的表述；`gap-*` 证据普遍写“仍 🟡/未关闭”。**支持（PARTIAL 属实）**。
- **证据不足（逐项）**：
  - **GAP-03**：`gap-03-remaining-oq-2026-12-19.md` L24 关闭口径 ①–⑥：ISR-1/2/4/8(b)、SYN-4..7（OQ-U-08）、HB/SMP/litmus、Shared 引用/owned 聚合、`Vec` owned move/流敏感（OQ-U-09）、P0 回归证据；OQ-U-08（线程/SpinLock/Mutex/Once/SMP/litmus/HB/锁序）未决；`22` L43 仍列 FnOnce/泛型 move/并发借用/Drop trait 等；B3-R20/R21/B4 仅增量。**关闭条件未满足**。
  - **GAP-07**：`22` L47 仍缺映射/权限/页表校验、`validate`/EFAULT 协议、TOCTOU、页表隔离/CR3/独立地址空间、在途 DMA、MMIO 解映射、跨包域/链接分节、syscall 边界自动转换等；Cap 生命周期/UserPtr/user_copy/32 位/重叠检测均为部分增量；`gap` 证据仍标 🟡。
  - **GAP-25**：`22` L65 + L365–370 关闭条件 5 条（≥200 conformance/差分/错编译/多目标多优化级/可复现/证据由脚本或 CI 产出）；当前仍缺 Linux 宿主原生全量、parser 完整等价性、真机、审计级独立评审、H2 多批/H3 过夜；候选证据过期/漂移（IR-04）；`readiness` `GL09-09` PARTIAL、`GL11D-06` DEFECT。**关闭条件未满足**。
- **附带偏差（不构成“写成已关”但需改）**：`22` GAP-07 的“仍缺”列表仍含已完成项（32 位目标、重叠检测、字节级 checked、`user_slice_addr`；R13–R16 未反映；见 IR-12）。B4-R2 已收口（`a76930d7`+`008a7da8`；全量门 **1749/0/6/146/913.2s**、完整 conformance、evidence OK），属 GAP-25 性能/正确性增量，**不是 GAP-25/P0 关闭**；台账/状态未把它写成 P0 已关。
- **影响**：17 §3.6.2 第 4 条 ❌；GL-09/Gate-L 不过；P0 不得 waiver；不得以“后续/1.x/可选”关闭（D103）。
- **Owner**：主线（代码/测试/证据）+ Lead（状态/收口）+ 用户（仅环境/范围决策，不能 waiver P0）。
- **建议**：按 `22` 逐项关闭条件列证据矩阵（当前/缺口/owner/候选 C）；关闭前保持 PARTIAL；本评审不复核为通过。

### IR-03 [P0/阻断发布；GL-10/GL-09] P0 损失未验证；29 例故障注入 0 执行；升级/回滚/离线/干净 VM 无证据
- **核对**：`verify-fault-injection-cases-2026-12-22.json`：29 例（18 破坏性/11 只读），**executed=0、not_executed=29**；覆盖桶 `NONE=9`、`MANUAL_PLAYBOOK_ONLY=5`、`PARTIAL_D61_SMOKE_ONLY=1`、`PARTIAL_SCRIPT=4`、`PARTIAL=2`、`PARTIAL_TEST_SUITE=2`、`READONLY_AUDIT_AVAILABLE=6`；`release-fault-injection` §0/§3/§5/§7 明确“全部未执行/P0 损失四类均无安装级证据”；`release-checklist` L88；`readiness` REL-04 MISSING、REL-07 MISSING、GL10-S4 DEFECT；`release.yml`/`ci.yml`/`install-smoke*` 无 rollback/offline/Fedora/clean-VM/arm64 步骤（只读核对）。
- **核对结论**：**支持**“29 例未执行/P0 损失未验证”的声明；不是“通过”。故障注入**设计/目录**不等于验证；静态覆盖桶不等于执行。
- **影响**：无法排除数据损坏/静默错值/无法启动/无法回滚；GL-10 S-4/S-5 与 §18.8 未收；发布门未过；P0 损失不得 waiver。
- **Owner**：修复/发布线（F-02 脚本、F-04 回填）；Lead/用户（L-10 破坏性窗口、E-13 隔离环境）；verify-release（复核/回填）。
- **建议**：隔离 VM/快照执行；至少先覆盖 P0 损失四类（数据保留、无静默错值、安装/回滚后启动、回滚路径）；失败即阻断；未执行不写通过。

### IR-04 [P1/阻断 P0 关闭/证据链] 候选证据过期且未绑定候选 commit；manifest 字段漂移；门原始日志未归档
- **证据**：`conformance-report.json`：`commit=4dd21e9`、`generated_at=2026-12-20T21:57:05`（正例 108/负例 118/总 226；grammar 65 规则/77 样本；target_machine_runs=15 QEMU；`target_machine_scope` 明示 not real hardware）；`real-bench-report*`+`linux-host-audit`：`git_head=30c05ef6`、12-21T00:30/01:16；`linux-elf-repro`：`cde047e`、12-15T19:43；`h2-nightly` 12-20；`h3-soak*` 12-21；`status/manifest.json`：commit `0f19c1d7`、grammar 64/26、groups 211（vs 报告 65/77、226）；`verify-evidence-regen-plan`：14 项 stale 12/missing 2/ok 0、drift 9；`readiness` drift 11；`release-checklist` R-02/R-03/R-04 未做；`HANDOFF` 记 `0f19c1d7` 等推送后 CI 待回填。
- **独立复算**：我解析报告字段与 manifest，确认上述数值/commit 差异；报告本身在旧 commit，不能代表当前树（B3-R1–R21 + B4-R1/R2 已大改 lowering/验证/lexer/性能）。
- **门日志（更新至评审终点）**：B4-R1 全量门 **1747/0/6/146/914.2s**（`0f19c1d7`+`10600767`）；B4-R2 precheck 468.5s + 全量门 **1749/0/6/146/913.2s**（完整 conformance + EVIDENCE COUNTS OK；`a76930d7`+`008a7da8`；台账 L27/L35、commit、HANDOFF 一致）；**属记录值**：仓库内**未归档** B4-R1/R2 原始门输出文件（`QUALITY GATE PASSED` 仅见旧 `docs/l6/repair-*` 与台账/HANDOFF/commit 摘要），本评审**未重跑**全量门，不能独立复核原始日志；B4-R2 代码/测试已提交、manifest 已更新（tests=1749、round B4-R3），但 **grammar 64/26、groups 211 漂移未随 R2 收口修正**，`evidence-counts.json` 仍为 e143a7c4/13:21:53 生成（早于 R2 收口）；因此仍不能作为候选 C 证据。
- **影响**：GAP-25/GL-09/GL-10/GL-11d 证据不可作为候选证据；17 §3.6.2 #1/#5/#8 等“候选重采”未满足；审计无法独立复核 B4 门。
- **Owner**：主线（M-01/M-02/M-07：候选 C 重生成、manifest 刷新、脚本绑定 `-ExpectCommit`）；Lead（候选冻结 C、E-14 窗口、归档门日志）；verify-release（重跑 readiness/安装审计）。
- **建议**：冻结候选 C → 重生成全部证据（`report.commit/git_head==C`；drift=[]；stale=0）→ 刷新 manifest → 归档原始门/CI 日志摘要+路径/哈希 → 复评。

### IR-05 [P1/阻断 P0 GAP-25/Linux] Linux 宿主原生全量未执行；CI 仅 Windows oracle；路线已批准但尚未落地
- **核对**：`.github/workflows/ci.yml:153–159`：`cargo test --workspace` 仅 `runner.os == 'Windows'`；`readiness` REL-03 PARTIAL、`GL11D-07` ENV_BLOCKED；`linux-host-audit.json`（旧）盘点测试假设；`ci-gap-recommendations` §3：76/76 测试文件统一 `CARGO_BIN_EXE_lanc`（184 处；我复算一致），`.exe`/PE 假设约 300 处/21 文件（我粗算 310）、`clang` 约 114/7（我粗算 129）、`qemu-system-x86_64` 61/12（我复算一致）、`std::os::windows=0`；**不是“加一个 CI job”**，需主线 spike/适配；`env-audit` + user 决定（`480a2aec`）：**GitHub Actions Linux full + 主线测试可移植性 spike**；本机无 WSL/Docker/Linux VM；**尚未实施**（快照时 CI 无 Linux full job）。
- **注意**：`linux-elf-repro.json` 是 **Windows 交叉构建 x86_64-unknown-linux-musl** 的两次同哈希 + Alpine quick smoke（报告 scope 自述），**不是 Linux 宿主原生全量**；QEMU/Alpine smoke 也不等于 Linux 全量。
- **影响**：GAP-25 P0 余项“Linux 全量测试”未满足；17 §3.6.2 第 6 条（Tier 1 Win+Linux）不满足；GL-11e；P0 不得 waiver。
- **Owner**：主线（spike/测试可移植性）；Lead/主线（CI workflow：Linux full job）；verify-release（证据/复核）；用户（已批准路线）。
- **建议**：先 spike 核心子集（`checks`/`conformance`/`cli`），估算/适配；加 Ubuntu `cargo test --workspace` job + 必要 smoke；候选 C 上跑并归档原始日志；Linux full 绿才可计入 GAP-25；不以 QEMU/cross-build 替代。

### IR-06 [P1/阻断 Gate-L 组成；环境] 真机/干净 VM/Fedora/RHEL/离线/arm64 均未验；GL-11d/GAP-31 OPEN
- **核对**：`env-audit-and-ci-decision-2026-12-22.md` §1–2：本机 QEMU 可用（`C:\Program Files\qemu`），**无 WSL 发行版/Docker/VirtualBox/VMware/Hyper-V 工具/`gh`/本地 Linux VM 镜像/外接板卡**；远端 SSH 需腾讯云微信扫码，非交互不可用；干净 Windows VM/Fedora-RHEL/离线/arm64/真机 **ENV_BLOCKED**；`readiness`：`GL11D-01..04/07/08`、`REL-05` ENV_BLOCKED/BLOCKED（6 env_blocked + 1 blocked）；`GAP-31=OPEN`（`22` L71；`gate.gap_31`）；`三环` GL-11d 含 x86_64 真机+UEFI、Cortex-M/SBC、SMP/DMA/IOMMU、真实驱动/内核/Pure dogfood；`conformance-report` 自述 QEMU `not real hardware`。
- **核对结论**：**未验证**，不是通过；未发现把 QEMU/host 写成真机的表述（`release-checklist` §6/`readiness`/`env-audit` 均如实）；**支持**“ENV_BLOCKED/GL-11d OPEN”的声明。
- **边界/矛盾需 Lead/用户裁决**：GL-11d 属 Gate-L 组成（`三环` L175），但 driver/Pure 按 D72 在 Gate-E→Gate-S 后；`release-checklist` L125 明示“在它们未完成前 Gate-L 不得标通过；若用户决定先收语言核心，须写 Gate-L 未过+后续环依赖”。**本评审不把未验环境写成通过，也不把 QEMU 当真实机器**。
- **Owner**：用户/Lead（真机/VM/板卡/离线/arm64 环境与范围/顺序决策）；修复/发布线（干净 VM/Fedora 实跑与回填）；主线（仅 QEMU/UEFI 冒烟，不称真机）。
- **建议**：需要用户提供环境或明确记录“Gate-L 未过 + 真机/后置环依赖”；在状态/发布说明/清单中继续 `ENV_BLOCKED`；不做 waiver 假通过。

### IR-07 [P1/阻断发布；GL-10/COMMON-01/§18.8] F-01：SBOM/许可元数据仍写 MIT（仓库/LICENSE 为 MITNC-1.0）
- **核对**（文档与文件直读）：`LICENSE` 首两行 `MIT + NO CLAUDE License (MITNC-1.0)` / `SPDX-License-Identifier: LicenseRef-MITNC-1.0`；`dist/sbom.ps1` L7 注释“LICENSE is MIT”、L37/L66–67 `MIT`；`dist/linux/make-rpm.py:67` `License: MIT`；`dist/stage/LICENSE` 首行 `MIT License`；`dist/windows/install-smoke.ps1:57` 夹具写 `'MIT'`；`readiness.license_sbom.mismatch=true`、REL-01 DEFECT、GL10-S4 DEFECT；`dist/out` 旧 full/portable zip 内 SBOM 仍 MIT（readiness measured）。
- **状态**：修复 AI 已于 2026-12-22 获用户放行、F-01 优先（`480a2aec`/HANDOFF）；**快照时尚未修**（`dist/**` 无改动；最新 mtime 12-19）。**本报告记录快照状态**；修复提交后需复核。
- **影响**：GL-10 S-4、COMMON-01-1、§18.8 #14、发布物/资产无法签核；新 full 包会复制新 LICENSE 但 SBOM 仍 MIT；rpm 元数据 MIT。**发布阻断**（不改变 Gate-L 语言 P0 判定，但属 Gate-L 组成/发布门）。
- **Owner**：修复 AI（F-01；不要碰核心）；Lead/发布线（重打包/校验）；verify-release（`install-verify-artifacts` 复检）。
- **建议**：统一 `LicenseRef-MITNC-1.0`（sbom/rpm/stage/夹具/SBOM 断言）；重生成产物/SBOM；`install-verify-artifacts -Strict` 无 `license-mismatch`。

### IR-08 [P1/阻断发布] F-03：本地产物与 `SHA256SUMS` 不一致/过期；旧资产不能作候选/干净 VM 证据
- **独立复算**：见 §2（deb 匹配；full/portable 不匹配；Inno 未列）；`dist/out` 文件日期 12-12/12-13，`SHA256SUMS` 12-19（3 行 324 B）；zip manifest commit `47dc7a0`/`9ccf705`（readiness；`acceptance-18.8` L60 也记录 full 实际 hash `8dfcfb91…` 不在 sums）；`readiness` REL-02 DEFECT。
- **影响**：不能用于 clean VM/发布证据；`acceptance-18.8` 的旧实测与当前资产/许可不一致；候选资产/追溯缺失。
- **Owner**：修复/发布线（F-03/F-05）；Lead（候选 C/发布窗口）；verify-release（审计）。
- **建议**：候选 C 用 `dist/package.ps1 -Full` 重建并生成匹配 `SHA256SUMS`/`SHA256SUMS-linux`；`install-verify-artifacts -ExpectCommit C -Strict`；发布 provenance（F-05）；清/归档旧 `dist/out`。

### IR-09 [P1/阻断 GAP-31/R-09] 独立评审尚未闭环；本次为 L2 受限只读，不能单独关闭“独立验证”
- **核对**：2026-12-20 评审仅 R1–R20、单评审员只读、自述“partly trustworthy/非审计级”；`release-independent-review-plan` §2 定义 8 条审计级判据与 L2/L3；R21–当前树此前无评审；`readiness` GL09-11 PARTIAL/GL11D-06 DEFECT；GAP-31 OPEN。本次评审是**首次**对 R21–B4/并行交付/发布状态的独立只读审计，但**未跑构建/QEMU/VM/干净环境、未做被评方响应/复评、非外部 L3**。
- **影响**：GAP-31/GL-09/GL-11d 的“独立验证”仍不满足；R-09 未签；不能以“已有独立评审报告”宣称审计级完成。
- **Owner**：Lead/用户（定级/资源/接受范围）；独立评审员（本报告 + 候选 C 复评）；主线/修复/文档/验证线（响应）。
- **建议**：Lead/用户明确：接受本次为 L2-read-only 并记录限制，或补执行级 L2/L3；候选 C 冻结+证据重生成后按 §10 响应矩阵复评；外部 L3 用于最终“1.0 发布”级别声明。

### IR-10 [P2/高] 当前候选 CI/Release/门运行不可独立核验
- **核对**：`readiness` `live_ci_status=not queryable (gh missing)`、E-11；`HANDOFF` L28：`27afe491` CI success，`2e337df0/abc64eb6/342062b2/0f19c1d7` 推送后 CI **待回填**（B4-R2 的 `a76930d7`/`008a7da8` CI 状态亦未见回填）；`ci-runs-2026-12-16.md` 最新记录至 12-19/20；`release.yml`/`ci.yml` 存在但当前候选未核验；无 `gh`/token；未发现 B4-R1/R2 原始门日志归档（见 IR-04）。B4-R2 全量门记录通过（IR-04），但当前候选 CI/release 实跑仍不可独立核验。
- **影响**：GL-01“CI 实跑（不是只有 workflow 文本）”对当前候选不成立；发布 R-08 未核；审计无法独立确认绿色状态。**不据此判失败，但不得写“CI 绿/已核验”**。
- **Owner**：Lead/主线（CI 回填、归档日志、E-11 token）；用户（gh/token/网络）。
- **建议**：候选 C 推送后记录 CI run id/commit/结果 + release run + dev-latest asset digest（F-05）；归档门/CI 原始日志；复评时核对。

### IR-11 [P2/中] 18 章“对齐”范围：BI 计数仍 25 vs 32；`contract-bi` fail=1；`termcheck`/CI 未收
- **核对**：`contract-all -CheckOnly` 独立复跑 fail=0（四契约面）；Lead `7a4fc56e` 已补正 18 头部/§1（属性 30/27、CLI 15；已核 diff）：`18` L14 属性 30 条/已登记 27、CLI 15；但同一行仍“内建名索引（**25**）”而 §7 L377 为“**32 条：BI-01..BI-32**”（`18` 至评审终点未再改）；`gl-07-bi-contract`：fail=1（该不一致）、warn=1（6 个 `user_*` 只列 03 未列 18 §7）、info=3（03 BI-30 缺状态列等）；门后复跑 `contract-bi -CheckOnly` 同结果 exit 1；docs-delivery 已在 R-04/`ci-integration-proposal` 如实披露；`contract-bi` 不在 `contract-all`；`termcheck` 仍 warn（R-03）。
- **R-06 时点**：docs-delivery 提案 + runner + `gl-07-ci-gate-2026-12-22.json` 已提交（`e83d78a7`；ci-gate：contracts 0 / bi 1（WARN，非阻塞）/ manual-examples 0 / tutorial-blocks 0；4 步合计约 26s；3 pass/1 warn；`required_fail=0`）；**13:48 后 `.github/workflows/ci.yml` 与 `scripts/check.ps1` 出现未提交的 R-06 接入 WIP**（contract-all -CheckOnly + manual-verify + manual-tutorial-check，blocking）——本评审未审/未在 CI 跑；`check.ps1`/`ci.yml` 在 13:46 前确无该步骤（故“快照时未落地”为真，评审终点时已进入 WIP）。
- **核对结论**：`18 章对齐 fail 9→0` **在 4 个契约面（诊断码/属性/关键字/CLI）内为真**；**不等于** 18/GL-07 全量一致或 GL-07 完成；docs-delivery 未把 BI 写成已修（如实列 fail=1），Lead 7a4fc56e 仅补正了属性/CLI 旧计数。**提交前复核（13:54，快照后）**：`fd97a71b` 已把 18 §1 修为“内建名索引（32）”，`contract-bi -CheckOnly` 复跑 **PASS（0 fail/0 warn/3 info）**；工作树另有 docs-delivery 补 6 个 `user_*` 名称的未提交 WIP；**IR-11 的 18 §1/BI 计数项已处理**；仍待：R-04 单一源生成（决定）、R-03 termcheck、R-06 接入提交与 CI 验证、`contract-all` 复跑（warn 是否清零）。
- **影响**：17 §3.6.2 第 7 条（文档/诊断/关键字/语法/CLI 一致）仍部分；GL-07“生成式对照/CI”未收；`18 §1` 内部矛盾。
- **Owner**：Lead（18 §1 25→32；是否补 6 个 `user_*`；BI 单一源决策）；主线（R-06 接入、R-03 termcheck）；docs-delivery（脚本/证据）。
- **建议**：修 18 §1；`contract-bi -StrictBi` 纳入；R-06 落地并验证时长/失败策略；`termcheck` 二选一（补 help 或白名单+文档）。

### IR-12 [P2/P3] 状态/文档滞后与历史记录口径（不构成 Gate-L 通过声明，但影响可审计性）
- **核实**：
  1. `22` GAP-07 L47 的“仍缺”列表仍含 R13–R16 已交付项（`32 位目标`、`重叠检测`、`user_slice_addr`、字节级 checked 等；行内无 R13/R16 记录）→ **剩余清单滞后**（低估进展，不是虚报）。
  2. `status/manifest.json` `gates.gate_l` 为长文本且明显滞后：仍写“GL-04d 部分（第 157 轮：...撤销/派生/UserPtr/解映射/跨包域 ⬜）”（R27/R34 已落 UserPtr/Cap 生命周期/撤销派生）、“仍缺机器可读文法/判定规则/失败最小化归档/目标机运行/CI 实跑/Linux/ELF 宿主产物哈希/证据进 CI”（22/21 已记其中多项落地）；与 `22` 矛盾，虽 `NOT_PASSED` 结论仍对。manifest 是“当前值源”，不宜保留自相矛盾长文。
  3. `22` L71 GAP-31 仅“⬜”，未体现已有 QEMU 目标机/真实负载/评审部分证据（如实应为“多项部分/关键项未做”）；`三环` GL-11d 亦然（以 OPEN 计，无虚报）。
  4. `docs/l7/release-notes-1.0.md` 仍是 2026-12-12 历史草案（性能 1.002 等旧数据）；`acceptance-18.8.md` 最新记录 2026-12-20；F-07 未做。
  5. 历史版本标签：`v0.1.0`–`v0.5.0`（2026-12-08/09；commit 消息“第一个可用的 Man 编译器”等）与 `dev-latest`（2026-12-12）存在；无 v1.0 tag；当前口径“无任何已发布版本/开发期不打版本 tag”与历史标签需在发布说明/状态里区分（历史 v0.x 里程碑 vs dev-latest 预发布 vs 1.0 正式发布）；GitHub Releases 无 gh 不可查，**不据此断言存在正式发布**，但“无任何已发布版本”建议写成“无 1.0/正式发布；历史标签与 dev-latest 预发布仅历史/开发滚动”。
- **Owner**：Lead（22/17/README/release notes/历史标签口径）；主线（22 GAP 行/manifest gate 文本）。
- **建议**：候选收口时统一刷新；避免 manifest 长文本与 22/台账互相矛盾；历史标签在 release notes 说明，不删历史/不改写事实。
- **提交前复核（13:56）**：① 22 GAP-07 “仍缺”列表**未清**（仍含 `user_slice_addr`/32 位目标/重叠检测等已交付项；无 R13–R16）；② `manifest.gates.gate_l` **仍保留陈旧长文**（“第 157 轮…撤销/派生/UserPtr…⬜”“仍缺机器可读文法/判定规则/失败最小化归档/目标机运行/CI 实跑/Linux/ELF 宿主产物哈希…”）；③ manifest **WIP 已刷新** tests=1749、round=B4-R3、grammar **69/95**、groups **226**——我独立计数 `docs/spec/man-grammar.ebnf` 69 规则、`grammar-samples.json` 95 样本，与 WIP manifest 一致；但 `conformance-report.json` 仍为旧 65 规则/77 样本/226 组（4dd21e9），**证据未重生成 → 漂移仍在**（IR-04）；④ `release-notes-1.0.md` 仍 2026-12-12 草案；⑤ 历史 v0.x/dev-latest 标签口径未在提交版 release notes 说明。以上多数属“候选收口/复评时刷新”，不改变当前 NOT PASSED 判定。

### IR-13 [P2/低-中] GL-05 桌面 HTML 落后于提交后的教程；`HTML 已重建` 时点属实但提交内容未覆盖
- **核对**（独立、只读；临时输出到 `%TEMP%`，不改桌面/仓库）：桌面 `C:\Users\20823\Desktop\Man语言-零基础教程.html` 为 **292,608 B / SHA256 `9D00933A…` / mtime 13:16:21**；以 `docs/manual/build_html.py` 对当前提交的 `docs/manual/00-零基础教程.md`（mtime 13:19:01；提交 `e143a7c4` 13:20:50）临时重建 → **292,758 B / `99C2D1ED…`**，**不一致**。逐行 diff 恰 1 段：桌面仍是旧句“`--check` 只查语义，不需要链接。”；当前 md/重建为“`--check` 不做链接，但若程序含检查算术等需要 panic 的路径，缺 handler 也会在检查阶段报 `E-NO-PANIC-HANDLER`（本教程完整代码块都已补上）。”
- **判定**：`gl-06/gl-05` 文档中“桌面 HTML 已重建（13:16，292,608 B）”就**当时构建结果**属实；但随后 13:19:01 对教程的修订（含在提交 `e143a7c4` 内）**未进入桌面 HTML**；交付的桌面 HTML 与提交的教程源不同步。`gl-05-tutorial-blocks` 证据生成于 13:16:20（早于 md 最终 mtime）；diff 显示代码块未变；**门后对当前已提交 md 复跑 `manual-tutorial-check -CheckOnly` → 19/19 PASS（13:47，4s）**，确认代码块仍全部通过、差异仅该段说明文字；因此缺口集中在桌面 HTML（1 段旧文），证据时间早于 md 的簿记问题已由复跑消除（建议仍重生成证据或引用本次复跑）。
- **影响**：GL-05 交付物不一致（桌面 HTML 一处旧表述与当前语义/教程矛盾）；属文档交付质量/可复现性，不改变 Gate-L/P0 判定；不影响 18 四面对齐。
- **Owner**：docs-delivery（重建 HTML + 重生成/引用 tutorial-blocks 证据，只 add 自有文件）；Lead（复核）。
- **建议**：以当前 md 重建桌面 HTML（并核对 292,758 B/`99C2D1ED…` 或重建后 hash），重生成 `gl-05-tutorial-blocks-2026-12-22.json`（`--check`），在 `gl-05-06-07` 证据/请求中把“HTML 重建”绑定到 md 的 commit/mtime；后续可加“HTML ↔ md 一致性”只读检查（CI-R 候选）。

### IR-14 [Info] 已核实为“声明属实（含范围限定）”的项（不作为缺陷）
- **docs-delivery**：18 四契约面 fail=0（独立复跑）；Lead `7a4fc56e` 补正生效（属性 30/27、CLI 15）；GL-06 D0 **1,114 行/23 tests**（静态+JSON 一致；未复跑）；GL-05 示例 **26/26**、教程完整块 **19/19（仅 `--check`）**、HTML 292,608 B 已重建、教程代码块旧 `print` 迁移为 0（5 处仅说明文字）；**GL-06/GL-05 仍远未完成**（D0 <5k；无文件 I/O/LSP/DAP；QEMU/asm/Cap 未自动验证；13 章手册仍骨架）——docs 对此如实（`gl-06` §6、请求 R-05/R-09、`18` §9–§10）。
- **verify-release**：17 §3.6.2 第 4 条未满足（**属实**）；29 例未执行（**属实**）；证据过期/manifest 漂移（**属实**，见 IR-04）；Linux 全量需主线 spike（**属实**，见 IR-05）；独立评审需 L2/L3（**属实**，见 IR-09）；服务端声明 F-01/F-03 经独立复算**属实**；`readiness` 31 项计数（0/17/5/2/6/1）**属实**；未发现该线把 QEMU/设计/计划写成通过。
- **R21 响应**：抽查的 P1/P2 修复（drop 计数/顺序断言、4KB alloca 上限、真中位）在代码/测试中存在；**未复跑**，不判全量通过。
- **B4-R1/R2 收口**：B4-R1 `0f19c1d7`+`10600767`（tests=1747；门 1747/0/6/146/914.2s）；B4-R2 `a76930d7`+`008a7da8`（tests 1747→1749；`l-hir/tests/resolve.rs` 20→22；precheck 468.5s；门 **1749/0/6/146/913.2s**、完整 conformance、evidence OK；manifest tests=1749、round B4-R3/40、updated 13:46:14）；commit 时间线/台账/HANDOFF/manifest 数字一致；**门结果仅记录值**（原始门日志未在仓库归档；本评审未复跑，见 IR-04/IR-10）。
- **“无发布/Gate-L 未过”**：状态与证据一致（除历史标签口径 IR-12）。
- **COMMON-01-1 许可证一致**：我独立复算桌面 10 个仓库的 `LICENSE`，SHA256 均为 `9D9CA1304A6DC11C…92F2BC`，与 `common-01-evidence`/D92 一致；**但 COMMON-01 五项均未签核、COMMON-01-4 实际使用未达成、F-01 元数据仍 MIT**，不能以“10 仓一致”写成 COMMON-01 通过。

---

## 4. 关键声明抽查矩阵（claim → evidence → 判定）

| # | 声明（来源） | 核对证据 | 判定 | 备注/限制 |
|---:|---|---|---|---|
| 1 | Gate-L 未过/1.0 未完成/无发布（HANDOFF/manifest/三环/22） | 17 §3.6.2；readiness gate；31 检查；22；三环；本报告 §1 | **supported** | 状态无夸大；历史标签需澄清（IR-12） |
| 2 | 17 §3.6.2 第 4 条未满足（verify-release 二期） | `17` L625：P0-* 清零但 GAP P0 未关闭；readiness `open_p0`；22 | **supported** | 且其他 8 条亦未全过（§1） |
| 3 | P0 GAP-03/07/25 仍 PARTIAL（status/22/三环/readiness） | 22 L43/47/65；readiness gap_summary；关闭口径/剩余项 | **supported** | 证据不足以关闭（IR-02）；无“写成已关” |
| 4 | 29 例故障注入未执行/P0 损失未验（release-fault-injection/checklist） | JSON：29/0 executed；coverage 桶；REL-04/REL-07/GL10-S4 | **supported** | 设计≠执行（IR-03） |
| 5 | 证据过期 + manifest 字段漂移（verify-release 首期/二期） | 报告 commit/时间；manifest 64/26、211 vs 65/77、226；regen 12 stale+2 missing；drift 9/11 | **supported** | 候选 C 未绑定；门日志未归档（IR-04） |
| 6 | 18 章对齐 fail 9→0（docs-delivery/Lead/HANDOFF） | 独立复跑 contract-all fail=0/warn=1/info=5；`gl-07-contract-diff`；Lead diff | **supported（限于 4 面）** | BI 仍 1 fail/25 vs 32（IR-11）；R-06/R-03 未收 |
| 7 | GL-06 D0 1,114 行/23 tests（docs-delivery/HANDOFF） | 静态：1,114 行/23 `#[test]`；JSON totals/test_run；未复跑 | **supported（静态+既有证据）** | <5k；GL-06 未完成；D0 实话 |
| 8 | GL-05 26/26、19/19、HTML 重建、旧 print 27→0 | manual-verify JSON 26/26；tutorial blocks 19/19；HTML 292,608 B（旧）；教程 `print "` 0 代码；未复跑 | **supported（范围限定；HTML 见 IR-13）** | 19/19 仅 `--check`；QEMU/asm/Cap 未验（R-05）；GL-05 未完成；桌面 HTML 落后于提交后教程 |
| 9 | F-01 SBOM/许可尚 MIT（verify-release） | LICENSE MITNC；sbom.ps1/make-rpm.py/stage/夹具 MIT；快照未修 | **supported** | 修复已放行、待修；阻断发布（IR-07） |
| 10 | dist/out 与 SHA256SUMS 不一致/过期（F-03） | 独立 SHA-256：full/portable 不符；Inno 未列；deb 符合；旧日期/commit | **supported** | 不能作候选/VM 证据（IR-08） |
| 11 | Linux 全量需主线 spike/未执行（verify-release/env-audit） | ci.yml Windows-only；76 文件假设；无 Linux VM；路线=GH Actions+spike；未实施 | **supported** | QEMU/cross-build ≠ Linux 全量（IR-05） |
| 12 | 真机/干净 VM/Fedora/RHEL/离线/arm64 未验（env-audit/readiness） | env 盘点；readiness ENV_BLOCKED；GAP-31 OPEN；QEMU 自述 not real hw | **supported（未验证）** | 不得写通过；Gate-L 组成/后置环需 Lead/用户口径（IR-06） |
| 13 | 独立评审：仅 R1–R20 非审计级；当前树需 L2/L3（verify-release/L-02） | independent-review-2026-12-20；release-independent-review-plan；本报告 §0.2 | **supported** | 本次= L2 受限只读；非 L3；无响应闭环（IR-09） |
| 14 | B4-R1 收口/门 1747/0/6/146/914.2s | 台账/HANDOFF/commit 时间线；无原始门日志；未复跑 | **partly（记录一致，未独立复核）** | 需归档原始日志/候选重跑（IR-04/10） |
| 15 | B4-R2 收口/门 1749/0/6/146/913.2s（precheck 468.5s；完整 conformance；evidence OK；`a76930d7`+`008a7da8`；manifest tests=1749/B4-R3） | 台账 L35、commit、HANDOFF、manifest 一致；无原始门日志；未复跑 | **supported as recorded（记录/提交一致；未独立复核原始日志）** | 不改变 P0 未关闭/Gate-L 未过；grammar/groups 漂移仍在（IR-04） |
| 15b | B4-R3 自动开始 | manifest round=B4-R3/40 | **recorded** | 新轮 WIP 不计入本报告 |
| 16 | 17 §3.6.2 #1/#2/#5/#8/#9 状态（release-checklist） | 真实负载旧 commit、22 对历史、conformance 旧、edition 草案 12-11 | **partly（未满足候选要求）** | 候选 C 重采/重测（IR-04） |

---

## 5. P0 GAP-03/07/25 专项判断（是否 PARTIAL、证据是否够、是否写成已解决）

1. **状态**：三者均 **PARTIAL / 未关闭**（`22`、`readiness.gap_summary`、`三环`、`HANDOFF`）；`readiness.gate.open_p0=[GAP-25,GAP-07,GAP-03]`。**未见**“已关闭/已解决/完成”的越界表述；`gap-*` 证据与台账均以“仍 🟡/未关闭”收尾。**结论：未发现把 PARTIAL 写成已解决。**
2. **“计划”是否写成“完成”**：
   - GAP-25：`gap-25-compiler-correctness-plan.md` 明确“未关闭/出口条件未全绿”；B4-R1 是实测优化收口，B4-R2 台账“完成，待门/提交回填”仅指实现/待门，不是 GAP 关闭；**未发现把计划写成已关闭**。
   - GAP-03/07：`gap-03-*`/`gap-07-*` 每轮以“仍 🟡/余项”收尾；收口清单/设计 OQ 不等于完成；**未发现把计划写成已关闭**。
   - 需注意的**口径缩水**：`三环`/`22` 部分行以“本轮/近期增量”长文叙述，易让读者高估完成度；`22` GAP-07 “仍缺”清单又滞后（IR-12）。建议按“总数/已做/未做/关闭条件”结构化刷新，而不是长流水账。
3. **证据是否足够**：**不够关闭**。缺：① 前述逐项关闭条件对应的最新证据（尤其 GAP-03 并发/SMP/litmus/ISR、GAP-07 页表/validate/DMA/解映射、GAP-25 Linux 全量/parser 等价/真机）；② 候选 C 上重生成且无漂移的证据包；③ 独立评审审计级闭环；④ 门/CI 原始日志与候选绑定；⑤ B4-R2 门记录已通过（1749/0/6/146/913.2s）但原始日志未归档、本评审未重跑。现有证据可作为“增量进展”，不能作为“P0 关闭”。
4. **是否可 waiver**：**否**（`22` L428；`三环` L151；`release-checklist` §4.1）。本评审**不建议**任何 P0 waiver；用户/Lead 不能以“语言核心先/后续环”绕过 P0 关闭；如用户决定先收语言核心，只能如实写“Gate-L 未过 + 未完成项/后续环依赖”，1.0 仍未完成、不得发布（`release-checklist` L32/L125）。

---

## 6. 发布/验收风险（区分 Gate-L 必须 vs 环境/后置；阻断/条件/owner）

| 风险 | 现状（证据） | 分类 | 阻断/条件 | Owner |
|---|---|---|---|---|
| P0 GAP-03/07/25 未关闭 | PARTIAL；关闭条件未满足 | **Gate-L 必须；不可 waiver** | 阻断 Gate-L/发布 | 主线+Lead |
| P0 损失（数据损坏/静默错值/无法启动/无法回滚） | 29/29 故障注入未执行；P0 损失四类无安装级证据（IR-03） | **Gate-L（GL-10）+发布必须；不可 waiver** | 阻断发布；需隔离环境执行 | 修复/发布线+Lead/用户（L-10/E-13） |
| F-01 SBOM/许可 MIT vs MITNC | 快照未修；修复已放行（IR-07） | **Gate-L（COMMON-01/GL-10）+发布必须** | 阻断发布/资产签核；可立即修 | 修复 AI |
| F-03 资产/SHA 不一致 | full/portable 不符、Inno 未列、旧 commit（IR-08） | **发布必须**（候选资产/干净 VM 前提） | 阻断 clean VM/发布证据 | 修复/发布线+Lead |
| 故障注入/升级/回滚/离线 smoke 缺 | REL-04/REL-07 MISSING；F-02 | **Gate-L（GL-10 S-4/S-5）+发布** | 阻断；需环境+脚本 | 修复/发布线+Lead |
| 证据过期/漂移/未绑定 C | 12 stale+2 missing；drift 9/11；旧 commit（IR-04） | **Gate-L P0 证据必须** | 阻断 P0 关闭/签核；候选 C 重生成 | 主线+Lead（E-14） |
| Linux 宿主原生全量 | 未执行；CI Windows-only；路线已批未落（IR-05） | **Gate-L P0（GAP-25/GL-01/GL-11e）必须** | 阻断 P0 关闭；需 spike+Linux CI | 主线+Lead/CI |
| 真机/干净 VM/Fedora/RHEL/离线/arm64 | ENV_BLOCKED；QEMU 非真机（IR-06） | **Gate-L（GL-11d/GL-01/§18.8）组成；部分后置环依赖** | 不可静默 waiver/写成通过；需用户环境或如实记录 Gate-L 未过 | 用户/Lead（环境/口径）+修复线 |
| 独立评审/GAP-31 | 仅 R1–R20 非审计级；本次 L2 受限只读；无响应闭环（IR-09） | **Gate-L（GL-09/GL-11d/GAP-31）必须；R-09** | 阻断“独立验证完成”声明；候选 C 复评/L3 | Lead/用户+评审员 |
| CI/Release 当前候选未核验 | 无 gh/token；近期 CI 待回填；门日志未归档（IR-10） | 发布/证据链必须 | 条件：候选 C 重跑并记录 | Lead/主线 |
| 文档/状态滞后 | 18 BI 25→32；22 GAP-07 余项；manifest gate 文本；release notes 旧（IR-11/12） | GL-07/条件 7/诚实状态 | 条件：收口前刷新 | Lead/主线/docs-delivery |
| GL-05 桌面 HTML 与提交教程不同步 | 重建 292,758 B vs 桌面 292,608 B；diff 1 段；当前 md 复跑 19/19（IR-13） | GL-05 交付质量/可复现性（非 Gate-L P0） | 条件：重建 HTML + 重生成/引用 tutorial-blocks 证据 | docs-delivery + Lead 复核 |
| R-06 CI 接入（WIP） | 提案/runner/ci-gate 证据已提交（e83d78a7；约 26s；3 pass/1 warn）；`ci.yml`/`check.ps1` 接入 WIP 未提交、未在 CI 跑 | GL-07/条件 7 收口 | 条件：提交后门/CI 验证；`contract-bi` 待 18 §1 修后 `-StrictBi` | 主线/Lead |
| COMMON-01 签核 | 5 项未签；实际使用未达成；F-01 冲突 | **Gate-L 共同门** | 阻断签核；非代码可单独解决 | Lead/用户+AI-1/修复 |
| 历史 v0.x 标签/dev-latest 口径 | 无 v1.0 tag；GitHub Releases 未查 | 记录/沟通 | 条件：发布说明区分；不声称已发布 | Lead/用户 |

**Gate-L 通过 ≠ 真机/后置环完成**：`release-checklist` L125；本评审同意。**“语言核心先收”**只能作为范围/顺序决策，必须如实写 Gate-L 未过/未完成项/后续环依赖；不得写成 Gate-L 通过、1.0 完成或可发布。

---

## 7. 签署条件（Gate-L / 1.0 / 发布；当前均未满足）

### 7.1 关闭 P0 与 1.0 门（Gate-L 前置）
1. GAP-03/07/25 按 `22` 关闭条件逐项有**当前候选 C** 的代码/测试/证据；由主线/Lead 签核；**不得 waiver**。
2. 17 §3.6.2 九条在候选 C 上全过；#4 清零；#1 真实负载 D73/D70 复采；#2 重测；#5 H0–H4（D103）与 H2/H3；#6 Tier 1 Win+Linux（Linux 原生全量）；#7 文档/诊断/关键字/语法/CLI 一致；#8 §17.10 契约；#9 edition 政策。
3. Linux 宿主原生全量在候选 C 上通过（CI 或等价独立环境），原始日志/哈希归档；GAP-25 关闭条件 5 条全绿。
4. P0 损失四类经隔离环境故障注入/升级-回滚-离线验证无 P0；F-02/F-04 完成并回填；P0 损失不得 waiver。
5. GL-04b/e/f、GL-08、GL-09、GL-10、GL-11a..k（含 GL-11d 如实口径）逐项有证据/状态；GL-05/06/07 达标并签核；COMMON-01 五项签核；§18.8 收口（环境项实跑或如实列未验）。**D103 全部设计清单项属 1.0，但 Gate-L 只判 Gate-L 组成**；不得把 1.0 其他线路完成度混同 Gate-L。
6. 真机/干净 VM/Fedora/RHEL/离线/arm64：要么实跑证据；要么用户/Lead 明确记录为 Gate-L 未过+后续环依赖（不写通过、不改写为已验）。QEMU/UEFI 仿真可作补充，不得称真机。

### 7.2 发布（在 Gate-L 通过后另判）
1. 候选 commit C 冻结（代码/测试/证据脚本不再变；记录 commit/tree）；证据重生成完成（报告 `commit/git_head==C`；stale=0；drift=[]；manifest 刷新；原始日志/哈希归档）。
2. F-01/F-02/F-03/F-05/F-06/F-07 修复；候选资产集（full/portable/deb/rpm/Inno/tar + sums + provenance）经 `install-verify-artifacts -Strict` OK；SBOM/许可=MITNC；禁用内容 0。
3. 干净 Windows VM/Fedora-RHEL/干净 Linux/离线/升级-降级-回滚实跑并回填；p0 损失=0；发布检查表逐项签核（Lead+用户）。
4. CI/release 当前候选实跑绿并记录 run/commit/digest；发布说明如实（MITNC、D48 不签名、未验/后置/限制、哈希、回滚步骤）；不写“已发布/可用/真机全验/1.0 完成”。
5. 独立评审：本报告或后续候选 C 复评/外部 L3 完成；发现闭环；R-09 签核。

### 7.3 本独立评审的接受条件（R-09/GAP-31）
- Lead/用户**明确接受**本次为“独立 L2 受限只读审计”（范围/限制见 §0.2/§8）；或要求补做执行级 L2/外部 L3。
- 被评方（主线/修复/文档/验证/Lead）对 IR-01..IR-13 逐项响应（修复/证据/锁定边界/拒绝理由；IR-14 为已核实项，无需响应）；候选 C 冻结后复评；**未处置的 P0/P1 不得签核**。
- 本报告**不关闭** GAP-31/GL-09/GL-11d；不能在仅有本报告时宣称“审计级独立验证完成/1.0 发布”。

---

## 8. 未覆盖、限制与置信度

**未覆盖/未执行**：
- cargo/测试/全量门/conformance/bench/soak/H2/H3/H4/全量差分重跑；QEMU/VM/安装器/干净环境/真机/离线/升级回滚/故障注入；GitHub live CI/release/资产查询（无 gh/token）。
- 编译器语义/代码安全全量审查（仅抽查 R21 修复点与文档/证据）；B3-R1–R21/B4 全 diff 逐行；R1–R20 逐项重审。
- 产品线（编辑器/Pure/嵌入式/UI/驱动/服务器/兼容/包验证等，D72 后置）；GAP-26 认证；外部人类/第三方 L3。
- 门后窗口：本评审主体在 B4-R2 门中只读完成；门于 13:45:20 通过、13:46:32 出现约 4 秒锁空闲，随后 verify-release P2 提交锁（13:46:36，“P2 commit <5min”）占用；**13:47:40–13:48 锁空闲窗口**已用现有二进制完成只读定向复核（`lanc test dogfood` 23/23、`manual-verify` 26/26、`manual-tutorial-check` 19/19、`contract-bi` fail=1；见 §0.2/§2）。**仍未复跑** cargo/全量门/QEMU/VM/干净环境/构建；B4-R2 门结果已由 commit/台账记录，可核对但未重跑原始日志。

**置信度**：
- 对“Gate-L 未过/1.0 未完成/无发布”“P0 未关闭”“29 例未执行”“F-01/F-03”“18 四面对齐”“GL-06 1,114/23”“GL-05 26/26、19/19”“QEMU≠真机/ENV_BLOCKED”为**高**（文件/独立复算/JSON 直接支持）；对“GL-05 桌面 HTML 与提交教程一致”为**高（否）**（独立重建 + diff，IR-13）。
- 对“B4-R1/R2 门记录”（已由 commit/台账落盘）为**中**（记录/提交/时间线一致，但原始门日志未归档、未复跑）；对“当前候选 CI/Release 结果”“R21 修复运行期正确性”“未来候选 C 证据”为**未验证/低**（仅记录/静态，未复跑/未出）。
- 对代码级语义/静默错值/安全残余风险：**未覆盖**，不能据本报告判“无静默错值”；这是后续候选 C 的 conformance/差分/探针/独立验证与 L3 的职责。

---

## 9. 需 Lead/用户决策项

| # | 决策 | 选项/建议 | Owner |
|---:|---|---|---|
| D-1 | 接受本次独立评审级别与 R-09/GAP-31 处置 | A) 接受 L2-read-only（记录限制，R-09 仍待候选 C 复评/L3）；B) 补执行级 L2（独立环境跑关键命令）；C) 外部 L3。**建议：A+候选 C 复评；对外发布前补 B/L3** | Lead/用户 |
| D-2 | Gate-L 收口范围/顺序（真机/GL-11d 与 D72 后置） | 继续按 D103 全做；若“语言核心先收”，须明确记录 Gate-L 未过+后续环依赖，**不得写 Gate-L 通过/1.0 完成/可发布** | 用户/Lead |
| D-3 | 修复 AI 优先级/窗口 | F-01（最急，可立即）→ F-02/F-03 → F-05..F-07；F-04 待环境；破坏性用例需 L-10/E-13 隔离环境 | 用户/Lead/修复 |
| D-4 | Linux 全量 + CI | 已批：主线 spike + GH Actions Linux full；R-06 最小接入（owner 主线）；gh/token（E-11）用于 CI/release 核验；归档原始日志 | Lead/主线/用户 |
| D-5 | 18/状态收口 | **18 §1 “25→32” 已由 `fd97a71b` 修复；`contract-bi` 复跑 PASS**（6 `user_*` 有 WIP）；余：BI 单一源决策、R-03 termcheck、R-06 接入提交与 CI 验证、刷新 `22` GAP-07 余项/`manifest.gates.gate_l`/release notes、历史 v0.x 标签口径、重建 HTML（IR-13） | Lead/主线/docs-delivery |
| D-6 | 环境提供 | 真机 x86_64/UEFI、Cortex-M/SBC、SMP/DMA/IOMMU、多机、干净 VM、Fedora/RHEL、离线、arm64：提供或明确记录 ENV_BLOCKED/未验；不写通过 | 用户/Lead |
| D-7 | 候选冻结 C + 证据重生成 + 复评 | 指定 C；E-14 窗口；重生成/重跑（conformance/real-bench/H2/H3/elf/linux-audit/evidence-counts）+ manifest 刷新（WIP 已刷 69/95、226，与当前 spec 一致；报告仍 65/77 旧）；复评本报告发现 | Lead/主线/verify-release |
| D-8 | 恢复窗口/挂起项 | **用户 2026-12-22 14:00 起暂停；晚上恢复**；本报告/计划/发现已到可提交边界；恢复后优先：响应矩阵/候选 C 复评、F-01/F-03/F-02、R-06 CI 验证、Linux full + spike、环境项、HTML 重建、证据重生成、L2/L3 定级 | 用户/Lead |

---

## 10. 响应矩阵模板（被评方填写；复评用）

| 发现 | 严重度 | Owner | 响应（修复 commit/证据/锁定边界/拒绝理由） | 状态（open/fixed/accepted-risk/rejected） | 复评结论 |
|---|---|---|---|---|---|
| IR-01 Gate-L 未通过 | P0 | 主线+Lead | | | |
| IR-02 P0 GAP 未关闭 | P0 | 主线+Lead | | | |
| IR-03 P0 损失/故障注入 | P0 | 修复+Lead/用户 | | | |
| IR-04 证据过期/漂移 | P1 | 主线+Lead | | | |
| IR-05 Linux 全量 | P1 | 主线+Lead | | | |
| IR-06 真机/环境 | P1 | 用户/Lead+修复 | | | |
| IR-07 F-01 | P1 | 修复 AI | | | |
| IR-08 F-03 | P1 | 修复+Lead | | | |
| IR-09 独立评审闭环 | P1 | Lead/用户+评审员 | | | |
| IR-10 CI/Release 核验 | P2 | Lead/主线 | | | |
| IR-11 18/BI/CI 收口 | P2 | Lead/主线 | 18 §1 已修（fd97a71b）；contract-bi PASS（13:54 复跑）；R-06 WIP/BI 单一源/termcheck 待收 | 部分处理；余 open | |
| IR-12 状态/文档滞后 | P2/P3 | Lead/主线 | | | |
| IR-13 桌面 HTML 过期 | P2 | docs-delivery/Lead | | | |

**复评触发**：候选 C 冻结/证据包重生成/IR 中 P0/P1 有修复或状态变更/F-01/F-03 修复/18 §1 修正/CI 接入/环境就绪后实跑；复评至少覆盖：C 上证据绑定、P0 关闭证据、F-01/F-03、Linux full、故障注入、独立验证范围、状态声明。

---

## 11. 签署与声明

- 评审员：独立评审 AI `independent-review`（独立上下文、只读、未参与被审实现/证据/文档编写）。
- 评审时间：2026-12-22 13:27–13:52（Asia/Shanghai）；快照与限制见 §0。
- **结论**：**Gate-L 未过；1.0 未完成；不满足发布/验收条件；无正式发布。** 本报告不构成 Gate-L 通过/1.0 完成/发布/可使用声明，不替代 Lead/用户决定，不替代 P0 关闭证据、环境实跑、外部 L3 审计。
- 被审对象/文件未被本评审修改；本评审只写 `docs/l9.5/independent-review-*`。
- 评审报告/计划/发现机读版：`docs/l9.5/independent-review-plan-2026-12-22.md`、本文件、`docs/l9.5/independent-review-findings-2026-12-22.json`。

---

## 12. 快照后补记（评审窗口内变更；如有）

- 评审期间（13:27–13:52）：HEAD `7a4fc56e` → `480a2aec`（Lead 环境/决定，13:31:42）→ `a76930d7`（B4-R2 代码；13:46 前）→ `008a7da8`（B4-R2 状态收口；13:46:2x）；**B4-R2 全量门于 13:45:20 通过**（1749/0/6/146/913.2s；precheck 468.5s；完整 conformance；evidence OK），`008a7da8` 更新 manifest（tests=1749、round=B4-R3/40、updated 13:46:14）。**本评审未重跑该门；原始门日志未在仓库归档**；grammar 64/26、groups 211 与 evidence-counts（e143a7c4/13:21:53）漂移未随 R2 修正（IR-04）。
- 13:46:36–13:47：verify-release 二期持锁提交 **`8951e5c3`**（release-checklist/故障注入/独立评审计划/CI 缺口/证据重生成/F-M-L-E 追踪；验收见 Lead 后续）。13:48：docs-delivery 三期提交 **`e83d78a7`**（R-08 README/契约计划对齐、R-04 `contract-bi` 只读对照 fail=1、R-10 分诊、R-06 提案+`contract-ci` runner+`gl-07-ci-gate` 证据；**18 未改**）。13:48 后：主线/Lead WIP 修改 `.github/workflows/ci.yml`、`scripts/check.ps1`（R-06 接入）与 17/19/22/24/三环/BOMB-01/全栈 文档；**未提交、本评审未审/未复跑**。
- **快照时（`e83d78a7`）状态**：**未见 F-01 修复、`18 §1` 修正（当时仍 25 vs 32）、R-06 接入提交、HTML 重建**。
- **提交前复核（13:54–13:56；不改变本报告对快照的判定，仅记录快照后已落盘/在途状态）**：
  1. **`fd97a71b`（Lead）**：验收 verify/docs 二期+三期；**18 §1 “内建名索引（25）→（32）” 已修**；F-05..F-07 待修登记；NPU/GPU/L10 旧口径清理（并新增未提交 `设计文档/25-NPU、GPU与加速器设计.md` WIP）；B4-R2 收口/B4-R3 状态。`431fcf93`：补 F-05..F-07 待修。`e45db80a`：**14:00 暂停 AI 轮次/任务**（AGENTS 顶部同步；晚上恢复）。
  2. **IR-11 的 18 §1/BI 项在快照后已处理**：13:54 复跑 `contract-bi.ps1 -CheckOnly` → **PASS（0 fail / 0 warn / 3 info）**；工作树另有 docs-delivery 把 6 个 `user_*` 补入 18 §7 的未提交 WIP（`contract-bi` 对当前工作树 0 warn）；`contract-all` 仍以 13:3x 复跑结果（fail=0/warn=1 `termcheck`/info=5）为准，R-03/R-06 是否清零需门/CI 复评。**BI“单一源生成”仍缺**（`contract-bi` 是只读对照，不是生成器；R-04 的单一源决策仍待 Lead）。
  3. **R-06 接入（WIP，未审）**： `.github/workflows/ci.yml`、`scripts/check.ps1` 已改为接入 `contract-all -CheckOnly` + `manual-verify` + `manual-tutorial-check`（blocking）；`scripts/check.ps1` 自 13:48:57 起持锁运行（含 R-06 步骤；cargo/lanc/QEMU 在跑），`docs/l9.5/r06-ci-min-gate-and-manifest-refresh-2026-12-22.md` 未提交；**本评审未审/未复跑该门**；R-06 最终结果以 Lead/主线回填为准。
  4. **docs-delivery 在途 WIP（未审）**：`dogfood/editor-core/src/{file_tree,lsp_msg}.man` 修改 + 新增 `command_history/search/selection.man` 等、`manual-qemu-verify.ps1`、`docs/manual/examples/qemu/`——GL-06 D0 行数/测试数/证据会变，本报告 1,114 行/23 tests 仅对应 `e83d78a7` 快照；复评时以新提交为准。
  5. **仍未处理**：**HTML 仍 292,608 B @13:16:21（IR-13）**；**F-01 dist 未改（IR-07）**；`dist/out`/资产未重建（IR-08）；29 例故障注入未执行（IR-03）；Linux 全量/真机/环境未变（IR-05/06）；GAP-03/07/25 未关闭（IR-02）；R-06/BI 单一源/termcheck 待收（IR-11）。**WIP manifest 已刷 grammar 69/95、groups 226（与当前 spec 69 规则/95 样本、226 组一致；我独立计数）；`conformance-report.json` 仍 65/77/226 旧证据 → 候选仍需重生成**（IR-04）；`manifest.gates.gate_l` 与 `22` GAP-07 余项仍陈旧（IR-12）。
  6. **暂停**：按用户指示 14:00 起暂停；本报告/计划/发现已到可提交边界；**未完成项挂起：候选 C 复评、执行级 L2/L3、响应矩阵、环境实跑、证据重生成、F-01/F-03/F-02/F-04/F-07、R-06 CI 验证、HTML 重建、18/BI 单一源、R-03**；晚上恢复后按 Lead/用户安排继续。
  7. **提交时状态（14:08；HEAD `45c11e59`）**：主线 B4-R3 收口——`66f84b78` **R-06 最小 CI 接入落地**（`scripts/check.ps1` 新 blocking Step：contract-all -CheckOnly + manual-verify + manual-tutorial-check；`ci.yml` Windows step）+ **M-02 manifest 刷新**（grammar 69 规则/17 决策/11 优先级/5 测试/95 样本=85 接受+10 拒绝；groups 226；conformance 108+118=226；报告 commit 标 stale/M-01 待重生成；tests 1749；commit=66f84b78；updated 14:07:33）；`e7249d7e` 状态收口；**含新步骤全量门 1749/0/6/146/996.5s + EVIDENCE OK**（记录值；本评审未重跑）；`ci.yml` 新 step **CI 待回填**（需实跑验证）；**B4-R3 收口后停止、不自动开 B4-R4**。故：**IR-11 的 18 §1/BI 计数与 R-06 接入已随 `fd97a71b`/`66f84b78` 落盘**（`contract-bi` 复跑 PASS；R-06 全量门记录通过，CI 实跑待验证；BI 单一源/termcheck 仍待）；**IR-04 的证据重生成仍未做**（manifest 已新 69/95/226，而 `conformance-report.json` 仍旧 65/77/226、commit 4dd21e9 → 报告过期/漂移仍在）；**IR-07（F-01 dist）、IR-08（资产）、IR-13（HTML 292,608 B@13:16:21）仍 open**；docs-delivery 在途 WIP（dogfood 新模块、qemu 示例/`manual-qemu-verify.ps1`、18 §7 补 6 `user_*`）与 verify-release P3（Linux 可移植性扫描/spike、证据包索引）**未提交、未审**，暂停挂起。**评审结论不变：Gate-L NOT PASSED / 1.0 NOT COMPLETE / NOT READY TO RELEASE。**
