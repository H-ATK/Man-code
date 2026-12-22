# R-06 最小 CI 接入（GL-05/GL-07 只读契约 + 手册示例/教程完整块进 `check.ps1`/`ci.yml`）+ M-02 `status/manifest.json` 计数/D103 刷新（B4-R3，2026-12-22）

> 性质：**非 P0 验证/状态/元数据轮**（用户 2026-12-22 已批准 CI 增项；Lead 路线 `docs/l9.5/env-audit-and-ci-decision-2026-12-22.md`；并行 AI-1 `docs-delivery` `ci-integration-proposal-2026-12-22.md` 方案；verify-release M-02）。**不改核心代码/不改测试数（1749）/不改库行为**；只改 `scripts/check.ps1`、`.github/workflows/ci.yml`、`status/manifest.json` + 证据/台账/说明。
> 台账：**B4** `docs/l9.5/mainline-40-rounds-2026-12-22-b4.md` R3；起点 HEAD `008a7da8`（B4-R2 收口）；按 D91：非 P0 轮 → precheck + 定向；**因修改 `check.ps1`/`ci.yml`，本轮直接跑全量 `scripts\check.cmd` 验证新步骤**（门内含 fmt/clippy/musl/evidence/全部测试 + 新 docs Step）。

## 1. R-06：最小 CI 接入（三个已入库只读脚本，blocking）

**范围（第一批最小接入；不含 Linux full job/arm64/安装/回滚/nightly/`contract-bi`/`contract-ci` 聚合包装）**：
- `scripts/contract-all.ps1 -CheckOnly`（GL-07：诊断码/属性/关键字/CLI 只读契约；当前 **fail=0 warn=1（termcheck）info=5 → PASS**；warn/info 不失败）；
- `scripts/manual-verify.ps1`（GL-05：`docs/manual/examples/` 26 项：run/test/check/audit；当前 **26/26**）；
- `scripts/manual-tutorial-check.ps1`（GL-05：教程完整代码块 `--check`；当前 **PASS**）。
- 三者均为已入库（tracked）脚本；本轮**不依赖**未入库的 `contract-ci.ps1`/`contract-bi.ps1`（docs-delivery WIP；待其入库后可再收敛为单入口/按 `-StrictBi` 转 blocking，见 §4）。

**改动**：
1. `scripts/check.ps1`：在 `Step 'cargo test'` 之后新增 **1 个 blocking Step**：
   `Step 'docs contracts + manual examples (GL-05/07)' { $code=0; powershell … contract-all.ps1 -CheckOnly; … manual-verify.ps1; … manual-tutorial-check.ps1; $global:LASTEXITCODE = $code }`
   - 三个子脚本各自执行、任一失败记住首个非零退出码并传给 `Step`（`FAILED: …` → `QUALITY GATE FAILED`），不静默；不跑 cargo/QEMU/网络；依赖上方 `cargo test` 构建的 `target\debug\lanc.exe` 与 PATH 上 `clang`（与既有 gate 前置一致）；`check.ps1` 仍 UTF-8 BOM（沿用既有中文注释；新增行全 ASCII；BOM 保留）。
   - 位置理由：`cargo test` 后 lanc 已构建、clang 已可用；在 QEMU/H1 前，失败时省时；`-SkipRun` 概念未引入（保持简单；无 clang 环境仍由既有 "tools WARNING" 提示，manual 脚本在缺 clang 时按其退出码失败——CI Windows 已装 LLVM 23.1.7，本机有 clang）。
2. `.github/workflows/ci.yml`：Windows `test` job 在 "Upload conformance report artifact" 之后、"Build lanc" 之前新增 **`Docs contracts + manual examples (GL-05/07)`**（`if: runner.os == 'Windows'`；`shell: pwsh`；同三步、任一失败 `exit $code`；blocking）。Linux/arm64 job 不变（OQ-U-01：oracle 仍 Windows；Linux 全量属 M-03/后续 CI 阶段）。
3. 不改 `ci.yml` 既有步骤/矩阵/缓存/权限；不改 `release.yml`；不新增 secrets/网络依赖。

**实测（本机 2026-12-22；Windows；gate 前单独跑）**：`contract-all -CheckOnly` **7.2s**（attrs/keywords/cli PASS；TOTAL fail=0 warn=1 info=5 → PASS）；`manual-verify` **10.1s**（26 passed/0 failed → PASS）；`manual-tutorial-check` **4.3s**（RESULT: PASS）→ 合计 **≈22s**（门时约 +22–25s；对 15min 门可忽略）。

