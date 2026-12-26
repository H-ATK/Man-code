# 独立评审 P34j：B9-R20 单元复核——**B9-R20 通过（深层兄弟字段探针库：仅测试/无代码改动；17 允+2 拒；深层读/自读/跨元素/跨数组/w×arr 与写兄弟区矩阵锁定；写同叶/跨元素同叶仍拒 E0506；无新 FP/无新 FN/无新 IR）**；B9 20/40；R21 WIP；v55（不预判 v56）（2026-12-27 07:5x–08:0x；D234–D280）

> 角色：独立评审 AI `independent-review`（task-99；P34 = B9 R11–R20；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9 R1–R40；**B9-R20 `76c4cb33`/回填 `ee41d1e5`**（AGENTS hash fix `0d66d3e2`；门尝试1 814.9s/1882/0/6/146+QEMU 8/8 PASSED；CI `52026559901` success 4/4 attempt1；borrow 150；测试 1882；B9 20/40；**R21 WIP**）；R20 本单元；**R21–R40 待**；不预判 v56；不碰 WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P34j；不代签/不发布/P0 不 waiver/L2）**：
> - **B9-R20 复核通过（P34 末轮矩阵锁定；无代码改动；无新 FP/无新 FN/无新 IR）**：`76c4cb33`（**范围仅 `crates/lanc/tests/borrow_soundness.rs` +85 行测试；无代码改动**）：新增 `nested_sibling_probe_bank_r20`（**17 允 + 2 拒**）：深层读/自读/跨元素/跨数组/`w×arr`（`arr[0].inner.r.bump(arr[0].inner.r.b)` 自读、`arr[0].inner.r.bump(arr[1].inner.r.b)` 跨元素同叶读、`w.inner.r.bump(arr[0].inner.s.b)`、`w.inner.r.add_mut(&mut *arr[0].inner.s)`、`arr[0].inner.r.bump(arr2[1].inner.s.b)`、`add_mut(&mut *arr2[1].inner.s)`、`arr[0].r.add_mut(&mut *arr[1].inner.r)`、`arr[0].inner.r.add_mut(&mut *arr[1].r)`、`w.r.add_mut(&mut *w.inner.r)`、`w.inner.r.add_mut(&mut *w.r)`）允；**写兄弟区**（`x=&mut *arr[0].inner.r` 活跃时 `arr[0].inner.s.a=5`、`arr[0].r.a=5`、`arr[1].inner.s.a=5`、`arr2[0].inner.s.a=5`、`w.inner.s.a=5`；`arr[0].inner.s.a=5; arr[0].inner.r.bump(1)`；`arr[0].inner.r.a=5; arr[0].inner.s.bump(1)`）允；**写同叶/跨元素同叶拒**（`x=&mut *arr[0].inner.r` 活跃时写 `arr[0].inner.r.a`、`arr[1].inner.r.a`；Rust E0506 对齐）；**R20 19 探针 17 允+2 拒**；**R19→R20 行为 0 diff**（R19 12 探针 0/12 diff；R20 与 R19 同二进制行为；R20 探针与 Rust 一致）；R-12 11/11；范围仅测试；回填 docs-only；CI `52026559901` success 4/4 attempt1；门 814.9s/1882+QEMU 8/8；evidence 1886/1882/6/1880。
> - **状态**：**v55 保持：82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 67；P0 44/41 闭**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED；**B9 20/40**（P34 R11–R20 全 20 轮收口；R1–R20）；R21 WIP；R22–R40 待；B8 归档 29/40（P32 归档 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；不预判 v56；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R20**）；C+5=A；D193–D280 仅记录；教程 v0.3.2（254,082/`6f814e0a`）；verify task-100/101（R16–R19 已核 `3bb9b12a`；**R20 verify 待**）；docs task-105；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **待办**：verify R20 到齐后交叉；**P34 终稿（10/10）待 R20 verify 后出**（D272/D280）；R21–R40 待；R20 WIP 已收口；R21 WIP/锁不碰。

## 1. B9-R20 独立复核

