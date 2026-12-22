# 独立评审恢复后只读复核（addendum；2026-12-22 17:20–17:3x）

> 角色：独立评审 AI `independent-review`（`task-9`；L-02/L2 只读；用户 17:20 恢复）。**本文件是首期报告的 addendum，不改 `independent-review-report-2026-12-22.md` 原始结论/发现**；只记录恢复后只读复核、状态变化与新增观察。
> 快照：2026-12-22 17:20–17:3x（Asia/Shanghai）；HEAD `d965d547`（恢复文档）；已落盘提交：`33489e7d`（docs 四期停点/18 §7）、`c66d3ec9`（verify 三期 spike/事实索引）、`fd97a71b`/`431fcf93`/`e45db80a`/`06970eb3`（Lead 验收/18 §1/F-05..F-07/暂停/NPU）、`66f84b78`+`e7249d7e`+`45c11e59`（R-06 + M-02 + B4-R3 收口）。
> 只读约束：**未跑 cargo/check.cmd/QEMU/VM/构建/全量门**；未抢门/锁；未改被审对象；只写 `docs/l9.5/independent-review-*`；无 gh/token，不写 live CI 通过；未因“已落盘/文档声明”关闭任何发现。
> 关联：`independent-review-response-matrix-2026-12-22.md`（IR 状态/关闭条件）、`independent-review-rereview-plan-2026-12-22.md`（候选 C 复评）、`independent-review-response-status-2026-12-22.json`（机读）。

## 0. 一句话结论

**Gate-L 仍 NOT PASSED；1.0 未完成；不满足发布；无正式发布。** 恢复后落盘进展集中在 **R-06 最小 CI 接入 + M-02 manifest 刷新 + 18/BI 对齐 + verify Linux spike（静态）+ B4-R3/R4 收口 + F-01/F-07 修复 + docs 四期**；**P0 GAP-03/07/25、29 例故障注入、F-03、Linux full（首跑失败在 Preflight；新 run 待回填）、真机/环境、证据重生成、独立评审闭环均未关闭**。提交前最终复核（17:56–17:59）：**IR-13 `CLOSED_BY_REVIEW`（P2；docs `604a927f`；committed-md 重建 303,194/`fa3dd66f…` = 桌面 HTML）**；**IR-14 二次复现（`d78d3c94` 追加 4 份）经 Lead `60742ee8`+`cd285e26` 再修 → `CLOSED_BY_REVIEW`（P2；57 行/4,795 字符/1 H1）**；**IR-07 `FIXED_AWAITING_REVIEW`（F-01 `0ad68c9d`；MIT findings 清零；残余 stage hash/commit=F-03；未关闭）**；**F-07 已修（`3a46d68e` release notes 重写；IR-12 仍因 gate_l/open_*/22 陈旧为 PARTIAL）**。**首期 13 项中 1 项关闭（IR-13，P2）+ 新增 IR-14 关闭（P2）；P0/P1 0 项关闭**；18/BI/R-06 → `PARTIAL`；其余保持 `OPEN` 或原状态。

## 1. 恢复后已落盘变化（核对）

