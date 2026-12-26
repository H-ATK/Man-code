# 独立评审 P34 中期汇总（**非终稿 / 非 P34 收口**）：B9 R11–R19（**9/10**；R20 未收口/未复核）；verify R16–R19 已核（批次 `3bb9b12a`；R20 待）；v55（不预判 v56）（2026-12-27 03:3x–06:4x；D234–D272）

> **性质声明（D272）**：本文件为 **P34 中期汇总（interim）**，**不是 P34 终稿、不是 P34 收口、不构成 B9 R11–R20 的 10/10 结论**。**P34 终稿（10/10）须等 B9-R20 收口 + verify 后再写**（D272）。R20 单列待办；R20 未复核（无报告/无 commit，不写结果）。
> 角色：独立评审 AI `independent-review`（task-99；P34 = B9 R11–R20；L2 只读；只写 `docs/l9.5/independent-review-*`）。不预判 v56；不碰 WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（interim）**：
> - **B9 R11–R19 逐轮复核通过（9/10；P34a–P34i 已入库）**：R11 死亡持有者借用 NLL 活性；R12 活跃共享借用+只读；R13 Vec 共享+读；R14 结构兄弟字段；R15 同字段名跨数组字段；R16 Vec 死亡可变持有者；R17 字段引用链兄弟区 `&mut`；R18 嵌套结构兄弟字段；R19 下标后嵌套兄弟字段 `&mut`。**无新 IR/FN 候选**（三轮未发现新 FP：R17/R18/R19）；**v55 保持 82/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 67；P0 44/41**。
> - **B9-R20 未收口/未复核**（D271）：R20 自 05:53:43 后无 fix/报告/回填/门产物；lock 05:51:37 无进程；crates 仅 `lanc/tests/borrow_soundness.rs` M；**B9 保持 19/40**；R20 无报告/无 commit → **未复核**；P34 终稿待 R20+verify。
> - **verify**：R11–R15 已核（38/38、40/40、44/44、48/48、44/44）；**R16–R19 批次已核**（`3bb9b12a`；26/26、26/26、26/26、24/24；Rust 13=6+7、13=5+8、13=5+8、12=5+7；borrow 146/147/148/149；R-12 11/11；见 §4A；R17 文档过宽已更正）。
> - **评审边界**：逐轮独立构建/门探针/Rust 对照/R-12（11/11）/回归/CI/回填/范围已核；**全量 B8/B9 gate 探针重扫未完成（不作 0 diff 声明；0 diff=verify）**；R13 以 CI 重跑后 clean（D261）；探针更正与 R20 停顿如实记录。

## 1. 逐轮汇总（R11–R19）

| 轮 | fix / 回填 | 范围 | 测试 / borrow | 门（尝试1） | CI | 独立复核 / verify | 行为收口（FP→修；保持拒；FP→后轮） |
|---|---|---|---|---|---|---|---|
| R11 | `25d6e991` / `59f09965` | l-mir/lower.rs+borrow | 1873 / 141 | ~807s | `51987157446` success | P34a；verify `930e2388` 38/38；R10 2 预期 diff；R9..R1/B8/B7 0 | 死亡持有者借用 NLL 活性放行（F_FN2/F_FN3/dead shared/dead method）；活跃共享借用→R12；Vec 共享/死亡→R13+；无 IR |
| R12 | `f0b5d74c` / `05202acf` | l-mir/lower.rs+borrow | 1874 / 142 | 825.2s | `51991914221` success | P34b；verify `ded1f5f6` 40/40；R11 1 预期；R10..R1/B8/B7 0 | 活跃共享借用+只读放行；活跃可变/共享+`&mut` 拒；Vec 共享+读→R13；无 IR |
| R13 | `af95bbff` / `7e1d62b9` | l-mir/lower.rs+borrow | 1875 / 143 | 808.3s | attempt1 `51994532518` failure 仅 windows-latest DAP 偶发→重跑 `51996376635` success 4/4（D261 clean） | P34c/1A；verify `9b46b21c` 44/44；R12 1 预期；R11..R1/B8/B7 0 | Vec 共享+只读放行；Vec 死亡/循环可变持有者→R14+；无 IR |
| R14 | `6d6c3e4a` / `e8efee58` | l-mir/lower.rs+borrow | 1876 / 144 | 828.0s | `51999215688` success | P34d；verify `5aac0be2` 48/48；R13 22/R12..R1/B8 171/B7 old 55/54/66 0；Rust 24=7+17 | 结构兄弟字段互斥借用放行（`sa.arr[0].r` vs `sa.w.r`）；同元素/借根仍拒；w→arr &mut、arr→arr2 &mut、Vec 死亡/循环→R15+；无 IR |
| R15 | `f2757418` / `fce62e43` | l-mir/lower.rs+borrow | 1877 / 145 | 809.0s | `52001846488` success | P34e/2A；verify `2f67a01a` 44/44；R14 1 预期；R13..R1/B8/B7 0；Rust 22=7+15 | 同字段名跨数组字段（`arr[0].r` vs `arr2[0].r`）放行；同元素/跨索引/借根仍拒；w→arr &mut、Vec 死亡/循环→R16+；无 IR；探针更正（arr→arr2[0].s R14 已允） |
| R16 | `8abe93ea` / `d7e364e7` | l-mir/lower.rs+borrow | 1878 / 146 | 779.8s | `52004571143` success | P34f；verify `3bb9b12a` 26/26（批次）；见 §4A | Vec 死亡可变持有者放行（逃逸/被借/活跃/容器别名仍拒）；w→arr &mut→R17+；无 IR |
| R17 | `7b9c9458` / `525485c7` | **l-borrow/lib.rs+check.rs**+borrow | 1879 / 147 | 771.4s | `52007057496` success | P34g；verify `3bb9b12a` 26/26（批次）；R17 文档过宽更正见 §4A | 字段引用链兄弟区 `&mut` 放行（`Borrow.origin`+`origin_disjoint`）；同字段/同元素/跨索引/借根拒；B7-R3 容器保持；**本轮未发现新 FP**；无 IR |
| R18 | `a4a37aea` / `ae57ff22` | l-mir/lower.rs+**l-borrow/check.rs**+borrow | 1880 / 148 | 800.9s | `52009625686` success | P34h；verify `3bb9b12a` 26/26（批次）；见 §4A | 嵌套结构兄弟字段放行（`inner.arr` vs `inner.w`/`inner2`）；同字段/同元素/跨索引/借根拒；B7-R3 容器保持；**本轮未发现新 FP**；无 IR；Rust 初版 p3 复用更正 |
| R19 | `3686ad55` / `838578dc` | l-mir/lower.rs+borrow | 1881 / 149 | 789.4s | `52012068123` success | P34i；verify `3bb9b12a` 24/24（批次）；见 §4A | 下标后嵌套兄弟字段 `&mut` 放行（`arr[0].inner.r` vs `arr[0].inner.s`/`arr[1].inner.s`）；同叶/跨索引同叶/借根拒；B7-R3 容器保持；**本轮未发现新 FP**；无 IR |
| **R20** | **无（WIP）** / 无 | crates M `lanc/tests/borrow_soundness.rs` | 1881（R19 后） | — | — | **未复核**（无报告/无 commit；D271） | **R20 未收口/未复核；B9 保持 19/40**；verify/门/回填无产物（05:53:43 后）；不写结果 |

