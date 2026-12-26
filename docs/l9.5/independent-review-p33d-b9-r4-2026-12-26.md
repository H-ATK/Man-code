# 独立评审 P33d：B9-R4 单元复核——**B9-R4 通过（经 `&mut` 引用字段赋值不再要求 `let mut w` FP 修复；无新 IR；R21 S4 更正确认）**；array X3/X4 仍 FP→B9-R5+；B9 4/40；R5 WIP；v51（不预判 v52）（2026-12-26 23:1x–23:5x；D234–D240）

> 角色：独立评审 AI `independent-review`（task-92；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9 R1–R40；**B9-R4 `22bf0702`/回填 `14d14947`**（门 825.4s/1865/0/6/146+QEMU 8/8；CI `51967012510` success 4/4；borrow 133；B9 4/40；**R5 WIP**）；P33 = B9 R1–R10（task-92）；R1–R3 已复核（P33a–P33c）；R4 本单元；R5–R10 待；不预判 v52；不碰 B9-R5+ WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P33d；不代签/不发布/P0 不 waiver/L2）**：
> - **B9-R4 复核通过**：`22bf0702`（`crates/l-hir/src/check.rs` + `borrow_soundness`；`place_mutability` 的 Field/Index：base 类型 `&mut T` 且非 shared 屏障 → `Yes`；`behind_shared` 判共享引用/`&T`/Vec 下标保守屏障；**FP 修复**；**无新 P0/IR**）；**A1 `w.r.a=9`、A2 循环内、A3 `+=`、A4 循环内 `+=`、B5 不可变数组 `a[0].r.a=9` R3 拒→R4 允**（6 gate 探针 1→0；Rust 0）；**保持拒：B1 `s:&W; s.r.a=9`、B2 `w.r=&mut q`（不可变 w）、C2 `a[0].r=&mut q`、C1 不可变 Vec 下标 `v[0].r.a=9`**（Rust E0594/E0596）；Vec 可变下标 B6 允（R3 已允）；`(*w.r).a=9`/`w.r.bump(1)`/`o.w.r.a=9` 保持允；**R21 报告 §4 S4 更正确认**：R21 报告称 `w.r.a=9`「let mut w 与否均可」，实际 B8-R21–B9-R3 要求 `let mut w`（B9-R4 修复并更正；Rust 允）；**array X3/X4 仍拒（保守 FP；Rust 0；→B9-R5+）**；Vec X3/X4 非 FP；S7/Z3/Z4 保持；IR-78/IR-79/IR-80 保持 CLOSED；测试 9 允+3 拒；borrow 133/1865；R-12 11/11；范围 `l-hir/src/check.rs`+borrow；回填 docs-only；CI `51967012510` success 4/4；门 825.4s/1865+QEMU 8/8；evidence 1869/1865/6/1863。
> - **状态**：**v51：80 发现；CLOSED_BY_REVIEW 64；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 65；P0 42/39 闭**；IR-78/IR-79/IR-80 CLOSED；**B9 4/40**；B8 归档 29/40（P32 归档终稿 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R5 WIP；R6–R10 待；不预判 v52；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R4**）；C+5=A；D193–D240 仅记录；教程 v0.3.2（254,082/`6f814e0a`）；verify task-91/93（B8 R29 完成 f1df908c；B9-R1 完成 680605c7；B9 R2–R10 待）；verify task-89（repair zip；不属 P33）；docs task-95/96 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **待办**：B9-R5–R10 到齐/收口后加入 P33 批次复核（每轮临时构建/探针/Rust/回归/R-12/门/CI/回填/范围；新 P0 候选先报 Lead、不自行关闭）；**array X3/X4→B9-R5+**；R5+ WIP/锁不碰；R21 S4 更正已记（B9-R4 报告/P-256/21 §491）；verify/docs 对齐；P33 终稿待 R1–R10。

## 1. B9-R4 独立复核