| 变化 | commit | 核对结果 |
|---|---|---|
| R-06 最小 CI 接入 + M-02 manifest 刷新 | `66f84b78`（代码/CI/manifest）+ `e7249d7e`（状态）+ `45c11e59`（回填） | `check.ps1` 新 blocking Step（contract-all -CheckOnly + manual-verify + manual-tutorial-check）；`ci.yml` Windows step；本地全量门含新步骤 **996.5s / 1749 / 0 / 6 / 146 行 / EVIDENCE OK**（记录于 `r06` 文档/commit/台账；**未重跑、无原始日志归档**）；CI 实跑**待回填**（`r06` 自述“未回填前不宣称 CI 已绿”）；crates 零改动；测试 1749 |
| M-02 manifest 刷新 | `66f84b78`/`e7249d7e` | manifest：commit `66f84b78`、tests 1749、grammar **69/17/11/5/95（85+10）**、groups **226**、conformance 块 108+118=226（**标 stale/M-01 待重生成**）、`evidence_reports` 标 stale；独立计数 `man-grammar.ebnf` 69 规则、`grammar-samples.json` 95 样本 → 与 manifest 一致；**conformance 报告仍 `4dd21e9`/65 规则/77 样本** → 证据漂移仍在 |
| 18 §1 25→32 | `fd97a71b` | 18 L14 现“内建名索引（32）”；`contract-bi` 0 fail 已确认 |
| 18 §7 补 6 个 `user_*` | `33489e7d` | 18 §7 BI-09 行含 `user_ptr_from/user_ptr_addr/user_slice_from/user_slice_addr/user_read_bytes_checked/user_write_bytes_checked`；`contract-bi` **0 fail/0 warn/3 info PASS**（独立复跑，17:22） |
| verify 三期 Linux spike + 事实索引 | `c66d3ec9` | 静态分析：76 lanc 测试文件/924 tests + 45 其他/657 tests；A-01..A-14；Linux full v1 最小定义；**未执行**；P3 追踪：F-01/F-05/F-06 未复核；L-01 已决策、L-02 进行中、L-05 已批、其余待 Lead/用户；新增 L-12..L-17 候选；**不是 Linux full 通过** |
| docs 四期停点 | `33489e7d` | 18 §7 已提交；D0 扩展（`selection/search/command_history` 等）+ QEMU 示例（`uart/asm/cap_mmio`）+ `manual-qemu-verify.ps1` 为**未提交 WIP**；17:2x 仍在推进（tutorial md 17:25:23、**桌面 HTML 17:26:28 重建为 303,194 B/`fa3dd66f…`**、`gl-05-manual-verify` 26/26@17:26:27、`gl-05-tutorial-blocks` 19/19@17:26:00、dogfood 8 文件/2,287 行/42 tests 静态、QEMU 3/3 目标机）——**未提交/未复评/未验证**，不计入关闭（IR-13 → 已修待复评） |
| 恢复文档 | `d965d547` | HANDOFF 顶部恢复指令（B4-R4/修复 F-01/task-7/8/9）；**但 HANDOFF 仍有 8 份重复副本（IR-14）** |
| B4-R4 在途 WIP | 未提交 | `crates/lanc/tests/{checks,cli}.rs`（A-02/A-03 适配）、`ci.yml` 新增 `linux-full` 观察期 job（`continue-on-error: true`；注释自述不计入 GAP-25/L-01/1.0）、`docs/l9.5/ci-linux-full-job-draft-*.yml`、`linux-test-portability-{handoff,patch-proposals}*.md`、`scripts/linux-verify-{preflight,skip-audit}.sh`；写本文件时 cargo/hardwarecheck/lanc 在跑、17:26 锁被占（空内容）。**未提交、未审、未跑**；`target/debug/lanc` mtime 13:12:11 已旧于 WIP 源 17:22:11 → `contract-all` 的 `binary_stale` warn |

## 2. 独立只读复核（本次实际执行；17:2x；不写被审对象）