| 用例组 | Man R20 | Rust 1.100.1 | 判定 |
|---|---|---|---|
| 深层读/自读/跨元素/跨数组/`w×arr`（10 例） | 允 | 允 | 矩阵锁定 |
| 写兄弟区（5 例 + 写后自读/兄弟读 2 例） | 允 | 允 | 矩阵锁定 |
| 写同叶/跨元素同叶（2 例） | 拒 | E0506 | 矩阵锁定 |
| R19→R20 行为（R19 12 探针） | 0 diff | — | 仅测试/无行为变化 |
| R-12 | 11/11 | — | — |
- 探针：R20 gate 19 探针 `b9r20_*`（17 允+2 拒；如 `write_sibling_allowed`、`write_same_leaf_rejected`、`write_other_elem_same_leaf_rejected`、`self_deep_read_allowed`、`cross_elem_deep_read_allowed`、`w_cross_deep_mut_allowed`、`arr2_cross_mut_allowed`、`w_r_vs_inner_r_allowed` 等）；R19/R20 在 R19 12 探针上 0 diff；R20 探针与 Rust 对照（17 允/2 E0506）一致；R-12 11/11。
- 门/CI/回填/范围：门尝试1 814.9s/1882/0/6/146+QEMU 8/8 PASSED；CI `52026559901` success 4/4 attempt1（API 核验）；回填 `ee41d1e5` docs-only（9 文件；0 crates）；fix `76c4cb33` **crates 仅 `crates/lanc/tests/borrow_soundness.rs`（+85 行测试；无代码改动）**；borrow 150；测试 1882；无新 IR。
- **R20 停顿记录**：05:53:43–07:41 R20 曾停顿（D271/D278/D279：无 fix/报告/回填/门产物；lock 05:51:37 无进程）；恢复后收口；本评审不重开 verify R16–R19；R21 WIP 未碰；**verify R20 待**（P34 终稿待 R20 verify）。
- 边界/诚实：**测试/矩阵锁定轮，无代码改动**；17 允+2 拒与 Rust 一致；写同叶/跨元素同叶拒（Rust E0506）；无新 FP/FN/IR；R7–R19 全部保持；**全量 B8/B9 gate 探针重扫未完成（不作 0 diff 声明；R19→R20 0 diff 仅在 R19 12 探针范围；0 diff=verify；verify R20 待）**；B7 66 诊断变化（D245/D246；分类不变）保持记录；R17 过宽更正（D274）保持。

## 2. 判定 / 状态 / 待办

- **B9-R20 复核通过**；测试/矩阵锁定；无新 FP/FN/IR；P34 R11–R20 全 20 轮收口（B9 20/40）；R21 WIP；v55；不预判 v56。
- **v55**：**82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 67；P0 44/41 闭；P1 12；P2 26（17/2/3/4）；B9 20/40；B8 归档 29/40；B7 归档 29/40；R21 WIP。
- **C+4/D193–D280/verify/docs/repair**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R20）；C+5=A；C+3/C+2 不动；D193–D280 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`；不审旧 346,974）；verify task-100/101（R16–R19 已核；R20 待）；docs task-105；verify task-89（repair 便携 zip；GAP-35 OPEN；不属 P34）；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **待办**：verify R20；**P34 终稿（10/10）**（R20 verify 到齐后；含 R11–R20 逐轮、verify R11–R20、R17 更正、R20 停顿记录）；R21–R40 待；R21 WIP/锁不碰；P34 终稿前不写 10/10（D272）。

## 3. 签署与限制

- 本意见为独立评审 L2 只读复核（P34j；task-99）：B9-R20 复核**通过**；测试/矩阵锁定（无代码改动）；17 允+2 拒；无新 FP/FN/IR；v55 82/OPEN 7（P0 3；P2 4；closed 67；P0 44/41）；B9 20/40；P34 R11–R20 全 20 轮收口；B8 归档 29/40；B7 归档 29/40；R21 WIP；不预判 v56；C+4 冻结/D178；C+5=A；D193–D280 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-100/101/task-89 不代签；docs task-105；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38；P34 终稿待 R20 verify。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；R21 WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
