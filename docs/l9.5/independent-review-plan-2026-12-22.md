# 独立评审计划（Gate-L / 1.0 就绪度与证据；L2/L3；2026-12-22）

> 角色：独立评审 AI `independent-review`（`task-6`；用户 2026-12-22 批准“再派一只”，L-02）。
> 本文件是**评审计划**；评审结论/发现/证据/签署条件见 `docs/l9.5/independent-review-report-2026-12-22.md`（机读发现见 `docs/l9.5/independent-review-findings-2026-12-22.json`）。
> 口径：**Gate-L 未过；1.0 未完成；无正式发布版本**。本评审不宣称 Gate-L 通过/1.0 完成/可发布，不替代 Lead/用户发布决定，不替代 P0 关闭证据、clean VM/Fedora/真机实跑。

## 0. 目标与边界

- **目标**：对 2026-12-22 当前树的 **Gate-L/1.0 就绪度**做独立、只读、可复核的审计：① 是否具备通过条件；② P0 GAP-03/07/25 的关闭证据是否足够、是否把 PARTIAL/计划写成已解决/完成；③ 抽查 status/HANDOFF/台账/证据/verify-release 首期+二期/docs-delivery（18 章 / GL-05/06/07）关键声明；④ 真机/干净 VM/QEMU/host 与“独立评审”边界是否如实；⑤ 发布/验收风险与阻断/条件/owner。
- **不是**：不是第二次 verify-release 全矩阵；不是编译器语义/代码安全的全量代码审查；不是外部人类/第三方 L3 认证；不是发布签核。
- **只读**：不实现、不改代码/测试/CI/状态/共享文档/被审对象；不改 `dist/**`；不提交他人 WIP；只写 `docs/l9.5/independent-review-*`。
- **窗口**：主线 B4-R2 全量门进行中（lock `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 被占；`cargo`/`lanc`/QEMU 进程在跑）。本评审**不抢门、不跑 `cargo`/`scripts\check.cmd`/QEMU/VM/构建/安装器/破坏性命令**；只读文件/git/现有证据/产物；`contract-all.ps1 -CheckOnly`、`Get-FileHash`、行数/`#[test]` 静态计数等只读检查在门中可执行且不写仓库（脚本仅用 `%TEMP%`）。门后若锁空闲窗口可用现有二进制做少量定向只读复核（不跑全量门）；无窗口则以既有证据 + 静态复核为准并如实标注。
- **提交**：等门结束/锁空闲后抢锁（或由 Lead 统一提交）只 `git add` 本评审文件；不夹带主线/其他 AI WIP；push 只推 `main`。

## 1. 独立性与利益冲突声明

- 本评审员是**独立 AI 上下文**，未参与本项目代码/测试/证据/文档的编写、提交或验收；不是主线 AI、修复 AI、`docs-delivery`、`verify-release`、Lead 或用户。
- 独立性边界：本评审**不与被审工作线协商/共同改写结论**；发现只写入本评审文件并报告 Lead/用户；不修改被审对象。本评审也**不是** `verify-release` 的评审对象作者（该线是证据/验证作者之一，本评审独立于它）。
- 限制：本评审员是 **AI**（不是外部人类/第三方），不能替代 L3 外部评审；本评审只读且未跑 cargo/QEMU/VM/干净环境，不能替代执行级 L2 复现；本评审不能把未验环境“评审成通过”。
- 利益/依赖披露：本评审读取并引用 `verify-release`、`docs-delivery`、主线与 Lead 的文档/证据作为被审对象；对其结论**不预设可信**，逐项核对证据链；能独立复算的（哈希、行数/测试数、契约检查、JSON 计数）独立复算；不能复算的如实标 `not verified`。

## 2. 评审对象与快照