| # | 命令/方法 | 结果 | 说明 |
|---:|---|---|---|
| 1 | `scripts\verify-release-readiness.ps1 -NoWrite` | exit 0；head=`d965d547` dirty=15 `gate_running=True` lock=False；**31 项：0 EVIDENCE_PRESENT / 17 PARTIAL / 5 DEFECT / 2 MISSING / 6 ENV_BLOCKED / 1 BLOCKED**；open P0 `GAP-25,GAP-07,GAP-03`；GAP-31 OPEN；GAP-03/07/25 PARTIAL；verdict **NOT READY**；DEFECT：GL10-S4、GL11D-06、REL-01、REL-02、REL-06；MISSING：REL-04、REL-07；ENV_BLOCKED：GL11D-01/02/03/07/08、REL-05；BLOCKED：GL11D-04 | 与首期 31 项计数相同；未因 B4-R3/M-02/18 修而减少 DEFECT/MISSING/ENV（F-01/F-03/证据/故障/环境/评审未收） |
| 2 | `scripts\verify-evidence-regen-plan.ps1 -NoWrite` | items=14；**stale=12、ok=0、missing=2**；drift=8：grammar 69 vs 65；samples 95 vs 77；conformance commit 4dd21e9；real-bench/real-bench-release/linux-host-audit 30c05ef6；elf cde047e；manifest.commit 66f84b78 vs candidate d965d547 | 较首期 drift 9→8（groups 226=226 已对齐）；**报告过期/未绑定候选 C 未解**；EV-H3-OVERNIGHT/EV-SBOM-LICENSE 仍 missing |
| 3 | `scripts\verify-fault-injection-cases.ps1 -NoWrite` | cases=29（18 破坏性/11 只读）；**executed=0**；覆盖桶同首期（NONE=9、MANUAL_PLAYBOOK_ONLY=5、PARTIAL_D61_SMOKE_ONLY=1、PARTIAL_SCRIPT=4、PARTIAL=2、PARTIAL_TEST_SUITE=2、READONLY_AUDIT_AVAILABLE=6） | IR-03 未变 |
| 4 | `scripts\contract-bi.ps1 -CheckOnly` | **0 fail / 0 warn / 3 info → PASS**（2.4s；03=32 行/84 名；18 §7=32 条/84 名；源码 121 函数/31 类型/3 形式） | 18/BI 对齐已落盘；IR-11 该项已处理（待复评） |
| 5 | `scripts\contract-all.ps1 -CheckOnly` | **fail=0 / warn=2 / info=5 → PASS**（9s）；warn=`shipped_not_in_help_termcheck` + **`binary_stale`**（lanc 13:12:11 旧于 WIP `crates` 源 17:22:11）；`contract-cli`：15 子命令/34 长选项一致 | 已提交 HEAD `d965d547` 无 crate 改动 → 当时 warn=1；warn=2 是因 B4-R4 WIP；`termcheck` 仍未进 help（R-03 开放）；**不把 WIP 状态当已提交回归** |
| 6 | `build_html.py` 临时重建（`%TEMP%`）+ 桌面复核 | **17:26 前**：当前 md（17:25:23，128,466 B）→ 重建 **303,194 B / `fa3dd66f…`**；桌面仍 **292,608 B / `9d00933a…` @13:16:21** → 不匹配（IR-13 open、差距扩大）；**17:26:28** docs 已重建桌面为 **303,194 B / `fa3dd66fc5689719…`** → **与我的独立重建一致**；docs 记录/证据已更新但**未提交** | IR-13 → **已修（WIP）/待提交+复评**；`%TEMP%` 已清理；未因 WIP 关闭 |
| 7 | F-01 直读 | `dist/sbom.ps1` L7/37/66-67 仍 MIT；`make-rpm.py:67` MIT；`stage/LICENSE` MIT；`install-smoke.ps1:57` 夹具 MIT；`dist/**` 无修复提交（最新 mtime 12-19）；`待修` F-01 仍 `[ ]` | IR-07 **仍 open**（修复 AI 17:20 恢复，17:2x 尚无提交） |
| 8 | F-03 状态 | `dist/out` 仍 12-12/13 旧文件；`SHA256SUMS` 12-19 3 行；无重建/新候选资产；首期独立哈希（deb 匹配、full/portable 不符、Inno 未列）对象未变 | IR-08 **仍 open** |
| 9 | 状态/文档 | `manifest.gates.gate_l`（2530 字）仍陈旧；`open_p0` 长文本仍旧（GAP-07 仍写缺 UserPtr 等；open_p1=22）；`stage=B4-R3/40`；`22` GAP-07 余项陈旧/GAP-31 ⬜；`22` GAP-03/07/25 仍 PARTIAL；`17 §3.6.2 #4` 未变；release notes 仍 12-12；**HANDOFF 8 重副本** | IR-12 仍 PARTIAL；**IR-14 新发现（P2）** |
| 10 | 在途 WIP（只读观察，不作为证据） | verify evening snapshots（readiness 17:22:26 同计数；regen/install/readiness evening JSON 未提交）；docs QEMU verify **3/3**（17:22:40，`BLM`/`BLASM`/`BLBV`，QEMU x86_64 目标机，untracked）；docs D0（8 文件/2,287 行/42 tests 静态）、教程/证据（17:25–17:26）WIP；mainline R4 WIP（crates tests/ci.yml linux-full 观察期） | 未提交、未审；**不计入关闭**；QEMU 目标机≠真机/干净 VM/Linux；候选 C 复评时以提交为准 |
| 11 | 环境/CI 可核验性 | 无 `gh`/token；HANDOFF：B4-R1/R2/R3 等推送后 CI 待回填；`r06` 自述 CI 实跑未回填不称绿；无 B4-R1/R2/R3 原始门日志入库 | IR-10 仍 PARTIAL；不写 live CI 通过 |

## 3. IR 状态（与响应矩阵一致；本次 0 项关闭）

