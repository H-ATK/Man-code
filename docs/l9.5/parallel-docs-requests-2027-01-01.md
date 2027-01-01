# 并行文档请求/余项（manual-writer；2027-01-01；GL-05；不关 GL/Gate/IR）

> 车道：D515 manual-writer（GL-05 文档；只写 `docs/manual/**`、`docs/l9.5/gl-05*`、`docs/l9.5/parallel-docs-*`、`open-issues-2027-01-01.md` 追加、`scripts/manual-*`）。本文件记录已交付、待 Lead 决策/其他线配合项、未做/阻塞；**不代签、不勾 Gate、不关 GL-05/Gate/IR、不称 clean/1.0/已发布**；无付费；不删证据；只推 main。

## 1. 已交付（commit；逐块小增量）

| 块 | commit | 内容 |
|---|---|---|
| B0 | `98c59e792` | 盘点与计划 `docs/l9.5/gl-05-manual-inventory-2027-01-01.md`（GL-05 逐项/缺口/基线/请求） |
| B1 | `776b242ba` | 完整清单生成页 `docs/manual/19-complete-list.md` + 模板 + `scripts/manual-index.ps1` + 证据（首版 103 码）；B1b 随 S5 重生成 **104 码**（`E-TRAIT-BOUND`） |
| B2 | `a71746f3e` | 教程 v0.3.4（§2.8 布局、§8.4/§12 用户泛型、附录 B/C/D 修正）+ HTML 重建 + 4 份 `-v034` 证据 |
| B1b/B2b | `76ecb13c2` | GL-04b 状态同步（S1–S5 已落 + S6 规范回填；不写收口）+ 教程/HTML 最终版（123,826 B / 284,494 B / `053880d1…`@14:08:15）+ 19 重生成 104 码 + 证据刷新 |
| B3 | `aecc0794e` | 参考手册 01–13 草稿（13 文件）+ `scripts/manual-reference-check.ps1`（16/16 PASS；证据 `gl-05-reference-check-2027-01-01.json`）+ README §2/§46 + 15 §15.7 + examples/09 注释修正 + 本文件；**open-issues ISS-20270101-04 已追加但未随此提交（共享文件有其他线未提交编辑，见 §3 事件）** |
| B5-1 | `f2c86000f` | 教程 v0.3.5（§8.4.1 const 泛型 v1、§2.8/§6.1 位域 S1、§12B B10–B13 逐轮、GL-04b S6）+ 参考手册 03/09/12/13 + 15 §15.8 + `-v035` 证据 + 参考证据；`show --stat` 仅 11 个本线文件 |
| B5-2 | 本次提交（`git log -- docs/manual/README.md`） | 19 重生成 104 码 + §7 特性快照；README §2/§47；盘点/请求更新；`git commit --only --` 仅本线文件 |
| B6 | 本次提交（`git log --oneline -- docs/l9.5/common-01-evidence-2027-01-01.md`） | COMMON-01 证据刷新/盘点（docs-only 只读）：`docs/l9.5/common-01-evidence-2027-01-01.md`；旧 2026-12-22 证据加指针；10 仓 LICENSE/README；源码/脚本/依赖扫描；`dist/out` SHA256 3/3；SBOM/离线/clean VM 既有证据；COMMON-01-4 ⬜；5 项未签核；**不关 COMMON-01** |
| B7 | 本次提交（`git log --oneline -- docs/l9.5/common-01-external-trial-kit-2027-01-01.md .github/ISSUE_TEMPLATE/trial-feedback.yml`） | 外部试用准备（docs/.github）：`common-01-external-trial-kit-2027-01-01.md`（现状/边界、步骤、限制、反馈清单、隐私/无遥测、D398 口径）；`.github/ISSUE_TEMPLATE/trial-feedback.yml`（issue form）；**未外发/未邀请/未发布；COMMON-01-4 仍 ⬜；不关 COMMON-01**（D519：仅按草稿保留、不激活/不公开） |
| B8 | 本次提交（`git log --oneline -- docs/manual/README.md`） | GL-05 文档同步 OQ-U-05 位域 **S1–S6 已落、未收口**（S5 `b06e31aaa`、S6 `2725a829d`；const 泛型位宽；GAP-28/GL-11a 仍开、GL-05 未关）：教程 **v0.3.6**（§2.8/§6.1 S1–S6 + 完整示例；§12/§13.10/附录 D；md 148,034 B/`7606bea7…`）；参考 03/12/13（reference 18/18）；15 §15.9；19 重生成 22,159 chars/`699a89dd…`（104 码）+ §7 快照；README §2/§48；证据 `-v036`（tutorial 15/15、fragments 0 failed、28/28、manual-verify 34/34、reference 18/18、index PASS）；HTML 328,928/`b86f93cc…`@14:38:17；**不关 GL-05/COMMON-01/Gate** |