| 项 | 值 |
|---|---|
| 评审基线 | 2026-12-22 13:2x–13:4x（Asia/Shanghai）；快照时 HEAD 与 WIP 状态记录在报告 §0/§8（含 B4-R2 门结果若在评审窗口内落盘） |
| 工作树 | 主线 B4-R2 WIP（`crates/l-hir/src/resolve.rs`、`crates/l-hir/tests/resolve.rs`、`status/manifest.json`、`docs/l9.5/evidence-counts.json`、`docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`、`22`/`17`/`三环`/`HANDOFF` 等）；docs-delivery 三期 WIP（`scripts/contract-bi.ps1`、`contract-ci.ps1`、`gl-07-bi-contract-*`）；verify-release 二期 WIP（`release-*`/`ci-gap-*`/`evidence-regeneration-plan-*`/`parallel-verify-requests-p2-*`/`verify-*` 新文件）；Lead 环境决定（`env-audit-and-ci-decision-2026-12-22.md`，`480a2aec`） |
| 证据/状态 | `status/manifest.json`、`HANDOFF.md`、`规划清单/Man三环Gate清单.md`、`设计文档/17` §3.6.2、`22` GAP-03/07/25/31、`18` 属性/CLI/BI、`docs/l9.5/*`（readiness、fault injection、regen plan、release checklist、gl-07 contract diff、gl-05/06/07 证据、gap-*、台账、R1–R20 评审） |
| 产物 | `dist/out`、`dist/sbom.ps1`、`dist/linux/make-rpm.py`、`dist/stage/LICENSE`、`dist/windows/install-smoke.ps1`、`.github/workflows/ci.yml`、`release.yml`；git tag；`docs/manual/`、`dogfood/editor-core/`、`target/debug/lanc.exe`（只读探测） |
| 主要被审声明 | verify-release 首期/二期发现（17 §3.6.2 第 4 条未满足、29 例故障注入未执行、证据过期、manifest 字段漂移、Linux 全量需主线 spike、独立评审需 L2/L3）；docs-delivery（18 章对齐 fail 9→0、GL-06 D0 1114 行/23 tests、GL-05 示例 26/26/教程 19/19/HTML 重建、Lead `7a4fc56e` 补正）；mainline/Lead 的 B4-R1 收口与 B4-R2 台账/门声明；F-01/F-03 发布元数据/资产；P0 GAP 状态 |

## 3. 审计级判据与本次级别（对照 `release-independent-review-plan-2026-12-22.md` §2）

| 判据（该计划 §2） | 本评审 | 说明 |
|---|---|---|
| 1 独立性 | ✅ | 独立上下文/非作者；只读；未被评线指挥结论 |
| 2 范围明确 | ✅ | 本文件 §2/报告 §1；记录 commit/WIP/时间窗 |
| 3 可复核（亲自运行关键命令/独立环境复现） | 🟡 **部分** | 独立复跑只读静态检查（`contract-all -CheckOnly`、哈希、行数/测试计数、JSON 计数、工作流/源码只读核对）；**未跑** cargo/QEMU/VM/构建/全量门/干净 clone；非完整 L2，更非 L3 |
| 4 claim→evidence 映射 | ✅ | 报告 §4 矩阵；supported/partly/unsupported/not verified |
| 5 发现分级与闭环 | 🟡 | 已分级 + 复现 + owner + 建议；**尚无被评方响应/复评**（报告 §10 模板） |
| 6 独立性声明与限制 | ✅ | 本文件 §1；报告 §8 |
| 7 可归档 | ✅ | 计划 + 报告 + findings JSON + 只读命令输出；原始大日志不入库（本次未产生） |
| 8 不可替代性 | ✅ | 不替代 P0 关闭、环境实跑、外部 L3；不把未验环境评审成通过 |

**结论性级别**：本次为 **独立只读审计（L2 受限 / L2-read-only）**——满足独立性/范围/claim→evidence/发现分级/限制声明；**不满足**“亲自运行构建/测试/QEMU/独立环境复现”与“外部/第三方 L3”，也尚无被评方响应闭环。按该计划 §2，**不能单独作为“审计级/独立验证完成”关闭 GAP-31/GL-09/GL-11d**；是否接受本次为 L2 的一部分、是否补执行级 L2/L3 由 Lead/用户决定（报告 §9）。R1–R20 的 2026-12-20 单评审员只读审查自述“partly trustworthy/非审计级”，不能替代对当前候选树的评审。

## 4. 方法与抽样