| ID | 首期严重度 | 当前状态 | 本轮依据（摘要） |
|---|---|---|---|
| IR-01 | P0 | **OPEN** | readiness NOT READY；open P0 三项；Gate-L NOT_PASSED；B4-R2/R3 仅增量 |
| IR-02 | P0 | **OPEN** | GAP-03/07/25 仍 PARTIAL；无关闭证据；GAP-07 余项陈旧 |
| IR-03 | P0 | **OPEN** | 29 例 executed=0；F-02 未交；P0 损失无安装级证据 |
| IR-04 | P1 | **PARTIAL** | M-02 已刷；regen stale 12/ok 0/missing 2/drift 8；报告仍旧；门日志未归档；C 未冻结 |
| IR-05 | P1 | **OPEN**（spike 静态已交） | Linux full 未跑；`linux-full` 观察期 job 为 WIP（未提交/未跑/不计入）；spike 静态 |
| IR-06 | P1 | **OPEN/ENV_BLOCKED** | 环境未变；GL-11d/GAP-31 OPEN；QEMU WIP 3/3 非真机 |
| IR-07 | P1 | **OPEN** | F-01 未修（dist 仍 MIT；无提交） |
| IR-08 | P1 | **OPEN** | F-03 未重建（dist/out/sums 旧） |
| IR-09 | P1 | **PARTIAL** | 本任务交响应矩阵/复评计划/recheck；无候选 C 复评、无各线响应、无 L3；GAP-31 OPEN |
| IR-10 | P2 | **PARTIAL** | R-06 已落盘 + 本地门记录；CI 实跑待回填；无 gh；原始日志未归档 |
| IR-11 | P2 | **PARTIAL**（18/BI/R-06 已落盘待复评） | 18 §1/§7 已修；contract-bi PASS；R-06 已落；contract-all fail=0/warn=2（termcheck+binary_stale）；R-06 CI 待实跑；BI 单一源/R-03 开放 |
| IR-12 | P2/P3 | **PARTIAL** | gate_l/open_*/22 GAP-07/release notes/历史标签未清 |
| IR-13 | P2 | **FIXED_AWAITING_REVIEW**（WIP；未提交） | 17:26:28 docs 重建桌面 HTML 为 303,194 B/`fa3dd66f…`，与我独立重建一致；gl-05 证据 17:26 重生成；**未提交，待复评**；17:26 前仍 292,608@13:16（已修待复评） |
| IR-14（新增） | P2 | **CLOSED_BY_REVIEW**（P2；17:35 复核） | Lead `a98a3839` 去重后 `HANDOFF.md` **52 行/4,352 字符/1 个 H1**；含当前恢复/B4-R4/F-01/L2/任务/维护约定；旧副本仅 git 历史；只读复核通过；如再出现旧副本追加再报 |

## 4. 新增发现（task-9 复核）

### IR-14 [P2] HANDOFF 8 份重复副本（状态入口矛盾）— 已修并复核关闭
- **原证据（17:2x）**：`HANDOFF.md` 472 行/81,318 字符；8 个 `# Man 语言开发 · 交接文档（新窗口第一读）`（L1/68/126/184/242/300/358/416）；副本含“B4-R2 进行中”“B4-R3 进行中”“暂停中”“WIP ci.yml/check.ps1”等旧状态；`HEAD` 版本同样 8 份；顶部当前恢复指令（L6–12）与旧副本并存。
- **影响**：HANDOFF 是“新窗口第一读/当前状态”入口；重复旧状态会误导 AI/评审/交接（非 Gate-L 通过声明，但削弱状态可信度/可审计性）。
- **修复与复核（17:35；Lead `a98a3839`）**：`HANDOFF.md` 现 **52 行 / 4,352 字符 / 1 个 H1**；内容含 17:20 恢复、B4-R4（gate 进行中/WIP）、F-01 仍开放、L2/`bf31096b`、task-7/8/9、IR-13/IR-14、维护约定“禁止追加/复制旧副本”；旧副本仅 git 历史；与 manifest/台账/待修无矛盾发现。**复核通过 → `CLOSED_BY_REVIEW`（仅 P2 文档项）**；若再出现旧副本追加，重新开项。

### 其他观察（非新发现/仅记录）
- `gl-07-bi-contract` 已 0 fail/0 warn（`33489e7d`）；`contract-all` 在已提交 HEAD 仍 warn=1（termcheck，R-03 开放），WIP 下 warn=2（binary_stale）。
- 文档 WIP 在途（tutorial/gl-05/gl-06/dogfood/QEMU）、verify evening snapshots 在途、B4-R4 WIP 在途；本文件快照后仍会变化；**候选 C 复评时以提交/冻结为准**。
- 首期已核实项（QEMU/cross-build ≠ Linux full/真机；29 例未执行；F-01/F-03；证据过期；独立评审 L2 限制）**结论仍成立**；恢复后无相反证据。