**核心证据（B8）**：`gl-05-manual-inventory-2027-01-01.md`；`gl-05-manual-index-2027-01-01.json`（19：**22,159 chars，`md_sha256=699a89dd…`，104 码，23 概念，`source_commit=2725a829d`**；`-CheckOnly` PASS）；`gl-05-*-2027-01-01-v036.json`（manual-verify 34/34、tutorial-check **15/15**、fragments-check 0 failed [fences 132；complete-main 15；blocks 66；fragments 39]、fragments-verify 28/28）；`gl-05-reference-check-2027-01-01.json`（13 章/**18 `man` 块/18 passed**）；旧 `-v034`/`-v035` 证据保留。

## 2. 请求 Lead / 其他线（不阻塞本线后续 docs）

1. **GL-05 验收/勾选**：本线不勾 Gate 清单；请 Lead 按 `规划清单/Man三环Gate清单.md` L133–L142 评审本批（参考手册草稿/完整清单/教程 v0.3.4/证据）；**GL-05 仍未关闭（GL-05/06/07=1/3，仅 GL-07 CLOSED F1）**；P0 GAP-03/07/25、GL-04/08/11 依赖未清。
2. **教程 v0.3.6 归档/独立复核**：桌面 HTML 已重建 **328,928 B / SHA256 `b86f93cc2892dea20dcf5c3fd3df179a0a0c13835dd81a1a17f79aeb9c200b82` @2027-01-01 14:38:17**（md 148,034 B / `7606bea7…`）；v0.3.5 315,055/`8514dc62…`、v0.3.4 284,494/`053880d1…`、v0.3.3 263,565/`ae773781…` 与历史 28 份归档保留（不删）；**v0.3.6 尚未归档/未独立复评**（归档/独立验证后置）。
3. **GL-04b 收口 / OQ-U-06**：S1–S5 已落地（`af11c4165`→`6bc60d69d`）、S6 规范回填 `1042ce592` 已提交；**是否收口由 Lead/验收**（本线不写关闭）；**OQ-U-06 const 泛型 v1 `aaae9bd36` 已落地**（仅 usize/显式实参/`+ - * / %`；限制见教程 §8.4.1/09 §9.5.1）；GAP-05 仍 OPEN。
4. **B10–B13 已进教程/15（B5；未重跑）**：教程 **§12B** + **15 §15.8** 按台账逐轮摘要（B10 28/40 停、B11 6/40 停、B12 1/40 停、B13 40/40 收口 clean 0/40；非 B9；不称 clean；IR-83 OPEN）；**未重跑/verify/独立复核**；是否补验证/进 B14+ 待 Lead 后置窗口。B10-R1/R2 修 A40/A47 不追溯改 B9。
5. **OQ-U-05 位域 B8 已同步至 S1–S6 已落、未收口**：S1 `516ed13f8`、S2 `d26385267`、S3/S4 `7919f8d69`、S5 `b06e31aaa`（泛型/packed/align/边界；ISS-20270101-07 修复）、S6 `2725a829d`（规范回填 05/06/22/19 + const 泛型参数作位宽 `N`/`8 - N`/`N + 5`；`bitfields` 14 tests + `volatile_field` 2 tests）；教程 §2.8/§6.1、参考 03/12/13、19 §7 快照、15 §15.9 已同步；**GAP-28/GL-11a 仍 OPEN、GL-05 未关、位域未收口**；剩余：C 位域布局交叉验证、真实 MMIO 驱动回归、`const fn` 中位域读写、`const`/`static` 位域初始化（v1 显式拒绝）、最终验证/独立复核。
6. **`Once`/`SpinLock` source-only types（contract-bi WARN）**：见 `open-issues-2027-01-01.md` **ISS-20270101-04**（P2/OPEN）；请 Lead/GL-07 决定归类/是否补 BI；本线未改 03/18；`19` §3 只注明 WARN、不写成用户可用。
7. **clean VM/真机/arm64 教程实跑、“只读文档能写代码”独立验证**：非文档可解；本线不宣称；请环境/用户/独立窗口；QEMU 证据保留 `gl-05-qemu-verify-2026-12-22.json`（8/8；x86_64 TCG）。
8. **教程后续版本/HTML 范围**：本批在 00 教程增量维护 §2.8/§6.1/§8.4.1/§8.4/§12/§12B/附录 D 并重建桌面 HTML；**参考手册 01–13 不在桌面 HTML 内**（HTML 生成器只读 00）。若 Lead 要求把参考手册并入 HTML/新增章节，请指示（本线不自行扩大 HTML 范围/不重写全文）。
9. **完整清单覆盖口径**：`19` 由 18/03/源码/教程附录提取（BI 32 概念索引；源码 131 函数/33 类型；`Once`/`SpinLock` WARN；83 source-only 函数名不逐条列）+ **§7 特性快照（手工摘要、非源码枚举）**；若 Lead 需要“全量内建函数清单”，需另定单一源。
10. **COMMON-01 证据刷新（B6）**：`common-01-evidence-2027-01-01.md`（只读盘点；5 项：1🟡/2🟡/3🟡/4⬜/5🟡；均未签核；COMMON-01 未关）。请求 Lead：①更新 Gate COMMON-01-1 措辞纳入 D505 Pure 例外（当前 10 仓 MITNC；Pure 恢复时计划 PolyForm NC；当前 LICENSE 不改；本线不改 Gate）；②发布前最终确认 LICENSE/SBOM/依赖；③最终验证阶段复跑复现/SBOM/SHA/安装/卸载/回滚/离线（Ubuntu strict air-gap、Debian 12、Windows 当前 bundle、arm64、D398）；④外部用户/市场证据与外部审计需用户安排（COMMON-01-4 不可当前完成）；⑤社区文件（CONTRIBUTING/SECURITY/模板）当前缺，是否/何时准备需 Lead 定范围。
11. **外部试用准备（B7；D518；D519 后置）**：kit `common-01-external-trial-kit-2027-01-01.md` + issue form `.github/ISSUE_TEMPLATE/trial-feedback.yml` 仅作**草稿保留**；**用户 D519：整个语言设计清单全部写完再搞试用——不激活/不公开/不邀请/不填外部用户证据；COMMON-01-4 仍 ⬜**；本线不做任何公开试用动作；何时/如何公开、反馈处理与隐私渠道由 Lead/用户决定（当前无正式 SECURITY.md/私密渠道；issue 默认公开）；不虚构外部用户结果；不自动关 COMMON-01。
12. **common-01 文件一行同步（需 Lead 授权；B8 未改）**：`common-01-evidence-2027-01-01.md` 与 `common-01-external-trial-kit-2027-01-01.md` 仍写“OQ-U-05 仅 S1/GL-05 文档仍 S1 快照/待同步”，在 B8（S1–S6 已落、未收口）后已过时；B8 范围仅 `docs/manual`+`gl-05-*`+证据，未改 common-01；请 Lead 授权一行同步或由 Lead 处理。

## 3. 本线发现并已修（文档写域内；不涉及代码/18/03/CI）

- 教程附录 B：`#[test]` 由 ⬜ 改为 ✅ 函数级；拆出 `#![no_std]` ⬜；附录 C：补 `mem_replace`/`mem_swap`、`c"..."`/`fmt::write`/`log` 标 ⬜、指向 19；附录 D：用户泛型当前状态；§8.4/§12：用户泛型按 S1–S5 实况；新增 §2.8 布局（`size_of`/`align_of`/`offset_of`/`repr(C)`；const-assert 完整例）。
- `examples/09-string-format.man` 头注释 `formatted_len=20` → `34`（与 `examples.json` 期望/实测一致；`manual-verify` 仍 34/34）。
- `scripts/manual-index.ps1`/模板：诊断码计数 103→104（随 S5 `E-TRAIT-BOUND`）；早先 14:05 观察到的 WIP 漂移已随 S5 提交 + 18 §3.0 同步消除（`-CheckOnly` 104/104 PASS）。
- 未改 `crates/**`、`status/**`、`AGENTS.md`、`HANDOFF.md`、`规划清单/**`、`设计文档/**`、CI；未删证据；未 `git add -A`；只推 main；docs-only `[skip ci]`。
- **共享 index 事件（如实）**：`aecc0794e` 因并发 git index 同时带入了 std-host 已 staged 的 G8-0 Pool 分片 4 文件（`docs/l9.5/gl-08-host-std-slice4-2027-01-01.md`、`std/README.md`、`std/crates/man-alloc/src/{lib.rs,pool.rs}`、`std/crates/man-alloc/tests/{pool_contract.rs,pool_no_alloc.rs}`、`std/crates/man-std/src/lib.rs`）。内容未改、未丢失；本线只 `git add` 自己的文件但无法控制共享 index 的并发暂存；未 reset/force（不重写历史）；已告知 std-host；请 Lead/记录以 `aecc0794e` 为实际 commit，std-host 无需重复提交这些文件、不删证据。
- **`open-issues` 共享文件**：本线只追加 ISS-20270101-04（`Once`/`SpinLock` source-only BI WARN；P2/OPEN）；工作树同时含 std-host（ISS-02）/dap-debug（ISS-05）未提交编辑，故本线未整文件 `git add` 抢占提交；待相应线提交后核对（若对方提交包含本条目，以实际 commit 为准；若仍缺，再由本线或 Lead 补）。
- **B5 文档增量**：教程 v0.3.5（const 泛型 v1、位域 S1、B10–B13 §12B、GL-04b S6、附录 D、§12）；参考 03/09/12/13；15 §15.8；19 重生成 104 码 + §7 特性快照；README §2/§47；HTML 315,055/`8514dc62…`@14:21:56（v0.3.5 未归档/未独立复核）。**未改源码/03/18/CI；未删证据；B5-1/B5-2 用 `--only` 路径限定提交并 `show --stat` 核对。**
- **B6 COMMON-01 证据**：新增 `docs/l9.5/common-01-evidence-2027-01-01.md`（10 仓 LICENSE 10/10 `9d9ca130…`/MITNC；D505 Pure 例外当前不改；9 公开/Pure 私有/Man-App 未建；crates/std 无网络/遥测/账号/付费/广告代码；scripts 发布/验证工具联网已区分；dist/out SHA256 3/3 MATCH；SBOM C+1/离线 task-168/170 既有；COMMON-01-4 ⬜；5 项未签核）；旧 evidence 加指针；不改源码/许可/状态/Gate/CI；不关 COMMON-01；`git commit --only --` 仅本线文件。
- **B7 外部试用准备**：`docs/l9.5/common-01-external-trial-kit-2027-01-01.md`（现状：Gate-L NOT_PASSED/1.0 未完成/无 Release/二进制；MITNC-1.0 非 OSI；Pure 暂搁置；试用轨道 A–D；已知限制；OQ-U-05 S1–S4 已落/GL-05 文档 S1 快照待同步；D398 已定案口径；隐私/无遥测只写源码级；反馈问题清单；COMMON-01-4 仍 ⬜）；`.github/ISSUE_TEMPLATE/trial-feedback.yml`（环境/commit、步骤、期望、实际、日志/证据、公开意愿、联系方式可选、脱敏/非生产/公开性确认）；**未对外发帖/邀请/发布；未填真实外部用户结果；未改许可/源码/CI；不关 COMMON-01**。
- **B8 GL-05 位域同步**：教程 v0.3.6（§2.8/§6.1 位域 S1–S6 已落、未收口；S6 `2725a829d` 规范回填 + const 泛型位宽；§6.1 完整示例 `lanc --run` 实测 `a=2 b=31 c=12 d=2748 ga=7 gb=31 size=4 wz=1`；§12/§13.10/附录 D；md 148,034 B / `7606bea7…`）；参考 03（位域行/§3.3 示例/失败语义/常见坑）、12、13；15 §15.9；19 重生成 22,159 chars/`699a89dd…`（104 码 + §7 快照）；README §2/§48；证据 `-v036`：tutorial 15/15、fragments 0 failed（fences 132/complete-main 15/blocks 66/fragments 39/planned 3）、fragments-verify 28/28、manual-verify 34/34、reference 18/18、index PASS、doc_budget PASS；HTML 328,928/`b86f93cc…`@14:38:17（v0.3.6 未归档/未独立复核）；**未改源码/状态/Gate/许可/CI；未改 common-01；未删证据；`--only` 仅本线文件**。

## 4. 未做/阻塞/边界（如实）

- **未做**：独立“只读文档能写代码”试用/验收；clean VM/真机/arm64 教程实跑；教程 v0.3.6 归档/独立复核；B10–B13 重跑/verify/独立复核；B14+ 进教程；OQ-U-05 剩余（C 位域布局交叉验证、真实 MMIO 驱动回归、`const fn` 中位域读写、`const`/`static` 位域初始化 v1 显式拒绝、最终验证/独立复核；S1–S6 已落、未收口，GAP-28/GL-11a 仍开）；GL-05 关闭/Gate 勾选；P0 GAP-03/07/25 收口；GL-04a/04c、GL-08、GL-11 实现；性能/全量门/完整 conformance/审计/发布（D514 后置）。
- **B6 未做/待用户**：COMMON-01 签核/关闭；外部用户/市场证据；外部审计；发布前最终许可/SBOM/依赖确认；复现/SBOM/SHA/安装/回滚/离线复跑（Ubuntu strict air-gap/Debian 12/Windows 当前 bundle/arm64/D398）；运行态抓包/无遥测观察；P0 损失故障注入执行；社区文件（CONTRIBUTING/SECURITY/模板）取舍；Gate COMMON-01-1 措辞（Lead）。
- **B7 未做/待用户**：按 **D519** 仅作草稿保留、不激活/不公开/不邀请/不填外部用户证据（本线不做任何公开试用动作）；真实外部试用者反馈/结果（尚无；COMMON-01-4 仍 ⬜）；反馈处理与隐私/安全渠道（当前仅公开 issue；无 SECURITY.md/私密渠道）；外部审计；运行态无遥测观察（verify-runtime 内部有界任务；本线未做）；发布/二进制/签名（不做）；COMMON-01 签核/关闭；OQ-U-05 S2–S6 同步 GL-05 文档已由 **B8** 完成（S1–S6 已落、未收口）。
- **参考手册是草稿 v0.1**：`man` 块 **18/18** 经宿主 `lanc --run` 通过，仅证明这些宿主示例当前可运行；`text` 块（规划/负例/QEMU/`lanc test`/片段）由既有证据/边界覆盖，不逐块运行；不是性能/全量/独立复核证据。
- **不宣称**：GL-05 关闭、Gate-L 通过、1.0 完成、clean、已发布、`只读文档能写代码` 已独立验证、真机/干净 VM/arm64 已跑、GL-04b 收口、OQ-U-05 已收口/全部位域完成（S1–S6 已落但未收口；GAP-28/GL-11a 仍开）、B10–B13 已重跑/已 clean、`Once`/`SpinLock` 已作为用户可用特性；`bitfields` 14 tests/`volatile_field` 2 tests 为 core-2 提交证据、本线未独立复核。
- **后续建议**：D514 最终验证阶段统一全量门/独立复核/verify；本线暂歇，等 Lead 新任务（B14+ 逐批同步若 Lead 定范围；教程 v0.3.6 归档记录若 Lead 授权；参考手册逐章 review 修订；B6 evidence/B7 trial kit 中“GL-05 文档仍 S1 快照”一行同步需 Lead 授权；OQ-U-05 剩余边界待最终验证）。