## 2. 计数与状态（interim）

- **B9 19/40**（R1–R19 收口；R20 未收口；P34 9/10）；**B9 11/40→19/40**；测试 **1873→1881**；`borrow_soundness` **141→149**；门 R11–R19 全部 attempt1 PASS（R13 重跑后 clean）；CI R11–R19 全部 success（R13 重跑；其余 attempt1）；`checks` 406；bins 129；诊断码 102。
- **v55 保持**：82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 67；P0 44/41 闭；P1 12；P2 26（17/2/3/4）；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED（不重开）。
- **verify**：R11 `930e2388` 38/38；R12 `ded1f5f6` 40/40；R13 `9b46b21c` 44/44；R14 `5aac0be2` 48/48；R15 `2f67a01a` 44/44；**R16–R19 已核**（`3bb9b12a`；26/26、26/26、26/26、24/24；Rust 13=6+7、13=5+8、13=5+8、12=5+7；borrow 146–149；R-12 11/11；回归 0 diff 见 §4A）。
- **R13 clean**：D261（CI 重跑 `51996376635` success 4/4，head `7e1d62b9`，11m22s；attempt1 仅 windows-latest DAP `dap_pause_during_step_into_long_call_then_continue` 偶发；本地 dap 107/107）；回填 `e512e303`/台账 `b0ab2876`。
- **R20 停顿**：D271/D272（自 05:53:43 后无 R20 fix/报告/回填/门产物；lock 05:51:37 无进程；crates 仅 borrow_soundness M；未收口）；截至 06:2x 见 cargo/rustc 活动（WIP/构建中，仍无 R20 报告/commit；**不写结果**）；**B9 保持 19/40**；P34 终稿（10/10）等 R20+verify；允许 interim（9/10，非终稿）。
- **B8 归档 29/40**（P32 归档 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；**B7 归档 29/40**；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R19**）；C+5=A；C+3/C+2 不动；D193–D272 仅记录；教程 v0.3.2（254,082/`6f814e0a`）；verify task-100/101（R16–R19 待）；docs task-105 hold；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；task-92 完成；**task-99 in_progress（P34 终稿待 R20+verify）**。

## 3. 风险 / 更正 / 诚实边界