## 5. 未覆盖/限制（本次 recheck）

- 未跑 cargo/check.cmd/全量门/QEMU/VM/构建/干净环境/真机/故障注入；未做代码语义/安全审计；未查 GitHub live CI/release/资产（无 gh/token）；未做候选 C 复评/响应闭环；未做外部 L3。
- B4-R4 WIP、docs P4 WIP、verify evening snapshots 未提交 → **未纳入本 recheck 判定**；R-06 本地门 996.5s 为记录值（未重跑/原始日志未归档）；`r06` 文档中“门期间仅 docs 提交/代码树稳定”未独立复核。
- 本文件是 L2 只读 addendum；**不关闭 GAP-31/R-09/Gate-L**；不替代 Lead/用户决定。

## 6. 需 Lead/用户决策（本轮补充）

1. **L2/L3 定级**：接受本次为 L2 只读（含响应矩阵/复评计划/recheck，限制已记录），还是补执行级 L2/外部 L3？R-09/GAP-31 如何签核？
2. **P0 不 waiver**：GAP-03/07/25、P0 损失/故障注入保持不得 waiver；复评前不签核“Gate-L 通过/1.0 完成/可发布”。
3. **F-01 优先**：修复 AI 已恢复；请给 F-01 交付时点/commit；F-02/F-03/F-05..F-07 顺序；F-04/故障注入需 L-10/E-13。
4. **R-06 CI 实跑 + Linux full**：R-06 新 step 的 CI 实跑回填；B4-R4 `linux-full` 观察期 job 何时首跑、观察期转门禁条件（连续绿/跳过审计/原始日志）；E-11（gh/token）。
5. **候选 C 冻结 + 证据重生成（E-14）+ 复评触发**：按复评计划执行；P0/关键证据未绑定 C 前不建议发布。
6. **IR-14 HANDOFF 去重**、IR-12 状态刷新（22/manifest/release notes）、**IR-13 HTML 重建**（docs P4 在途）——Candidate 收口前处理。
7. **环境**：真机/干净 VM/Fedora/RHEL/离线/arm64/多机——用户提供或记录 Gate-L 未过+后续环依赖；不写通过。
8. **BI 单一源/R-03**：接受“只读对照+人工维护”并收口，还是做生成式/白名单；是否纳入 `-StrictBi`/CI。

## 7. 复评后下一步（不自动开新审项）

- 等 F-01/F-03/F-05/F-06、HTML（IR-13）、R-06 CI 回填、Linux full 首跑、证据重生成、候选 C 冻结等**触发**（见 `independent-review-rereview-plan-2026-12-22.md` §2）后做**预检/复评**；每次只读、只写 `independent-review-*`；不抢门/不抢锁；未验证不写通过；P0 不 waiver。
- 当前挂起（等待触发）：IR-01..IR-14 全部；本 recheck 不改变首期结论：**Gate-L NOT PASSED / 1.0 NOT COMPLETE / NOT READY TO RELEASE**。

## 8. 提交前复核（17:45–17:55；快照后落盘/在途；不改变 recheck 判定）

