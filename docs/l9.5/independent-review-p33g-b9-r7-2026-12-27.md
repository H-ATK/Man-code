# 独立评审 P33g：B9-R7 单元复核——**B9-R7 通过（array X3/X4 FP 收口；无新 IR；RB4 动态下标仍 FP→B9-R8+）**；Vec X3/X4 仍拒；B9 7/40；R8 WIP；v55（不预判 v56）（2026-12-27 00:2x–00:4x；D234–D247）

> 角色：独立评审 AI `independent-review`（task-92；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9 R1–R40；**B9-R7 `91b62647`/回填 `4f240ea0`**（门 786.4s/1868/0/6/146+QEMU 8/8；CI `51975097287` success 4/4；borrow 136；B9 7/40；**R8 WIP**）；P33 = B9 R1–R10（task-92）；R1–R6 已复核；R7 本单元；R8–R10 待；不预判 v56；不碰 B9-R8+ WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P33g；不代签/不发布/P0 不 waiver/L2）**：
> - **B9-R7 复核通过（array X3/X4 FP 收口；无新 P0/IR）**：`91b62647`（`crates/l-mir/src/lower.rs`+borrow；`elem_args_same` 仅数组接收者：`place_parts`/`post_index_fields`/`first_index_base_is_array`/`arg_same_element`；`&mut` 目标同根同索引数且字段后缀首字段非空且 ≠ 接收者首字段）；**array X3 `a[0].r.bump(a[0].r.b+1)`、X4 `a[0].r.add_mut(&mut *a[0].s)`、AR4/AR5/AR9/AR10/AR16 R6 拒（FP）→R7 允**（11 gate 探针 1→0；Rust 0）；**保持拒：X1 `a[0].r.bump(p.b)`、X2 `q.b`、X5 `add_mut(&mut p)`、X6 `&mut q`、X7 `p.a`；AR3 `&mut *a[0].r`、AR15 `&mut *a[1].r`（E0499）；RB1 移动 `&mut`；RB2 `&a[0]`；AR17 整元素 `&mut`；Vec X3/X4（E0502/E0499；D231 非 FP）**；**动态下标 RB4 `a[i].r.b` 仍保守拒（Rust 允；FP→B9-R8+）**；array Z3/Z4、零实参、结构体接收者、`a[0].r.a=9`/`a[0].r.bump(1)` 保持允；测试 7 允+6 拒；borrow 136/1868；R-12 11/11；R7 gate 17 探针（11 变化）+`%TEMP%` AR/RB/K/X+Rust；范围 l-mir/lower.rs+borrow；回填 docs-only；CI `51975097287` success 4/4；门 786.4s/1868+QEMU 8/8；evidence 1872/1868/6/1866。
> - **状态**：**v55 保持：82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 67；P0 44/41 闭**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED；**B9 7/40**；B8 归档 29/40（P32 归档终稿 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R8 WIP；R9–R10 待；不预判 v56；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R7**）；C+5=A；D193–D247 仅记录；教程 v0.3.2（254,082/`6f814e0a`）；verify task-91/93（B8 R29 完成 f1df908c；B9-R1 完成 680605c7；B9 R2–R10 待）；verify task-89（repair zip；不属 P33）；docs task-96/97 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **待办**：B9-R8–R10 到齐/收口后加入 P33 批次复核（每轮临时构建/探针/Rust/回归/R-12/门/CI/回填/范围；新 P0 候选先报 Lead、不自行关闭）；**array X3/X4 已收口；RB4 动态下标 FP→B9-R8+**；R8+ WIP/锁不碰；verify/docs 对齐；P33 终稿待 R1–R10。

## 1. B9-R7 独立复核

