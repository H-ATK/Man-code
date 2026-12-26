# 独立评审 P34i：B9-R19 单元复核——**B9-R19 通过（下标后嵌套兄弟字段 `&mut`：`sa.arr[0].inner.r` 与 `sa.arr[0].inner.s`、`sa.arr[0].inner.r` 与 `sa.arr[1].inner.s` 等放行；同叶/跨索引同叶/借根仍拒；B7-R3 容器整体借用保持；本轮未发现新 FP；无新 IR）**；B9 19/40；R20 WIP；v55（不预判 v56）（2026-12-27 05:3x–05:5x；D234–D269）

> 角色：独立评审 AI `independent-review`（task-99；P34 = B9 R11–R20；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9 R1–R40；**B9-R19 `3686ad55`/回填 `838578dc`**（门尝试1 789.4s/1881/0/6/146+QEMU 8/8 PASSED；CI `52012068123` success 4/4 attempt1；borrow 149；B9 19/40；**R20 WIP**）；R19 本单元；R20 待；不预判 v56；不碰 WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P34i；不代签/不发布/P0 不 waiver/L2）**：
> - **B9-R19 复核通过（下标后嵌套兄弟字段 `&mut` FP 收口；无新 P0/IR）**：`3686ad55`（`crates/l-mir/src/lower.rs`+borrow；`arg_same_element` 的 `rfield: Option<&str>`→`recv_post: &[String]`（接收者完整下标后字段序列 `post_index_fields(recv)`）；RefMut 同元素分支 `post=post_index_fields(target)` 逐段比较：首个不同字段→不同兄弟叶字段放行（同元素跨下标不同叶字段亦放行）；序列相等/一方前缀→拒）：**R18 拒（FP）→R19 允**：`sa.arr[0].inner.r.add_mut(&mut *sa.arr[0].inner.s)` 与反向、`sa.arr[0].inner.r.add_mut(&mut *sa.arr[1].inner.s)`（3 gate 探针 1→0；Rust 0）；**保持允**：`sa.arr[0].inner.r.add_mut(&mut *sa.arr[0].r)`（外层）、`sa.arr[0].r.add_mut(&mut *sa.arr[1].s)`/`&mut *sa.arr[0].s`、读 `inner.r.bump(inner.s.b)`；**保持拒**：`sa.arr[0].inner.r.add_mut(&mut *sa.arr[0].inner.r)`（E0499 同叶）、`&mut *sa.arr[1].inner.r`（E0499 跨索引同叶）、`sa.arr[0].inner.r.bump(p.b)`（E0503）、`add_mut(&mut p)`（E0499）、`sa.arr[0].r.add_mut(&mut *sa.arr[1].r)`（E0499 跨索引同字段）、R14–R18 全部拒；B7-R3 容器整体借用/替换保持；**本轮未发现新 FP**；无新 FN/IR；测试 7 允+5 拒；borrow 149/1881；R-12 11/11；R19 gate 12 探针（3 变化）+`%TEMP%` b9r19-probe+Rust（Rust 对照初版 `p` 未被借→`bump(p.b)`/`add_mut(&mut p)` 为 0；补 `o=W(&mut p,&mut q)` 后 E0503/E0499，与拒一致）；范围 **`l-mir/src/lower.rs`+borrow**；回填 docs-only；CI `52012068123` success 4/4 attempt1；门 789.4s/1881+QEMU 8/8；evidence 1885/1881/6/1879。
> - **状态**：**v55 保持：82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 67；P0 44/41 闭**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED；**B9 19/40**；B8 归档 29/40（P32 归档 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R20 WIP；不预判 v56；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R19**）；C+5=A；D193–D269 仅记录；教程 v0.3.2（254,082/`6f814e0a`）；verify task-100/101（R19 verify 待）；docs task-102/103/104；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **待办**：verify R19 到齐后交叉；R20 随批复核（构建/探针/Rust/回归/R-12/门/CI/回填/范围；新 P0 候选先报 Lead、不自行关闭）；**R20 到齐/verify 后 P34 终稿**。

## 1. B9-R19 独立复核