| 项 | 状态（17:4x–17:5x） | 对 IR 的影响 |
|---|---|---|
| **B4-R4 代码** | `afd2f32f`（17:45 前）已落盘：`ci.yml` 新 `linux-full` job（ubuntu + Rust 1.100.1 + LLVM 23.1.7 + QEMU/OVMF + preflight fail-fast + `cargo test --workspace --no-fail-fast` + ignored QEMU/H1 + skip 审计 + 日志 artifact；**观察期 `continue-on-error: true`**）+ 测试可移植性 A-02/A-03/A-04/A-06；Windows 测试 1749；定向 cli+checks 449/0/1；全量门 **1749/0/6/146 行/912.6s + evidence OK**（记录值；未重跑/原始日志未归档） | **IR-05 仍 OPEN**：Linux full job 已提交但**未运行/观察期**，不写 Linux full 通过；A-02..A-06 仅部分；GAP-25/条件 6 未关。**IR-10 仍 PARTIAL**：R-06/Linux full CI 实跑待回填。**IR-01/02 不变**（B4-R4 为 GAP-25/CI 增量，非 P0 关闭） |
| **IR-14** | Lead `a98a3839` 去重；17:35 只读复核 52 行/4,352 字符/1 H1/当前状态一致 | **`CLOSED_BY_REVIEW`（P2 文档项）**；如再出现旧副本追加再报 |
| **IR-13** | docs 工作树：桌面 HTML 303,194 B/`fa3dd66f…`@17:26:28（与我独立重建一致）、gl-05 证据 17:26 重生成（26/26、19/19）、记录已写 303,194/`fa3dd66f`；**写本文件时仍未提交** | 保持 **`FIXED_AWAITING_REVIEW`**；docs 提交后复评（hash/记录/commit）；提交+复评前不计关闭 |
| **IR-07 F-01** | Lead 17:48 告知：**修复 AI 正在修 F-01**（SBOM/许可 MIT→MITNC 等）；截至本复核结束，`dist/**` 仍无修复提交（sbom/rpm/stage/夹具仍 MIT） | **保持 `OPEN`**；不替修复 AI 宣称已修；等提交+证据+独立复评（`install-verify-artifacts -Strict` 无 mismatch）后关闭 |
| **IR-08 F-03** | 无重建/无新候选资产；`dist/out`/`SHA256SUMS` 仍旧 | 保持 `OPEN` |
| 锁/门 | 主线 B4-R4 全量门 17:26–~17:45（记录 912.6s）；锁 17:26 起由主线持有至收口；本评审等锁空闲窗口提交 | 未抢门/未抢锁；未跑 cargo/QEMU/VM；只读复核 |
| docs/verify WIP | docs：tutorial/HTML/证据/dogfood/QEMU WIP 未提交；verify：evening snapshots/事实索引/P3 追踪 WIP 未提交 | 未审/不计入；候选 C 复评时以提交为准 |

> 结论仍为：**Gate-L NOT PASSED / 1.0 NOT COMPLETE / NOT READY TO RELEASE**；首期 13 项中仅 IR-13（P2）经复核关闭；IR-14（P2）经二次去重后关闭；P0/P1 均未关闭；P0 不得 waiver。

## 9. 最终提交前复核（17:56–17:59；快照后落盘；最终状态）

| 项 | 最终事实（17:56–17:59；只读） | IR 结论 |
|---|---|---|
| **F-01** | `0ad68c9d`（修复 AI 463）：sbom.ps1/`make-rpm.py`/夹具 → MITNC；stage/LICENSE=仓库 LICENSE（hash 相同）；stage SBOM MITNC；删待修 F-01。独立：`install-verify-artifacts -PackageDir dist/stage -NoWrite` → FINDINGS(3)：**file-hash-mismatch LICENSE/sbom.spdx.json + commit-mismatch（9ccf705）**；**无 license/sbom-license mismatch → MIT findings 清零**（残余=F-03）。verify `3d902d7c` postf01：readiness `EVIDENCE_PRESENT=1`、DEFECT 5→4（REL-01 清除）、license_sbom mismatch=False（参考，非结论）。候选资产/旧 dist/out 未重建 | **IR-07 `FIXED_AWAITING_REVIEW`（未关闭）**；F-03/IR-08 仍 open；是否按“脚本+stage”接受 F-01 关闭由 Lead/用户 |
| **F-07** | `3a46d68e`（修复 AI 464）：`release-notes-1.0.md` 重写为 2026-12-22 草案（MITNC/D48/Gate-L 未过/无发布/1.0 未完成/观察期未绿/ENV_BLOCKED/L2 NOT PASSED/F-03/回滚未演练；不写已发布/可用/真机全验；删待修 F-07） | **IR-12 仍 PARTIAL**（release notes 项已修；gate_l/open_*/22 GAP-07/历史标签仍待） |
| **docs 四期** | `604a927f`：教程/`14`/README、HTML 303,194@17:26:28、`gl-05` 26/26 & 19/19、QEMU 3/3、D0.5 8 模块/42 tests/2,287 行。独立：从 `604a927f` 取 md 重建 → 303,194/`fa3dd66f…` = 桌面 → MATCH | **IR-13 `CLOSED_BY_REVIEW`（P2）**；GL-05/06 未完成（≠关闭） |
| **HANDOFF** | `d78d3c94` 二次复现（5 份/265 行）→ `60742ee8` 去重 + `cd285e26` AGENTS 规则 → 现 57 行/4,795 字符/1 H1（`72b245ad` 后仍单份）；F-01 行是 17:56 前快照（建议刷新） | **IR-14 `CLOSED_BY_REVIEW`（P2）**；再追加旧副本即重开 |
| **Linux full / R-06 CI** | R4 首跑 run `51025163299`（`afd2f32f`）：`linux-full` **失败在 Preflight**（缺 `qemu-system-riscv64/32`；未进测试阶段）；`d78d3c94` 修 apt 追加 `qemu-system-riscv` 并推新 run（待回填）；B4-R5；观察期 `continue-on-error`；主线程记录 Windows/ubuntu/arm matrix 首跑绿（含 R-06 docs step；**无 gh 未独立核验**）；本地门（含 R-06 docs Step）912.6s/1749/0/6/146/EVIDENCE OK（记录值） | **IR-05 OPEN**（preflight 失败/新 run 待回填；不计通过）；**IR-10/11 PARTIAL**（CI 实跑/日志回填待续） |
| **verify 三期恢复** | `3d902d7c`：Linux full 交接包（A-02..A-06 补丁/GHA 草案/preflight+skip audit 脚本）+ postf01 审计 + 首跑/IR-05 追踪 + 事实索引（非结论；未独立全审） | 支持 IR-04/05/10/11 证据索引；不改变结论 |
| **提交时** | HEAD `3a46d68e`（其后 `72b245ad`、`38562e14`；本评审提交 `afbceb14`）；未改被审对象；修复线继续 F-02/F-03/F-05/F-06（未做） | **结论：Gate-L NOT PASSED / 1.0 NOT COMPLETE / NOT READY TO RELEASE；P0 不得 waiver；L2 保持** |

