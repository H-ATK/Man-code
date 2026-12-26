# 独立评审 P33a：B9-R1 单元复核——**B9-R1 通过（重借用局部跨根祖先事实 FP；无新 IR；S7 嵌套重借用/array X3/X4 残留→B9-R2+）**；B9 1/40；R2 WIP；v49 不变（不预判 v50）（2026-12-26 22:0x；D234/D235）

> 角色：独立评审 AI `independent-review`（task-92；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：D234/D235 用户 21:1x/21:55 重启 40 轮——**B8 归档 29/40（R30–R40 未跑）**；**B9 R1–R40 从第一轮开始**（B9-R1 `f2b1c0c0`/回填 `ed41b771`；门 943.3s/1862/0/6/146+QEMU 8/8；CI `51953235872` success 4/4；borrow 130；**B9-R2 WIP**）；P33 = B9 R1–R10（task-92）；先 R1；R2+ 到齐/收口后按批；不预判 v50；不碰 B9-R2+ WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P33a；不代签/不发布/P0 不 waiver/L2）**：
> - **B9-R1 复核通过**：`f2b1c0c0`（重借用局部跨根祖先事实 FP；R29 边界；**无新 P0/IR**）；**S4 `r.b+q.b`、S5 `f(r.b,q.b)`、S6 `(r.b,q.b)` B8-R29 拒→B9-R1 允**（3 探针；Rust S4/S5/S6 = 0）；T1 `...; w.s.b`/T2 `...; w.r.a`/T4/T5 后 `w.s.b`/T3 `q.b+r.b` 保持拒（Rust E0503）；S1/S2/S3/S8/S9 保持允；**S7 嵌套重借用 `r=&mut *w.r; r2=&mut *r; r2.b+p.b` 仍拒（Rust 0；FP；→B9-R2+）**；**array X3/X4 仍拒（保守 FP；Rust 允；→B9-R2+）**；Vec X3/X4 非 FP（D231）；Z3/Z4 已允（R28）；测试 5 允+5 拒；borrow 130/1862；R-12 11/11；B8 R1–R29 gate 探针 0 diff；B7 255 探针 0 diff；范围仅 check.rs+borrow；回填 docs-only；CI `51953235872` success 4/4；门 943.3s/1862+QEMU 8/8；evidence 1866/1862/6/1860。
> - **无新 IR/残留**：S7 嵌套重借用（Rust 允、Man 拒；FP；→B9-R2+）；array X3/X4（Rust 允、Man 拒；FP；→B9-R2+）；B9-R1 无其它新 P0；IR-78/IR-79 保持 CLOSED；**v49 保持：79 发现；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 64；P0 41/38 闭**；**B9 1/40**；**B8 归档 29/40（R30–R40 未跑）**；B7 归档 29/40；**P32 归档终稿 `91d2d834`（R22–R29；R30–R31 未跑；R29 verify 待补；task-90 完成）**；R2 WIP；不预判 v50；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1**）；C+5=A；D193–D235 仅记录；教程 v0.3.2（254,082/`6f814e0a`）；verify task-91/93（B8 R29 待补；B9 R1–R10 待）；verify task-89（repair zip；不属 P33）；docs task-94 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **待办**：B9-R2–R10 到齐/收口后加入 P33 批次复核（每轮临时构建/探针/Rust/回归/R-12/门/CI/回填/范围；新 P0 候选先报 Lead、不自行关闭；通过且 Lead 登记后按实际关闭/v50+；不预判）；S7 嵌套重借用、array X3/X4→B9-R2+；R2+ WIP/锁不碰；verify/docs 对齐；P33 终稿待 R1–R10。

## 1. B9-R1 独立复核