| 用例 | B9-R3 | B9-R4 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|
| A1 `w.r.a=9`；A2 循环内；A3 `+=`；A4 循环内 `+=`；B5 `a[0].r.a=9`（不可变数组） | 拒（FP） | **允** | 0 | B9-R4 修（6 探针） |
| B1 `s:&W; s.r.a=9` | 拒 | 拒 | E0594 | 保持（`不能通过 &T 写`） |
| B2 `w.r=&mut q`（不可变 w）；C2 `a[0].r=&mut q` | 拒 | 拒 | E0594 | 保持 |
| C1 不可变 Vec 下标 `v[0].r.a=9` | 拒 | 拒 | E0596 | 保持（Vec 保守屏障） |
| B6 `v[0].r.a=9`（mut v）；`(*w.r).a=9`；`w.r.bump(1)`；`o.w.r.a=9` | 允 | 允 | 0 | 保持 |
| **array X3/X4** | 拒 | 拒（**保守 FP**） | 0 | **→B9-R5+** |
| Vec X3/X4；S7；Z3/Z4；IR-80 保持 | — | 保持 | — | — |
| R-12 | 11/11 | **11/11** | — | — |
- 探针：R4 gate 12 探针 R3→R4：`assign_through_mut_field`、`assign_through_mut_field_in_loop`、`compound_assign_through_mut_field`、`compound_assign_in_loop`、`array_elem_mut_field_assign_allowed`、`nested_struct_mut_field_assign_allowed` 1→0（6 项）；`shared_ref_field_assign`/`ref_field_reassign_immutable`/`array_ref_field_reassign_immutable` 1→1；explicit deref/method/vec_elem_mut 0→0；`%TEMP%\b9r4-probe`：A1/A2/A3/A4/B5 1→0；A5/A6/B3/B6/B8/B10 0→0；B1/B2/C1/C2 1→1；K/L 循环边界保持；R-12 11/11；**全量 B8/B9 gate 探针重扫在门/负载下未完成（已中止；R4 门 1865/1865 含 borrow 133、R4 探针 12、`%TEMP%` 31、R-12 11/11 已核；verify/下一批补全）**——不作“0 diff”声明。
- 门/CI/回填/范围：门尝试1 825.4s/1865/0/6/146+QEMU 8/8；CI `51967012510` success 4/4（API 核验）；回填 `14d14947` docs-only；borrow 133；测试 1865（9 允+3 拒 `ref_field_assign_mut_allowed`）；范围 **`crates/l-hir/src/check.rs`+`crates/lanc/tests/borrow_soundness.rs`**（B9 首次 l-hir 改动；无 l-borrow 改动）；无其它 crates/C+4/C+3/C+2；R21 S4 更正（B9-R4 报告/P-256/21 §491）。
- 更正/边界：**R21 报告 S4 与实现不符**（R21 称 `w.r.a=9` 不需 `let mut w`；B8-R21–B9-R3 实际要求；B9-R4 修复；R21 历史报告需 Lead correction）；`Vec` 不可变下标保守视为屏障（C1 拒；Rust E0596）；数组下标为 place（B5 允；Rust 0）；raw ptr/Box 不变；**array X3/X4 仍 FP→R5+**；R4 无新 P0/IR。

## 2. 判定 / 状态 / 待办

- **B9-R4 复核通过**；R21 S4 更正确认；array X3/X4 保守 FP→B9-R5+；R5 WIP；R6–R10 待；v51；不预判 v52。
- **v51**：**80 发现；CLOSED_BY_REVIEW 64；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 65；P0 42/39 闭；P1 12；P2 26（17/2/3/4）；B9 4/40；B8 归档 29/40；B7 归档 29/40；R5 WIP；R6–R10 待。
- **C+4/D193–D240/verify/docs/repair**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R4）；C+5=A；C+3/C+2 不动；D193–D240 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`；不审旧 346,974）；verify task-91/93（B8 R29 完成 f1df908c；B9-R1 完成 680605c7；B9 R2–R10 待）；verify task-89（repair 便携 zip；GAP-35 OPEN；不属 P33）；docs task-95/96 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **待办**：B9-R5–R10 到齐/收口 → P33 批次复核；array X3/X4 保守 FP→B9-R5+；新 P0 候选逐项（先报 Lead、不自行关闭）；R5+ WIP/锁不碰；R21 S4 更正同步（Lead）；verify/docs 对齐；P33 终稿待 R1–R10。

## 3. 签署与限制

- 本意见为独立评审 L2 只读复核（P33d；task-92）：B9-R4 复核**通过**；无新 P0/IR；R21 S4 更正确认；array X3/X4 保守 FP 候选 B9-R5+；v51 80/OPEN 7（P0 3；P2 4；closed 65；P0 42/39）；B9 4/40；B8 归档 29/40；B7 归档 29/40；R5 WIP；R6–R10 待；不预判 v52；C+4 冻结/D178；C+5=A；D193–D240 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-91/93/task-89 不代签；docs WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；B9 R5+ WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