**诚实边界**：
- 只证明“本机 + Windows CI 上这三步可重复通过”；**不替代**干净 Windows VM/Linux 实跑/QEMU 验证（GL-05/GL-07 的干净环境与真机证据仍待，F-04/ENV_BLOCKED）；CI 实跑需推送后由 GitHub Actions 复核（本轮 push 后回填 run 状态）。
- `contract-all` 的 `warn=1`（termcheck）仍非阻塞；`contract-bi` 当前 1 fail（18 §1 内建名索引 25→32；Lead 已修 18 头部/属性/CLI 计数，BI 项待其 WIP 入库后评估）→ 未纳入，避免 gate 人为红。
- `manual-verify` 依赖 `clang` 构建/运行示例；CI Windows 已在 Tests 前安装 LLVM 23.1.7；若未来 runner 变更需保持该前置。
- 不改 GL-05/GL-06/GL-07 的“通过”状态（文档/干净环境/QEMU/生成式对照仍缺）；R-06 只是 CI 回归一环。

## 2. M-02：`status/manifest.json` 计数/D103 刷新

**问题（verify-release `parallel-verify-requests-2026-12-22.md` M-02）**：`grammar_contract`（旧 64/12/11/4/26/23/3）、`conformance_groups`（旧 total 211/38/19/36…）、报告 commit（conformance-report `4dd21e9`、linux-elf-repro `cde047e`）与当前不一致；`scope_policy`/`not_gate_l`/`delivery_order`/`stage`/`mainline_40_rounds` 仍 D82/D88/1.x 旧口径。

**按当前事实刷新（2026-12-22 实测/文档）**：
- `grammar_contract`：`rules 69`（`docs/spec/man-grammar.ebnf` LHS 69）、`decision_count 17`（`grammar-decisions.json` decisions=17）、`precedence_levels 11`、`tests 5`（`crates/l-frontend/tests/grammar_contract.rs` 5 个 `#[test]`）、`samples_count 95`（85 accept + 10 reject；`grammar-samples.json`）。旧 64/12/4/26/23/3 过期。
- `conformance_groups`：`total 226`（`conformance-groups.json` 9 类合计 226）；categories：capability 10、concurrency 39、borrow 20、abi 4、pattern 6、control 23、aggregate 49、tooling 19、type 56；`report_commit 4dd21e9`。
- 新增 `conformance` 块（来自 `conformance-report.json`）：tests 15、positive 108 / negative 118 / total 226、`:200` met、target_machine_runs 15、h2 opt levels 5、report commit/generated_at；标注 `M-01 候选 commit 重生成待做`。
- 新增 `evidence_reports`：conformance-report（4dd21e9，2026-12-20）、linux-elf-repro（cde047e，2026-12-15）、evidence-counts（随轮 `-Update`）→ **明确标 stale_commit / M-01 待重生成；不伪称已重生成**。
- D103 口径：`scope_policy`、`not_gate_l`（非 Gate-L 但属 1.0 的项 + 硬边界 + Android 已删）、`delivery_order`（Gate-L 1.0 = Gate-L + 全部设计清单项；Gate-E/Gate-S/BOMB 不变）、`stage`（B4-R3；Gate-L NOT_PASSED；无发布）、`mainline_40_rounds`（B4 R1–R40；B3 终止 R21；B2 历史）。
- 未改：`tests 1749`、`diag_codes 102`、`open_p0/open_p1/open_gl/known_impl_gaps`（仍为待办清单；含旧措辞，后续按 D103 再扫或随 M-02 二期）；`checklist_audit`/`spec_audit`（历史）；`worktree_notes`/`b4_batch`/`auto_round_status` 在本轮收口更新。
- **M-01（证据重生成）**：`conformance-report.json`/`linux-elf-repro.json` 仍是旧 commit 生成；本机可跑 `scripts/conformance-report.ps1`（~5–6min，含 conformance 274s+miscompile）与 linux-elf-repro/real-bench/H3/H2；计划在候选 commit/收口窗口统一重生成并回填 `evidence_reports`（不伪填）。

## 3. 验证 / 门 / 测试