## 10. 提交后只读复核（18:00；`afbceb14` 之后）

- **提交**：`afbceb14`（本评审 4 文件，仅 `docs/l9.5/independent-review-*`；已推送 `38562e14..afbceb14 main -> main`）；`git show --stat` 确认 4 文件 525 行、无他人文件。
- **IR-14 复核**：`HANDOFF.md` 仍 **57 行 / 4,795 字符 / 1 个 H1**；F-01 行已由 `72b245ad` 刷新为“F-01 已提交 `0ad68c9d` … 待 verify/independent 复评”；无旧副本追加 → **IR-14 关闭成立**（再追加即重开）。
- **IR-13 复核**：桌面 HTML 仍 **303,194 B / `fa3dd66fc5689719…` @17:26:28**；`docs/manual/00-零基础教程.md` 最新提交为 `604a927f`（与已重建 md 一致）；docs 记录/证据一致 → **IR-13 关闭成立**（证据 git_head `d965d547` 早于 docs 提交，候选 C 重跑绑定 commit 为佳；GL-05/06 仍未完成）。
- **IR-07 复核**：`dist/sbom.ps1` → `LicenseRef-MITNC-1.0`、`make-rpm.py` → `LicenseRef-MITNC-1.0`、stage/LICENSE = `MITNC-1.0` 正文、stage SBOM MITNC；`docs/l7/release-notes-1.0.md` 已由 `3a46d68e` 重写为 2026-12-22 草案（MITNC/D48/Gate-L 未过/无发布/1.0 未完成；旧资产→F-03；不写已发布/可用/真机全验）；**F-01 元数据修复保持 `FIXED_AWAITING_REVIEW`（未关闭；候选资产/F-03 待；F-02/F-05/F-06 未做）**；`install-verify-artifacts` stage 残余 file-hash LICENSE/sbom + commit-mismatch（F-03）；`verify postf01`（参考）`EVIDENCE_PRESENT=1`、DEFECT 4、license_sbom mismatch=False。
- **在途**：docs 仍在跑 QEMU 示例（`examples/qemu/{interrupt,user_uart}.man`、`examples.json`、`manual-qemu-verify.ps1` WIP，未提交/未审）；主线 B4-R5；修复 F-02/F-03/F-05/F-06 未做；R-06 CI/Linux full 新 run 待回填；无 gh/token → 不写 live CI 通过。
- **结论不变**：**Gate-L NOT PASSED / 1.0 NOT COMPLETE / NOT READY TO RELEASE；首期 13 项仅 IR-13（P2）关闭 + IR-14（P2）关闭；P0/P1 0 项关闭；P0 不得 waiver；L2 保持**。
