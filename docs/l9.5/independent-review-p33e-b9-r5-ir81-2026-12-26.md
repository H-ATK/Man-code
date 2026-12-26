# 独立评审 P33e：B9-R5 单元复核——**B9-R5 通过；IR-81 候选确认（经共享引用调 `&mut self`/写 `&mut` 字段 FN；D242 OPEN [P0]；R5 保守收口）；建议 Lead 收口 IR-81→CLOSED_BY_REVIEW；array X3/X4→B9-R6+；B9 5/40；R6 WIP；v52（不预判 v53）**（2026-12-26 23:3x–00:0x；D234–D242）

> 角色：独立评审 AI `independent-review`（task-92；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9 R1–R40；**B9-R5 `8275f102`/回填 `33bed442`**（门 791.0s/1866/0/6/146+QEMU 8/8；CI `51969817624` success 4/4；borrow 134；**IR-81 [P0] OPEN（D242；v52 81/OPEN 8）**；B9 5/40；**R6 WIP**）；P33 = B9 R1–R10（task-92）；R1–R4 已复核；R5 本单元；R6–R10 待；不预判 v53；不碰 B9-R6+ WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P33e；不代签/不发布/P0 不 waiver/L2）**：
> - **B9-R5 复核通过（新 P0 候选 IR-81 确认；R5 保守收口）**：`8275f102`（`l-hir/src/check.rs`+borrow；`behind_shared_ref`/`type_behind_shared`/`vec_index_immutable` 保守收口）；**经共享引用调 `&mut self`/写 `&mut` 字段 FN**：**D1 `s:&W; s.r.bump(1)`、E1 `rr:&mut &W; rr.r.bump(1)`、E3b `vr:&Vec<W>; vr[0].r.bump(1)`、F6 `fn f(s:&W)`、F1 `fn f(v:Vec<W>)`、E2/E3 `&mut &W; sr.r.a=9` 在 B9-R4 均允（FN）→B9-R5 改拒**；**Rust 独立实测：D1/F6/F1/E3b E0596；E3 E0594**（E1/E2 报告 E0596/E0594）；保持允 D2 `m:&mut W`/D3 元组/D4 数组/E4 `&mut Vec`/E5 mut v/E6/E7/E8/F3–F5（Rust 0）；保持拒 B1/B2/C2/E11（报告 E0507）；**IR-81 → D242 OPEN [P0]（v52 81/OPEN 8：P0 4=IR-01/02/03/81；P2 4；closed 65；P0 43/39）**；R6+ 根解析；**建议 Lead 在本 P33e 后收口 IR-81 → CLOSED_BY_REVIEW [P0]（不代签，不自行关闭）**；**array X3/X4 仍拒（保守 FP；Rust 0；→B9-R6+）**；Vec X3/X4 非 FP；S7/Z3/Z4 保持；IR-78/IR-79/IR-80 保持 CLOSED；测试 8 允+6 拒；borrow 134/1866；R-12 11/11；B8/B9 全量探针重扫未完成（不作 0 diff 声明；R5 gate 1866/1866 含 borrow 134）；范围 l-hir+borrow；回填 docs-only；CI `51969817624` success 4/4；门 791.0s/1866+QEMU 8/8；evidence 1870/1866/6/1864。
> - **状态**：**v52：81 发现；CLOSED_BY_REVIEW 64；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 4：IR-01/02/03/81；P2 4：IR-28/29/35/38；P1 0）；closed 65；P0 43/39 闭**；IR-78/IR-79/IR-80 CLOSED；IR-81 OPEN（候选确认；建议收口）；**B9 5/40**；B8 归档 29/40（P32 归档终稿 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R6 WIP；R7–R10 待；不预判 v53；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R5**）；C+5=A；D193–D242 仅记录；教程 v0.3.2（254,082/`6f814e0a`）；verify task-91/93（B8 R29 完成 f1df908c；B9-R1 完成 680605c7；B9 R2–R10 待）；verify task-89（repair zip；不属 P33）；docs task-96 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **待办**：Lead 收口 IR-81（→CLOSED_BY_REVIEW [P0]/v53 按实际；不预判）→ 本报告补记；B9-R6–R10 到齐/收口后加入 P33 批次复核（每轮临时构建/探针/Rust/回归/R-12/门/CI/回填/范围；新 P0 候选先报 Lead、不自行关闭）；IR-81 R6+ 根解析（R6 WIP）；array X3/X4→B9-R6+；R6+ WIP/锁不碰；verify/docs 对齐；P33 终稿待 R1–R10。

## 1. B9-R5 独立复核