- **核心代码/测试零改动**：`crates/**` 未动；测试数仍 **1749**（快照 1753/ignored 6/cargo-passed 1747/门预期 1749）；诊断码 102；bins 129；evidence-counts 快照不变（gate `-CheckOnly` 复核 OK）。
- **定向（gate 前单独实跑）**：`contract-all -CheckOnly` PASS（fail=0/warn=1/info=5）；`manual-verify` 26/26 PASS；`manual-tutorial-check` PASS；检查 `check.ps1` BOM/非 ASCII 计数与 HEAD 相同（BOM 保留；仅新增 ASCII 行）。
- **全量门（含新步骤；R3 非 P0，但改 `check.ps1`/`ci.yml` → 直接全量验证）**：**2026-12-22 13:49:04–14:05:41（≈996.5s；exit 0 / 1749 passed / 0 failed / 6 ignored / 146 行 / `QUALITY GATE PASSED` / `EVIDENCE COUNTS OK` / 门后孤儿 0）**；fmt/clippy 0、musl 过；cargo test 全过；QEMU boot smoke + H1 fuzz；**新步骤 `docs contracts + manual examples (GL-05/07)` PASS**（contract-all：attrs/keywords/cli PASS，TOTAL fail=0 warn=1 info=5；manual-verify 26/26；manual-tutorial-check PASS）；evidence-counts 门内 `EVIDENCE COUNTS OK`（manifest tests=1749 与快照一致）。**门期间 Lead 文档提交（诚实说明）**：开跑 HEAD `e83d78a`；门中（13:49–14:05）Lead 提交 `fd97a71b`（验收 verify/docs 二/三期、18 BI 25→32、F-05..F-07、NPU/GPU/L10 旧口径清理）、`431fcf93`（待修补 F-05..F-07）、`e45db80a`（**用户暂停指令 14:00 起生效**：主线 B4-R3 后停、不自动重启）、`06970eb3`（D104 NPU 最小设计 25 章 + GAP-32）——**仅 docs/规划/规则/待修**；`git diff e83d78a..HEAD -- crates scripts Cargo.toml Cargo.lock` **为空**（代码/测试/脚本/构建输入零改动；本轮 `check.ps1`/`ci.yml` WIP 在门中未变）→ 门所测代码/测试/脚本树 = 当前树；最终 HEAD `06970eb3`（门后主线 R3 提交紧随）。**P-51**：门前后代码/测试/脚本无变化 → 无需 P-51 重跑；**最终 1749 = 门 1749 + 0**（R2 1749 + 0 测试）。
- **CI**：R3 提交推送后 GitHub Actions `ci.yml` 实跑待回填（新增 `Docs contracts + manual examples (GL-05/07)` Windows step 需 CI 实跑验证；本地等价三步已 PASS）；上一轮 `008a7da8`/`a76930d7` 等 CI 待回填；`27afe491` ci+release success。**CI 实跑未回填前不宣称 CI 已绿**。

- **提交/推送**：**`66f84b78`**（check.ps1、ci.yml、manifest M-02/D103、证据、P-133、21 §366、17、三环、B4 台账）+ **`e7249d7e`**（HANDOFF/待修/manifest pause+commit+`<H>` 回填）→ push main；HEAD `e7249d7e`；**门后孤儿 0**；锁已释放；CI：R3 推送后 GitHub Actions 待回填（**新 `ci.yml` step 需 CI 实跑验证**）；**`27afe491` ci+release success**。**用户 2026-12-22 “本轮结束后先暂停” + 14:00 暂停指令：R3 收口/推送后主线停止、不自动开 B4-R4；晚上等用户恢复**。

## 4. 边界与后续

- **未做**：Linux full job（M-03/L-01；用户已定 GH Actions Linux full + 主线可移植性 spike，后续单独轮）；arm64 产物构建（§18.4b）；nightly/clean Windows/回滚/arm64 CI（后续批次）；`contract-ci.ps1` 聚合（docs-delivery WIP，入库后可把 check.ps1 收敛成 1 步并评估 `-StrictBi`）；`contract-bi` 纳入（需 18 §1 BI 计数对齐后）；M-01 证据重生成；R-05 环境；GL-05/06/07 的干净环境/QEMU/生成式对照证据。
- **R-06 后并行 AI 可引用**：`scripts/check.ps1` Step `docs contracts + manual examples (GL-05/07)`；`ci.yml` Windows step `Docs contracts + manual examples (GL-05/07)`；本轮 CI 实跑回填后（run 状态）可更新请求 R-06 状态；请求文档属并行 AI/Lead，主线未改。
- **D93–D103 核对遗留**：仍仅 `14` L1057 `android/` 1 行（Lead 文档，待 Lead/用户处置；主线未改）；`open_*` 旧 1.x 措辞在 manifest 待后续扫（本文件已注明）。
- **未改**：修复 AI（F-01..F-04）WIP、并行 AI（docs-delivery/verify-release/independent-review）WIP、Lead 文档/Android 清理、`crates/**`、`scripts/contract-*.ps1`/`manual-*.ps1`（仅调用，不改）。
- **风险**：CI Windows runner 若无 clang/LLVM 或 scripts 依赖变化 → 新 step 失败会阻断；以既有 LLVM 23.1.7 安装步骤为前置并已在本机实测；若后续发现 CI 时长压力可按 proposal 拆分/加 `-SkipRun`（本轮未加开关，保持 blocking 简单）。

## 5. 落点/经验
- `check.ps1` 的 `Step` 失败判定看脚本块结束后的 `$LASTEXITCODE`：多个外部脚本需汇总首个非零码并 `$global:LASTEXITCODE = $code`（参照既有 H1 Step 写法）；不要依赖最后一个命令的退出码（前一个失败会被覆盖）。
- 复用 `PSScriptRoot` 定位同目录脚本；不在 check.ps1 硬编码绝对路径；保持文件 BOM（既有中文注释）不破坏。
- 新 CI 步骤应先本机实测三脚本耗时/退出码/依赖（lanc 已构建 + clang），再放进 gate/CI；`contract-all` 的 warn/info 不应被当失败（fail-only）。
- manifest 计数必须从源文件/报告实测：grammar（69/17/11/95=85+10/tests 5）、groups（226 分类合计）、conformance（108+118=226）；报告 commit 字段要如实标 stale，不伪称已重生成。