| 用例 | B9-R18 | B9-R19 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|
| `sa.arr[0].inner.r.add_mut(&mut *sa.arr[0].inner.s)`/反向；`sa.arr[0].inner.r.add_mut(&mut *sa.arr[1].inner.s)` | 拒（FP） | **允** | 0 | **下标后嵌套兄弟字段放行** |
| `sa.arr[0].inner.r.add_mut(&mut *sa.arr[0].r)`；`sa.arr[0].r.add_mut(&mut *sa.arr[1].s)`/`&mut *sa.arr[0].s`；读 `inner.r.bump(inner.s.b)` | 允 | 保持允 | 0 | 保持 |
| `inner.r→inner.r`（E0499 同叶）；`arr[0].inner.r→arr[1].inner.r`（E0499）；`bump(p.b)`（E0503）；`add_mut(&mut p)`（E0499）；`arr[0].r→arr[1].r`（E0499）；R14–R18 全部拒；B7-R3 容器借用 | 拒 | 保持拒 | E0499/E0503 | 保持 |
| R-12 | 11/11 | **11/11** | — | — |
- 探针：R19 gate 12 探针 R18→R19：`cross_index_inner_mut_allowed`、`inner_mut_allowed`、`inner_mut_rev_allowed` 1→0（3）；`borrowed_root`、`cross_index_same_field`、`cross_index_same_inner`、`inner_same_mut`、`root_mut` 1→1；`cross_index_diff_field`、`inner_mut_outer`、`inner_read`、`same_index_diff_field` 0→0；`%TEMP%\b9r19-probe`：A19_cross_index_inner_mut/A19_inner_mut/A19_inner_mut_rev 1→0；A19_inner_mut_outer_r/A19_inner_read 0→0；R19 拒项（borrowed_p/root_p_mut/cross_index_root_arg/inner_same_mut/cross_index_same_inner/cross_index_same_field_mut/same_index_self_mut）1→1；R19 允项（cross_index_diff_field_mut/read/rev、same_index_diff_field_mut）0→0；R-12 11/11。
- **探针更正（我方）**：Rust 对照初版未先借出 `p`，`sa.arr[0].inner.r.bump(p.b)`/`add_mut(&mut p)` 为 0（`p` 未被任何地方借）；补 `let mut o=W{r:&mut p,s:&mut q}` 后分别 E0503/E0499，与「保持拒」一致（初版不是 R19 证据）。
- 门/CI/回填/范围：门尝试1 789.4s/1881/0/6/146+QEMU 8/8 PASSED；CI `52012068123` success 4/4 attempt1（API 核验）；回填 `838578dc` docs-only；borrow 149；测试 1881；范围 **`l-mir/src/lower.rs`+borrow**；无其它 crates/C+4/C+3/C+2；无新 IR。
- 边界/诚实：同元素/跨下标不同叶字段放行；同叶/跨索引同叶/一方前缀/借根/根 `&mut` 保持拒（Rust E0499/E0503 对齐）；B7-R3 容器整体借用保持；本轮未发现新 FP；无新 FN/无新 IR；**全量 B8/B9 gate 探针重扫未完成（不作 0 diff 声明；R19 gate 1881/1881 含 borrow 149；verify 待）**；B7 66 诊断变化（D245/D246；分类不变）保持记录。

## 2. 判定 / 状态 / 待办

- **B9-R19 复核通过**；下标后嵌套兄弟字段 `&mut` FP 收口；本轮未发现新 FP；R20 WIP；v55；不预判 v56。
- **v55**：**82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 67；P0 44/41 闭；P1 12；P2 26（17/2/3/4）；B9 19/40；B8 归档 29/40；B7 归档 29/40；R20 WIP。
- **C+4/D193–D269/verify/docs/repair**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R19）；C+5=A；C+3/C+2 不动；D193–D269 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`；不审旧 346,974）；verify task-100/101（R19 verify 待）；docs task-102/103/104；verify task-89（repair 便携 zip；GAP-35 OPEN；不属 P34）；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **待办**：verify R19；R20 到齐/收口 → P34 批次复核；新 P0 候选逐项（先报 Lead、不自行关闭）；R20 WIP/锁不碰；**P34 终稿待 R20**。

## 3. 签署与限制

- 本意见为独立评审 L2 只读复核（P34i；task-99）：B9-R19 复核**通过**；下标后嵌套兄弟字段 `&mut` FP 收口；本轮未发现新 FP；无新 P0/IR；v55 82/OPEN 7（P0 3；P2 4；closed 67；P0 44/41）；B9 19/40；B8 归档 29/40；B7 归档 29/40；R20 WIP；不预判 v56；C+4 冻结/D178；C+5=A；D193–D269 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-100/101/task-89 不代签；docs WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；B9 R20 WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