- **R20 未收口**：不写 R20 结果/不写 10/10；P34 终稿待 R20 收口+verify；若 R20 长期不恢复，按 Lead 决定处理（本 interim 不构成收口）。
- **全量重扫未完成**：独立评审未做完整 B8/B9 gate 探针重扫；各轮 0 diff 以 verify 为准（R11 2 预期/R12 1/R13 1/R14 0/R15 R14 1 预期；R16–R19 待）；不把局部探针等同全量。
- **探针/对照更正（如实）**：R11 初版探针（o 死亡/allow；X1/X5/mix/D13 需 p 被 a 借）；R12 base p3/q3 更正；R13/R14 Rust 对照更正；R15 `arr→arr2[0].s` R14 已允；R16 vbase 漏 `}` 已修；R17 `w→arr`/`arr→arr2` 属 FP；R18 Rust 初版 `p3` 复用致全 E0499 已更正（两套独立字段引用）；R19 Rust 初版 `p` 未借→`bump(p.b)`/`add_mut(&mut p)` 0，补 `o=W(&mut p)` 后 E0503/E0499；上述均为探针构造/标注问题，不改变各轮通过结论。
- **R13 CI flake**：attempt1 仅 windows-latest DAP 偶发；重跑 success（D261）；非 R13 回归。
- **不预判 v56**（P34 未终稿/IR 未新开）；不发布/P0 不 waiver/L2；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38；不碰 R20 WIP/锁。

## 4. 待办（P34 终稿前）

1. **R20**：收口（fix/报告/门/CI/回填/verify）→ 独立复核（构建/门探针/Rust/回归/R-12/范围；新 P0 候选先报 Lead）。
2. ~~**verify R16–R19**：到齐后交叉~~——**已完成（`3bb9b12a`；见 §4A）**；R17 文档过宽已更正。
3. **P34 终稿（10/10）**：R20+verify 到齐后写；更新状态/矩阵/候选/复评；若 R20 不恢复，按 Lead 决定（不自行按 10/10 写）。

## 4A. 补记（2026-12-27 06:3x；verify R16–R19 批次 `3bb9b12a`）

- **verify R16–R19 批次完成（`3bb9b12a`；task-100）**：R16 `8abe93ea`/回填 `d7e364e7`（探针 13=26/26；Rust 13=6 拒+7 允；borrow 146/146）；R17 `7b9c9458`/回填 `525485c7`（26/26；Rust 13=5+8；borrow 147/147）；R18 `a4a37aea`/回填 `ae57ff22`（26/26；Rust 13=5+8；borrow 148/148）；R19 `3686ad55`/回填 `838578dc`（12=24/24；Rust 12=5+7；borrow 149/149）；R-12 各 11/11；回填均 docs-only；四轮均无新 IR/FN；R16–R19 复核通过。
- **回归（0 diff 核对）**：R16：R15 2/R14 2/R13 2 diff 预期（`F_vec_dead_mut`/`F_vec_loop_mut`/`vec_dead_mut_holder`/`vec_loop_mut_holder` 拒→允）；R17：R16/R15/R14 各 1 diff 预期（`F_w_mut_arr` 拒→允）；R18：R17 0 diff；R19：R18 0 diff；R12..R1、B8 171、B7 55/54/66 全 0 diff。
- **R17 更正（重要；与 verify 对齐）**：R17 报告/D268 将 `arr→w`、`w→w.s`、`arr→arr.s` 列为「R16 拒→R17 允」**过宽**；verify 矩阵显示这 4 个探针在 **R16 已允**（R17 初跑 22/26，4 violations，改标 allow 后 26/26）；**R16→R17 实际修复仅 `w→arr`、`w→arr.s`**。本评审 **P34g 表格亦沿用了 R17 报告的过宽列表**（但我方 R17 gate 探针 `arr_mut_w`/`w_mut_w_s`/`arr_mut_arr_s` 实测 0→0；仅 `w_mut_arr`/`w_mut_arr_s` 1→0）；**更正**：R17 实质修复为 `w→arr`/`w→arr.s`（FP 收口有效；Rust 对齐）；`arr→w`/`w→w.s`/`arr→arr.s` R16 已允（非 R17 修复）；R17 无新 FN/IR；D268 口径按 verify 更正。R16 文档「`arr→arr2` &mut FP→R17+」中 `arr→arr2` R15 已收口；仅 `w→arr` 留 R17。
- **R18/R19 Rust 探针构造更正**：初版复用 `p3/p4` 或重复定义产生 E0499/E0428，已用独立根修正（R18 5 拒+8 允；R19 5 拒+7 允）；与本评审 P34h/P34i 记录的探针更正一致，未据探针 bug 推断产品 FP。
- **R20 仍待定**：R20 未收口/未复核（D271；verify 未写 R20 结果）；**P34 终稿（10/10）仍待 R20 收口**；R16–R19 verify 已到齐；本 interim 仍为 9/10、非终稿/非收口。

## 5. 签署与限制（interim）

- 本文件为 **P34 中期汇总（非终稿/非 P34 收口）**：B9 R11–R19 逐轮复核通过（9/10）；R20 未收口/未复核；verify R16–R19 已核（`3bb9b12a`；R20 待）；v55 82/OPEN 7（P0 3；P2 4；closed 67；P0 44/41）；B9 19/40；B8 归档 29/40；B7 归档 29/40；不预判 v56；C+4 冻结/D178；C+5=A；D193–D272 仅记录；教程 v0.3.2；verify task-100/101/task-89 不代签；docs task-105 hold；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；B9 R20 WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
