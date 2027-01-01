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

**核心证据**：`gl-05-manual-inventory-2027-01-01.md`；`gl-05-manual-index-2027-01-01.json`（19：19,196 chars，`md_sha256=569c2c15…`，104 码；`-CheckOnly` PASS）；`gl-05-*-2027-01-01-v034.json`（manual-verify 34/34、tutorial-check 13/13、fragments-check 0 failed [fences 128；complete-main 13；blocks 64；fragments 39]、fragments-verify 28/28）；`gl-05-reference-check-2027-01-01.json`（13 章/16 `man` 块/16 passed）。

## 2. 请求 Lead / 其他线（不阻塞本线后续 docs）

1. **GL-05 验收/勾选**：本线不勾 Gate 清单；请 Lead 按 `规划清单/Man三环Gate清单.md` L133–L142 评审本批（参考手册草稿/完整清单/教程 v0.3.4/证据）；**GL-05 仍未关闭（GL-05/06/07=1/3，仅 GL-07 CLOSED F1）**；P0 GAP-03/07/25、GL-04/08/11 依赖未清。
2. **教程 v0.3.4 归档/独立复核**：桌面 HTML 已重建 **284,494 B / SHA256 `053880d1e0b76a7ad576e38448d942de1067327e859da3d4787494a027eb557c` @2027-01-01 14:08:15**；旧 v0.3.3 263,565/`ae773781…` 与历史 28 份归档保留（不删）；**v0.3.4 尚未归档/未独立复评**（若要归档 29/29，请 Lead 安排；本线不自行改归档/不宣称）。
3. **GL-04b 收口**：S1–S5 已落地（`af11c4165`→`6bc60d69d`）、S6 规范回填 `1042ce592` 已提交；**是否收口由 Lead/验收**；本线按“实施中、收口未定”写，不写关闭；后续新提交/收口若改变用户可用面，可再同步教程/09/12 章（单次 docs 增量）。
4. **B10–B13 语义进教程/15**：未做（B9 仅在 12A/14 §14.9/15 §15.6；B10-R1/R2 仅短注）；是否/何时逐条进教程需 Lead 定范围（需重跑/补证据；本轮不追未收口批次）。
5. **`Once`/`SpinLock` source-only types（contract-bi WARN）**：见 `open-issues-2027-01-01.md` **ISS-20270101-04**（P2/OPEN）；请 Lead/GL-07 决定归类/是否补 BI；本线未改 03/18；`19` §3 只注明 WARN、不写成用户可用。
6. **clean VM/真机/arm64 教程实跑、“只读文档能写代码”独立验证**：非文档可解；本线不宣称；请环境/用户/独立窗口；QEMU 证据保留 `gl-05-qemu-verify-2026-12-22.json`（8/8；x86_64 TCG）。
7. **教程后续版本/HTML 范围**：本批只把 §2.8/§8.4/§12/附录 B/C/D 增量维护在 00 教程并重建桌面 HTML；**参考手册 01–13 不在桌面 HTML 内**（HTML 生成器只读 00）。若 Lead 要求把参考手册并入 HTML/新增章节，请指示（本线不自行扩大 HTML 范围/不重写全文）。
8. **完整清单覆盖口径**：`19` 由 18/03/源码/教程附录提取；BI 是 32 项概念索引（源码 131 函数/33 类型；`Once`/`SpinLock` WARN；83 source-only 函数名不逐条列）；若 Lead 需要“全量内建函数清单”，需另定单一源（当前不在 GL-05 判据/B1 范围）。

## 3. 本线发现并已修（文档写域内；不涉及代码/18/03/CI）

- 教程附录 B：`#[test]` 由 ⬜ 改为 ✅ 函数级；拆出 `#![no_std]` ⬜；附录 C：补 `mem_replace`/`mem_swap`、`c"..."`/`fmt::write`/`log` 标 ⬜、指向 19；附录 D：用户泛型当前状态；§8.4/§12：用户泛型按 S1–S5 实况；新增 §2.8 布局（`size_of`/`align_of`/`offset_of`/`repr(C)`；const-assert 完整例）。
- `examples/09-string-format.man` 头注释 `formatted_len=20` → `34`（与 `examples.json` 期望/实测一致；`manual-verify` 仍 34/34）。
- `scripts/manual-index.ps1`/模板：诊断码计数 103→104（随 S5 `E-TRAIT-BOUND`）；早先 14:05 观察到的 WIP 漂移已随 S5 提交 + 18 §3.0 同步消除（`-CheckOnly` 104/104 PASS）。
- 未改 `crates/**`、`status/**`、`AGENTS.md`、`HANDOFF.md`、`规划清单/**`、`设计文档/**`、CI；未删证据；未 `git add -A`；只推 main；docs-only `[skip ci]`。
- **共享 index 事件（如实）**：`aecc0794e` 因并发 git index 同时带入了 std-host 已 staged 的 G8-0 Pool 分片 4 文件（`docs/l9.5/gl-08-host-std-slice4-2027-01-01.md`、`std/README.md`、`std/crates/man-alloc/src/{lib.rs,pool.rs}`、`std/crates/man-alloc/tests/{pool_contract.rs,pool_no_alloc.rs}`、`std/crates/man-std/src/lib.rs`）。内容未改、未丢失；本线只 `git add` 自己的文件但无法控制共享 index 的并发暂存；未 reset/force（不重写历史）；已告知 std-host；请 Lead/记录以 `aecc0794e` 为实际 commit，std-host 无需重复提交这些文件、不删证据。
- **`open-issues` 共享文件**：本线只追加 ISS-20270101-04（`Once`/`SpinLock` source-only BI WARN；P2/OPEN）；工作树同时含 std-host（ISS-02）/dap-debug（ISS-05）未提交编辑，故本线未整文件 `git add` 抢占提交；待相应线提交后核对（若对方提交包含本条目，以实际 commit 为准；若仍缺，再由本线或 Lead 补）。

## 4. 未做/阻塞/边界（如实）

- **未做**：独立“只读文档能写代码”试用/验收；clean VM/真机/arm64 教程实跑；教程 v0.3.4 归档/独立复核；B10–B13 逐条进教程/15；GL-05 关闭/Gate 勾选；P0 GAP-03/07/25 收口；GL-04a/04c、GL-08、GL-11 实现；性能/全量门/完整 conformance/审计/发布（D514 后置）。
- **参考手册是草稿 v0.1**：`man` 块 16/16 经宿主 `lanc --run` 通过，仅证明这些宿主示例当前可运行；`text` 块（规划/负例/QEMU/`lanc test`/片段）由既有证据/边界覆盖，不逐块运行；不是性能/全量/独立复核证据。
- **不宣称**：GL-05 关闭、Gate-L 通过、1.0 完成、clean、已发布、`只读文档能写代码` 已独立验证、真机/干净 VM/arm64 已跑、GL-04b 收口、B10–B13 已进教程、`Once`/`SpinLock` 已作为用户可用特性。
- **后续建议**：D514 最终验证阶段统一全量门/独立复核/verify；本线可继续做 docs-only：教程 v0.3.4 归档记录（若 Lead 授权）、参考手册逐章 review 修订、B10–B13 教程增量（若 Lead 定范围）、`parallel-docs-requests` 归档。
