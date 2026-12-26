# 独立评审 P33c：B9-R3 单元复核——**B9-R3 通过；IR-80 候选确认（循环回边字段引用读+根 FN；D238 OPEN [P0]；R3 保守收口）；建议 Lead 收口 IR-80→CLOSED_BY_REVIEW；array X3/X4→B9-R4+；B9 3/40；R4 WIP；v50（不预判 v51）**（2026-12-26 22:5x–23:1x；D234–D238）

> 角色：独立评审 AI `independent-review`（task-92；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9 R1–R40；**B9-R3 `b127669d`/回填 `1c54e2e1`**（门 862.9s/1864/0/6/146+QEMU 8/8；CI `51964280244` success 4/4；borrow 132；**IR-80 [P0] OPEN（D238；v50 80/OPEN 8）**；B9 3/40；R4 WIP）；P33 = B9 R1–R10（task-92）；R1/R2 已复核（P33a/P33b）；R3 本单元；R4–R10 待；不预判 v51；不碰 B9-R4+ WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P33c；不代签/不发布/P0 不 waiver/L2）**：
> - **B9-R3 复核通过（新 P0 候选 IR-80 确认；R3 保守收口）**：`b127669d`（**循环回边字段引用读+根 FN**；`loop_uses_any` 可达表保守收口）；**M4 `for ... { s += w.r.b + p.b + i }`、N4、N8、P1 `f(w.r.b,p.b)`、P2 `(w.r.b,p.b)`、P3 重借用局部循环内、P4 其它根 q 在 B9-R2 均允（FN）→B9-R3 改拒**；**Rust 1.100.1 实测：M4/N4/N8/P1/P2/P3 E0503（p.b）、P4 E0503（q.b）**；保持允 M3/N2/N7/N9/P5/M1（Rust 0；可达表：range preheader/break 无回边/match 非循环）；保持拒 N3/N5/N6（Rust E0503）；**IR-80 → D238 OPEN [P0]（v50 80/OPEN 8：P0 4=IR-01/02/03/80；P2 4；closed 64；P0 42/38）**；R4+ 根解析；**建议 Lead 在本 P33c 后收口 IR-80 → CLOSED_BY_REVIEW [P0]（不代签，不自行关闭）**；array X3/X4 仍拒（保守 FP；Rust 0；→B9-R4+）；Vec X3/X4 非 FP；S7/Z3/Z4 保持；测试 8 拒+6 允；borrow 132/1864；R-12 11/11；B8/B9 gate 探针 0 diff；范围仅 check.rs+borrow；回填 docs-only；CI `51964280244` success 4/4；门 862.9s/1864+QEMU 8/8；evidence 1868/1864/6/1862。
> - **状态**：**v50：80 发现；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 4：IR-01/02/03/80；P2 4：IR-28/29/35/38；P1 0）；closed 64；P0 42/38 闭**；IR-78/IR-79 CLOSED；IR-80 OPEN（候选确认；建议收口）；**B9 3/40**；B8 归档 29/40（P32 归档终稿 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R4 WIP；R5–R10 待；不预判 v51；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R3**）；C+5=A；D193–D238 仅记录；教程 v0.3.2（254,082/`6f814e0a`）；verify task-91/93（B8 R29 完成 f1df908c；B9-R1 完成 680605c7；B9 R2–R10 待）；verify task-89（repair zip；不属 P33）；docs task-94 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **待办**：Lead 收口 IR-80（→CLOSED_BY_REVIEW [P0]/v51 按实际；不预判）→ 本报告将补记；B9-R4–R10 到齐/收口后加入 P33 批次复核（每轮临时构建/探针/Rust/回归/R-12/门/CI/回填/范围；新 P0 候选先报 Lead、不自行关闭）；IR-80 R4+ 根解析（R4 WIP）；array X3/X4→B9-R4+；R4+ WIP/锁不碰；verify/docs 对齐；P33 终稿待 R1–R10。

## 1. B9-R3 独立复核