| 用例 | B8-R29 | B9-R1 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|
| S4 `r=&mut *w.r; r.b+q.b`；S5 `f(r.b,q.b)`；S6 `(r.b,q.b)` | 拒（FP） | **允** | 0 | B9-R1 修 |
| T1 `...; w.s.b`；T2 `...; w.r.a`；T4/T5 后 `w.s.b`；T3 `q.b+r.b` | 拒 | 拒 | E0503 | 保持 |
| S1/S2/S3/S8/S9（含数组重借用 S8/S9） | 允 | 允 | 0 | 保持 |
| **S7 嵌套重借用 `r2=&mut *r; r2.b+p.b`** | 拒 | 拒（**FP**） | 0 | **→B9-R2+** |
| array X3/X4 | 拒 | 拒（**保守 FP**） | 0 | **→B9-R2+** |
| Vec X3/X4 | 拒 | 拒（**非 FP**） | E0502/E0499 | 保持（D231） |
| Z3/Z4 | 允 | 允 | 0 | 保持（R28） |
| R-12 | 11/11 | **11/11** | — | — |
- 探针：B9-R1 gate 10 探针 B8-R29→B9-R1：`reborrow_other_root_bin/call/tuple_allowed` 1→0；T1–T5 1→1；S8/S9 `array_reborrow_*_allowed` 0→0；B8 R1–R29 gate 探针 0 diff；B7 255 探针 0 diff；R-12 11/11。
- 门/CI/回填/范围：门尝试1 943.3s/1862/0/6/146+QEMU 8/8；CI `51953235872` success 4/4（API 核验）；回填 `ed41b771` docs-only；borrow 130；测试 1862（5+5 `reborrow_local_other_root_ancestor_allowed`）；范围仅 check.rs+borrow；无其它 crates/C+4/C+3/C+2。
- 边界：B9-R1 仅改「祖先不再用时剥离其全部根事实」；S4/S5/S6 允；T1/T2/T4/T5 仍拒（w 后续用）；T3 根在前仍拒；S7 嵌套重借用仍 FP→B9-R2+；array X3/X4 仍 FP→B9-R2+；IR-78/IR-79 保持 CLOSED；Z3/Z4/Vec X3/X4 保持。

## 2. 判定 / 状态 / 待办

- **B9-R1 复核通过**（FP 修复；无新 P0/IR）；S7/array X3/X4 保守 FP→B9-R2+；R2 未审/未触碰；R3–R10 待；v49 不变；不预判 v50；P32 归档终稿 `91d2d834`（task-90 完成）。
- **v49**：**79 发现；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 64；P0 41/38 闭；P1 12；P2 26（17/2/3/4）；B9 1/40；B8 归档 29/40；B7 归档 29/40；R2 WIP；R3–R10 待。
- **C+4/D193–D235/verify/docs/repair**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1）；C+5=A；C+3/C+2 不动；D193–D235 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`；不审旧 346,974）；verify task-91/93（B8 R29 待补；B9 R1–R10 待）；verify task-89（repair 便携 zip；GAP-35 OPEN；不属 P33）；docs task-94 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **待办**：B9-R2–R10 到齐/收口 → P33 批次复核；S7/array X3/X4 保守 FP→B9-R2+；新 P0 候选逐项（先报 Lead、不自行关闭；通过且 Lead 登记后按实际关闭/v50+；不预判）；R2+ WIP/锁不碰；verify/docs 对齐；P33 终稿待 R1–R10。

## 2A. 补记（2026-12-26 22:0x；verify 对齐）

- **verify `680605c7`（P33/B9-R1；P33a 对齐；R2–R10 待）**：B9-R1 22 探针×R29/B9-R1=44/44；S4/S5/S6 R29 拒→B9-R1 允；S1/S2/S3/S8/S9 允；T1–T5 拒（Rust E0503）；**S7 嵌套重借用 + array X3/X4 拒（FP→B9-R2+；Rust 允）**；Vec X3/X4 非 FP（Rust E0502/E0499）；Rust 22=8 拒+14 允；R28/R29/R27 探针、B8 171、B7 175 全 0 diff；B9-R1 无新 IR；B9 1/40；B8 归档 29/40；B9-R2 WIP 未碰；R2–R10 待；v49 79/OPEN 7；不预判 v50。**独立 P33a 结论不变；R2–R10 待批。**
- **P32 归档 verify**：verify `f1df908c`（P32 终稿归档；B8 R22–R29；R30–R31 未跑；task-91 完成）——R29 36/36；Q7 已允确认（P32g 更正）；P32 最终范围 R22–R29 已独立 verify；R30–R31 未运行/未验证；task-90 完成。

## 3. 签署与限制

- 本意见为独立评审 L2 只读复核（P33a；task-92）：B9-R1 复核**通过**；无新 P0/IR；S7 嵌套重借用、array X3/X4 保守 FP→B9-R2+；v49 不变；不预判 v50；B9 1/40；B8 归档 29/40；B7 归档 29/40；P32 归档 `91d2d834`（task-90 完成）；C+4 冻结/D178；C+5=A；D193–D235 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-91/93/task-89 不代签；docs WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；B9 R2+ WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