1. **读规则/门/状态**：`AGENTS.md`、`HANDOFF.md`、`Man并行AI分工与协作.md`、`三环`、`17`（§3.6.2 九条/§3.7.5）、`22` GAP 表/§4.0、`18`、`19` D92/D103（按需）、requests/台账/证据。
2. **声明→证据逐项核对**（报告 §4）：按 8–10 项抽样，覆盖「状态/门」「P0 GAP」「verify-release 首期+二期」「docs-delivery 18/GL-05/06/07」「Lead 7a4fc56e」「发布元数据/资产」「环境/真机边界」「历史评审与当前树」。
3. **独立复算**（只读；本次实际执行）：
   - `powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-all.ps1 -CheckOnly`（只读；不写仓库；约 9s；用现有 `target/debug/lanc.exe --help`）→ 核对 18 对齐 fail=0；另核对 `gl-07-bi-contract` 的 18 §1 BI 计数不一致。
   - `Get-FileHash` 对 `dist/out` 三个资产复算并逐行对照 `dist/out/SHA256SUMS`；核对 `dist/sbom.ps1`/`make-rpm.py`/`stage/LICENSE`/仓库 `LICENSE` 许可口径。
   - 行数/`#[test]`/`print "`/`print(` 静态计数（`dogfood/editor-core/src/*.man`、`docs/manual/00-零基础教程.md`）；`gl-05`/`gl-06` 证据 JSON 字段与生成时间/HEAD/lanc mtime 对照；HTML 文件大小/mtime；**用 `docs/manual/build_html.py` 对当前教程 md 临时重建 HTML（输出到 `%TEMP%`，不改桌面/仓库）并与桌面 HTML 比对 hash/diff**（验证“HTML 已重建”是否覆盖提交后的教程；本次发现见报告 IR-13）。
   - 证据报告 commit/时间/字段 vs `status/manifest.json`/当前 HEAD；`verify-fault-injection-cases` / `verify-evidence-regen-plan` / `verify-release-readiness` JSON 计数独立解析。
   - `ci.yml` 的 `cargo test --workspace` Windows-only 门控；`release.yml`/`check.ps1` 是否接入 contract/manual 与 upgrade/rollback/offline；Linux 可移植性粗计复核（`crates/lanc/tests` 76 文件、`CARGO_BIN_EXE_lanc` 184、`qemu-system-x86_64` 61/12 文件、`.exe`/`clang` 量级）。
   - R21 评审修复抽查（`init_flow.rs` 循环覆盖 drop 断言、`emit.rs` `ENTRY_ALLOCA_MAX`、`real_bench.rs` 真中位断言）。
4. **负例/反例意识**：不因“已有 verify-release/docs-delivery/Lead 审过”放过；重点找 (a) 把 PARTIAL/计划写成完成；(b) 把旧 commit/旧资产/旧报告当候选证据；(c) 把 QEMU/host/静态检查写成真机/干净环境；(d) 数字/commit/日期/路径对不上；(e) 文档声称完成但范围/口径缩水；(f) 环境阻塞被默认为通过。
5. **不执行**：不跑 cargo/check.cmd/QEMU/VM/构建/安装器/破坏性注入；不抢锁；不杀进程；不启 worktree；不提交/修改被审文件。
6. **门后窗口（若可用）**：锁空闲时仅用现有 `target/debug/lanc.exe` 做少量只读定向复核（如 `lanc test dogfood\editor-core\src`、`manual-verify`/`manual-tutorial-check` 只读运行；先确认无 `check.cmd`/无锁），不跑全量门、不写证据文件；结果记入报告 §4/§8；无窗口则如实标“未复跑，仅证据/静态复核”。

## 5. 复现（只读；评审员可独立重做）

```powershell
# 0) 快照（只读）
git rev-parse HEAD; git status --short; Get-Date -Format o
# 1) 18 章契约对齐（只读；不写仓库；用现有 lanc）
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-all.ps1 -CheckOnly
# 2) F-03 资产哈希（只读）
Get-Content dist/out/SHA256SUMS
foreach($f in 'dist/out/man-lang_0.1.0_amd64.deb','dist/out/man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip','dist/out/man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip'){ Get-FileHash $f -Algorithm SHA256 }
# 3) F-01 许可元数据（只读）
Select-String -Path dist/sbom.ps1,dist/linux/make-rpm.py,dist/windows/install-smoke.ps1 -Pattern 'MIT|LICENSE|License'; Get-Content dist/stage/LICENSE -TotalCount 2; Get-Content LICENSE -TotalCount 2
# 4) GL-06 D0 行数/测试（只读；注意 ReadAllLines 计空行，Measure-Object -Line 不计空行）
Get-ChildItem dogfood/editor-core/src -Filter *.man | ForEach-Object { $l=[IO.File]::ReadAllLines($_.FullName); "{0}: lines={1} tests={2}" -f $_.Name,$l.Count,($l | Where-Object { $_ -match '^\s*#\[test\]' }).Count }
# 5) 证据 JSON 计数（只读；UTF-8 读取）
[IO.File]::ReadAllText('docs/l9.5/verify-fault-injection-cases-2026-12-22.json',[Text.Encoding]::UTF8) | ConvertFrom-Json | Select-Object -Expand summary
[IO.File]::ReadAllText('docs/l9.5/verify-evidence-regen-plan-2026-12-22.json',[Text.Encoding]::UTF8) | ConvertFrom-Json | Select-Object -Expand freshness
[IO.File]::ReadAllText('docs/l9.5/verify-release-readiness-2026-12-22.json',[Text.Encoding]::UTF8) | ConvertFrom-Json | Select-Object -Expand gate
# 6) 门后窗口（仅锁空闲/无 check.cmd 时；不跑全量门；不写仓库）
#    target\debug\lanc.exe test dogfood\editor-core\src
#    powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-verify.ps1 -CheckOnly
#    powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-tutorial-check.ps1
```