| 用例 | B9-R6 | B9-R7 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|
| X3 `a[0].r.bump(a[0].r.b+1)`；X4 `a[0].r.add_mut(&mut *a[0].s)`；AR4/AR5/AR9/AR10/AR16 | 拒（FP） | **允** | 0 | **array X3/X4 收口** |
| X1/X2/X5/X6/X7（外部根 p/q） | 拒 | 拒 | E0503/E0499 | 保持 |
| AR3 `&mut *a[0].r`；AR15 `&mut *a[1].r`；RB1 移动 `&mut` | 拒 | 拒 | E0499 | 保持 |
| RB2 `&a[0]`；AR17 整元素 `&mut` | 拒 | 拒 | E0502/E0308（报告 E0596） | 保持 |
| Vec X3/X4 | 拒 | 拒 | E0502/E0499 | 保持（D231 非 FP） |
| **RB4 动态下标 `a[i].r.b`** | 拒 | 拒（**FP**） | 0 | **→B9-R8+** |
| array Z3/Z4；零实参；`a[0].r.a=9`；`a[0].r.bump(1)` | 允 | 允 | 0 | 保持 |
| R-12 | 11/11 | **11/11** | — | — |
- 探针：R7 gate 17 探针 R6→R7：array X3/X4/AR4/AR5/AR9/AR10/AR16 等 11 项 1→0；X1/X2/X5/X6/X7、AR3/AR15、Vec X3/X4 等 6 项 1→1；`%TEMP%\b9r7-probe`：AR1/AR2/AR4/AR5/AR9/AR10/AR16/K5/RB5/X3/X4 1→0；AR3/AR6/AR6b/AR7/AR7b/AR8/AR11–AR15/AR17/Vec X3/X4/RB1/RB2/RB4/X3b/X4b 保持；R-12 11/11。
- 门/CI/回填/范围：门尝试1 786.4s/1868/0/6/146+QEMU 8/8；CI `51975097287` success 4/4（API 核验）；回填 `4f240ea0` docs-only；borrow 136；测试 1868（7 允+6 拒 `array_elem_same_element_args_allowed`；4 处旧 FP 拒绝改允）；范围 **`l-mir/src/lower.rs`+borrow**；无其它 crates/C+4/C+3/C+2；无新 IR。
- 边界/诚实：array X3/X4 及同类允；X1/X2/X5/X6/X7、同字段 `&mut`（AR3/AR15，E0499）、RB1/RB2、AR17、Vec X3/X4 保持拒；**RB4 动态下标仍 FP（Rust 允；→R8+）**；调用实参/块/不同索引个数保守拒（FP 边界）；`&mut` 仅按字段后缀判（rustc `a[_]` 模型）；R7 无新 P0/IR；**全量 B8/B9 gate 探针重扫未完成（不作 0 diff 声明；R7 gate 1868/1868 含 borrow 136）**；B7 66 诊断变化（D245/D246 verify；分类不变）保持记录。

## 2. 判定 / 状态 / 待办

- **B9-R7 复核通过**；array X3/X4 FP 收口；RB4 动态下标 FP→B9-R8+；Vec X3/X4 仍拒；R8 WIP；R9–R10 待；v55；不预判 v56。
- **v55**：**82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 67；P0 44/41 闭；P1 12；P2 26（17/2/3/4）；B9 7/40；B8 归档 29/40；B7 归档 29/40；R8 WIP；R9–R10 待。
- **C+4/D193–D247/verify/docs/repair**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R7）；C+5=A；C+3/C+2 不动；D193–D247 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`；不审旧 346,974）；verify task-91/93（B8 R29 完成 f1df908c；B9-R1 完成 680605c7；B9 R2–R10 待）；verify task-89（repair 便携 zip；GAP-35 OPEN；不属 P33）；docs task-96/97 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **待办**：B9-R8–R10 到齐/收口 → P33 批次复核；RB4 动态下标 FP→B9-R8+；新 P0 候选逐项（先报 Lead、不自行关闭）；R8+ WIP/锁不碰；verify/docs 对齐；P33 终稿待 R1–R10。

## 3. 签署与限制

- 本意见为独立评审 L2 只读复核（P33g；task-92）：B9-R7 复核**通过**；array X3/X4 FP 收口；无新 P0/IR；RB4 动态下标 FP→B9-R8+；Vec X3/X4 仍拒；v55 82/OPEN 7（P0 3；P2 4；closed 67；P0 44/41）；B9 7/40；B8 归档 29/40；B7 归档 29/40；R8 WIP；R9–R10 待；不预判 v56；C+4 冻结/D178；C+5=A；D193–D247 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-91/93/task-89 不代签；docs WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；B9 R8+ WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