| 用例 | B9-R2 | B9-R3 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|
| M4 `for ... { s+=w.r.b+p.b+i }`；N4 `let x=w.r.b+p.b`；N8 嵌套 if；P1 `f(w.r.b,p.b)`；P2 `(w.r.b,p.b)`；P3 `r=&mut *w.r; for... { r.b+p.b }`；P4 `w.r.b+q.b` | **允（FN）** | **拒** | E0503（M4/N4/N8/P1/P2/P3 p.b；P4 q.b） | **IR-80：B9-R3 保守收口** |
| M3 `for i in 0..w.r.b { s+=p.b+i }`；N2 `while...{ let x=p.b; ...; break }`；N7 `while...{ s+=w.r.b+p.b; break }`；N9；P5 `for i in 0..(w.r.b+p.b)`；M1 `match w.r.b` | 允 | 允 | 0 | 保持允（无回边/preheader/非循环） |
| N3 `let x=w.r.b; s+=x+p.b`；N5 根在前；N6 后 `w.r.a` | 拒 | 拒 | E0503 | 保持拒 |
| **array X3/X4** | 拒 | 拒（**保守 FP**） | 0 | **→B9-R4+** |
| Vec X3/X4 | 拒 | 拒（非 FP） | E0502/E0499 | 保持（D231） |
| S7 嵌套重借用；Z3/Z4 | 允 | 允 | 0 | 保持（R2/R28） |
| R-12 | 11/11 | **11/11** | — | — |
- 探针：R3 gate 14 探针 B9-R2→R3：`for_body_bin_root`、`for_body_let_bin_root`、`for_body_other_root`、`for_call_root`、`for_nested_if_bin_root`、`for_tuple_root`、`reborrow_outside_loop` 0→1（7 项）；range/while-break/match/for-sep 1→1 或 0→0 保持；`%TEMP%\b9r3-probe`：M4/N4/N8/P1/P2/P3/P4 0→1；M1/M3/M5/N2/N7/N9/P5 0→0；M2/M6/M7/N1/N3/N5/N6 1→1；B8/B9 gate 探针 0 diff；R-12 11/11。
- 门/CI/回填/范围：门尝试1 862.9s/1864/0/6/146+QEMU 8/8；CI `51964280244` success 4/4（API 核验）；回填 `1c54e2e1` docs-only；borrow 132；测试 1864（8 拒+6 允 `loop_body_field_ref_read_fp_closed`）；范围仅 check.rs+borrow；无其它 crates/C+4/C+3/C+2；IR-80 登记 D238 `c68500cb`。
- 边界/诚实：R3 只保守收口循环回边（M4/N4/N8/P1/P2/P3/P4）；根解析/精确循环分析留 R4+；M3/N2/N7/N9/P5/M1 按可达表保持允（Rust 0）；N3/N5/N6 保持拒；array X3/X4 仍 FP（→B9-R4+）；R3 无其它新 P0/IR；R2 报告 S7e/S7f 行已在前批更正（R1 已允）；R3 报告与实测/Rust 一致。

## 2. 判定 / 状态 / 待办

- **B9-R3 复核通过**；**IR-80 候选确认（P0；D238 OPEN；R3 保守收口；R4+ 根解析）**；建议 Lead 收口 IR-80→CLOSED_BY_REVIEW [P0]（据 D227/D230 先例；本报告不代签）；array X3/X4 保守 FP→B9-R4+；R4 WIP；R5–R10 待；v50；不预判 v51。
- **v50**：**80 发现；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 4：IR-01/02/03/80；P2 4：IR-28/29/35/38；P1 0）**；closed 64；P0 42/38 闭；P1 12；P2 26（17/2/3/4）；B9 3/40；B8 归档 29/40；B7 归档 29/40；R4 WIP；R5–R10 待。
- **C+4/D193–D238/verify/docs/repair**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R3）；C+5=A；C+3/C+2 不动；D193–D238 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`；不审旧 346,974）；verify task-91/93（B8 R29 完成 f1df908c；B9-R1 完成 680605c7；B9 R2–R10 待）；verify task-89（repair 便携 zip；GAP-35 OPEN；不属 P33）；docs task-94 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **待办**：Lead 收口 IR-80（本报告后补记）；B9-R4–R10 到齐/收口 → P33 批次复核；IR-80 R4+ 根解析；array X3/X4 保守 FP→B9-R4+；新 P0 候选逐项（先报 Lead、不自行关闭）；R4+ WIP/锁不碰；verify/docs 对齐；P33 终稿待 R1–R10。

## 2A. 补记（2026-12-26 23:1x；D239 收口）

- **Lead 已收口 IR-80（D239 `02071689`）**：**IR-80 → CLOSED_BY_REVIEW [P0]**（B9-R3 `b127669d`/回填 `1c54e2e1` 保守收口；verify `6c31c0c9`；independent P33c `b1ff8601`；M4/N4/N8/P1/P2/P3/P4 改拒；array X3/X4 FP→B9-R4+）。
- **v51 更新**：80 发现；**CLOSED_BY_REVIEW 64**；CWL 1；FIXED 4；PARTIAL 4；**OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；**closed 65；P0 42/39 闭**；IR-78/IR-79/IR-80 CLOSED；B9-R3 收口 3/40；B9-R4 WIP；R5–R40 待；不预判 v52；不发布/P0 不 waiver/L2。**独立 P33c 结论不变；IR-80 关闭与记录一致；R4–R10 待批。**

## 3. 签署与限制

- 本意见为独立评审 L2 只读复核（P33c；task-92）：B9-R3 复核**通过**；IR-80 候选确认（D238 OPEN [P0]；R3 保守收口；建议 Lead 收口→CLOSED_BY_REVIEW）；array X3/X4 保守 FP→B9-R4+；v50 80/OPEN 8（P0 4：IR-01/02/03/80；P2 4；closed 64；P0 42/38）；B9 3/40；B8 归档 29/40；B7 归档 29/40；R4 WIP；R5–R10 待；不预判 v51；C+4 冻结/D178；C+5=A；D193–D238 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-91/93/task-89 不代签；docs WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38/80。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；B9 R4+ WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