> 本次实际执行了 1–5 与若干静态探测；6 视门后窗口与本评审时间线决定（结果如实记录；未执行则标未复跑）。`contract-all -CheckOnly` 只读、不写 18；脚本用 `%TEMP%` 存子结果。

## 6. 抽样清单（≥8 项；报告 §4 给结论）

| # | 声明/对象 | 来源 |
|---:|---|---|
| S1 | Gate-L/1.0 就绪与 17 §3.6.2 第 4 条未满足 | `HANDOFF`、`manifest.gates`、`三环`、`readiness.gate`、`17` §3.6.2 |
| S2 | P0 GAP-03/07/25 仍 PARTIAL；未写成已关闭；关闭证据是否够 | `22`、`三环`、`readiness.gap_summary`、`gap-*`、`台账` |
| S3 | 29 例故障注入未执行 / P0 损失无安装级证据 | `verify-fault-injection-cases` JSON、`release-fault-injection`、`release-checklist` |
| S4 | 证据过期/字段漂移（manifest/grammar/groups/report commit） | 证据 JSON、`manifest`、`conformance-report`、`regen plan` |
| S5 | 18 章对齐 fail 9→0 + Lead `7a4fc56e` 补正 | `contract-all -CheckOnly` 独立复跑、18 章 diff/§1/§5/§7/§8、`gl-07-*` |
| S6 | GL-06 D0 1114 行/23 tests；GL-05 26/26、19/19、HTML、旧 print 27→0 | `dogfood/editor-core`、`gl-05/06` JSON、`docs/manual`、HTML |
| S7 | SBOM/许可 MIT→MITNC（F-01）与发布资产不一致（F-03） | `dist/**`、`LICENSE`、`SHA256SUMS`、`readiness`、`acceptance-18.8` |
| S8 | Linux 全量需主线 spike；CI Windows-only；QEMU ≠ Linux 全量/真机 | `ci.yml`、`linux-host-audit`、`ci-gap`、`env-audit`、`readiness` |
| S9 | 独立评审现状与 L2/L3 差距（R1–R20 非审计级；当前树无评审） | `independent-review-2026-12-20`、`release-independent-review-plan`、本评审 |
| S10 | B4-R1 收口/B4-R2 台账与门；R21 修复抽查；CI/发布现状 | 台账、`HANDOFF`、`R21` nightly、`init_flow`/`emit`/`real_bench`、`ci-runs` |

## 7. 严重度与结论词

- **P0 / 阻断**：Gate-L 不可通过或发布不可进行；不得 waiver（P0 GAP、P0 损失、把未验写成通过等）。
- **P1 / 高**：阻断 P0 关闭/发布签核的关键证据缺口或真实缺陷（候选未绑定、资产/许可不一致、Linux 全量、独立评审不闭环等）。
- **P2 / 中**：不单独阻断但会影响状态/证据可信度或收口（文档计数漂移、状态行滞后、CI 运行未核验等）。
- **P3 / 低**：记录/澄清项。
- **结论词**：`supported`（证据支持声明，含范围限定）/`partly`/`unsupported`/`not verified`；**未验证不写通过**。
- **最终结论**：报告 §1 给 `Gate-L NOT PASSED / 1.0 NOT COMPLETE / NOT READY TO RELEASE` 及逐项依据；本评审不改变它。

## 8. 交付物与时间线

1. 本计划（`docs/l9.5/independent-review-plan-2026-12-22.md`）。
2. 报告（`docs/l9.5/independent-review-report-2026-12-22.md`）：结论、发现（证据/严重度/复现/owner）、claim 矩阵、P0 评估、发布风险、签署条件、未覆盖、Lead/用户决策项、响应矩阵模板。
3. 机读发现（`docs/l9.5/independent-review-findings-2026-12-22.json`）。
4. 提交：门后/锁空窗口只 add 上述文件并 commit/push；若窗口不可得，先报告 Lead 由 Lead 统一提交。
5. 后续：被评方响应 → 复评（候选 commit C + 证据重生成后）；本评审不自动视为“审计级关闭”。

## 9. 未覆盖（预先声明；报告 §8 细化）

- 编译器语义/代码安全全量代码审计；R21→B4 全 diff 逐行；P0 关闭所需新证据（本次不产生）。
- cargo/测试/全量门/conformance/bench/soak 重跑；QEMU/VM/安装器/干净环境/真机/离线/升级回滚/故障注入；GitHub live CI/release/资产查询（无 gh/token）。
- 产品线（编辑器/Pure/嵌入式/UI/驱动/服务器/兼容/包验证等，D72 后置）的实现质量；GAP-26 认证；外部 L3 人类评审。
- 历史 R1–R20 逐项重审（只抽查 R21 响应 + 当前状态）；被审线的内部动机/非公开材料。