| 用例 | B9-R4 | B9-R5 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|
| D1 `s:&W; s.r.bump(1)`；E1 `rr:&mut &W; rr.r.bump(1)`；E3b `vr:&Vec<W>; vr[0].r.bump(1)`；F6 `fn f(s:&W)`；F1 `fn f(v:Vec<W>)` | **允（FN）** | **拒** | E0596（D1/F6/F1/E3b） | **IR-81：B9-R5 保守收口** |
| E2/E3 `&mut &W; sr.r.a=9` | **允（FN）** | **拒** | E0594（E3 实测） | **IR-81** |
| D2 `m:&mut W`；D3 元组；D4 数组；E4 `&mut Vec`；E5 mut v；E6/E7/E8；F3/F4/F5 | 允 | 允 | 0 | 保持允 |
| B1 `s:&W; s.r.a=9`；B2；C2；E11 | 拒 | 拒 | E0594/E0596/（报告 E0507） | 保持拒 |
| **array X3/X4** | 拒 | 拒（**保守 FP**） | 0 | **→B9-R6+** |
| Vec X3/X4；S7；Z3/Z4；IR-80 保持 | — | 保持 | — | — |
| R-12 | 11/11 | **11/11** | — | — |
- 探针：R5 gate 14 探针 R4→R5：`shared_struct_receiver`、`mutmut_shared_receiver`、`shared_vec_receiver`、`immut_vec_param_method`、`shared_param_method`、`mutmut_shared_assign` 0→1（6 项）；array/tuple/mut-ref/mut-vec 等 8 项保持；`%TEMP%\b9r5-probe`：D1/E1/E2/E3/E3b/F1/F6 0→1；D5–D8 1→1；D2–D4/D9/E4–E8/E11/F2–F5 保持；R-12 11/11。
- 门/CI/回填/范围：门尝试1 791.0s/1866/0/6/146+QEMU 8/8；CI `51969817624` success 4/4（API 核验）；回填 `33bed442` docs-only；borrow 134；测试 1866（8 允+6 拒 `shared_ref_mut_field_method_fp_closed`）；范围 l-hir/src/check.rs+borrow；无其它 crates/C+4/C+3/C+2；IR-81 登记 D242 `d76822aa`。
- 边界/诚实：R5 保守收口 D1/E1/E3b/F1/F6/E2/E3；`&mut &W` 内层 `&W` 屏障、`&Vec` 屏障、不可写 Vec 下标方法纳入；`&mut W`/owned/数组/元组/`&mut Vec` 经 `&mut` 字段保持允；array X3/X4 仍 FP（→R6+）；R5 无其它新 P0/IR；**全量 B8/B9 gate 探针重扫未完成（不作 0 diff 声明；R5 gate 1866/1866 含 borrow 134；verify 补全）**；R4 报告 B3/B6 行已由 D241 更正（R3 已允）。

## 2. 判定 / 状态 / 待办

- **B9-R5 复核通过**；**IR-81 候选确认（P0；D242 OPEN；R5 保守收口；R6+ 根解析）**；建议 Lead 收口 IR-81→CLOSED_BY_REVIEW [P0]（据 D227/D230/D239 先例；本报告不代签）；array X3/X4 保守 FP→B9-R6+；R6 WIP；R7–R10 待；v52；不预判 v53。
- **v52**：**81 发现；CLOSED_BY_REVIEW 64；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 4：IR-01/02/03/81；P2 4：IR-28/29/35/38；P1 0）**；closed 65；P0 43/39 闭；P1 12；P2 26（17/2/3/4）；B9 5/40；B8 归档 29/40；B7 归档 29/40；R6 WIP；R7–R10 待。
- **C+4/D193–D242/verify/docs/repair**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R5）；C+5=A；C+3/C+2 不动；D193–D242 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`；不审旧 346,974）；verify task-91/93（B8 R29 完成 f1df908c；B9-R1 完成 680605c7；B9 R2–R10 待）；verify task-89（repair 便携 zip；GAP-35 OPEN；不属 P33）；docs task-96 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **待办**：Lead 收口 IR-81（本报告后补记）；B9-R6–R10 到齐/收口 → P33 批次复核；IR-81 R6+ 根解析；array X3/X4 保守 FP→B9-R6+；新 P0 候选逐项（先报 Lead、不自行关闭）；R6+ WIP/锁不碰；verify/docs 对齐；P33 终稿待 R1–R10。

## 2A. 补记（2026-12-27 00:0x；D243 收口）

- **Lead 已收口 IR-81（D243 `9e0658da`/补记 `c3daa658`）**：**IR-81 → CLOSED_BY_REVIEW [P0]**（B9-R5 `8275f102`/回填 `33bed442` 保守收口；verify `33b3cd11`；independent P33e `a9aada7b`；D1/E1/E3b/F6/F1/E2/E3 改拒；array X3/X4 FP→B9-R6+）。
- **v53 更新**：81 发现；**CLOSED_BY_REVIEW 65**；CWL 1；FIXED 4；PARTIAL 4；**OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；**closed 66；P0 43/40 闭**；IR-78/IR-79/IR-80/IR-81 CLOSED；B9-R5 收口 5/40；B9-R6 WIP；R7–R40 待；不预判 v54；不发布/P0 不 waiver/L2；全量 B8/B9 重扫边界（0 diff=verify；不归 independent）已记 D243 补；**独立 P33e 结论不变；IR-81 关闭与记录一致；R6–R10 待批。**

## 3. 签署与限制

- 本意见为独立评审 L2 只读复核（P33e；task-92）：B9-R5 复核**通过**；IR-81 候选确认（D242 OPEN [P0]；R5 保守收口；建议 Lead 收口→CLOSED_BY_REVIEW）；array X3/X4 保守 FP→B9-R6+；v52 81/OPEN 8（P0 4：IR-01/02/03/81；P2 4；closed 65；P0 43/39）；B9 5/40；B8 归档 29/40；B7 归档 29/40；R6 WIP；R7–R10 待；不预判 v53；C+4 冻结/D178；C+5=A；D193–D242 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-91/93/task-89 不代签；docs WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38/81。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；B9 R6+ WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
