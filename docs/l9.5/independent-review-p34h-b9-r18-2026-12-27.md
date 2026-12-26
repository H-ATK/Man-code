# 独立评审 P34h：B9-R18 单元复核——**B9-R18 通过（嵌套结构兄弟字段：`sa.inner.arr[0].r` 与 `sa.inner.w.r` 读写/`&mut` 放行；同字段/同元素/跨索引/借根仍拒；B7-R3 容器整体借用保持；本轮未发现新 FP；无新 IR）**；B9 18/40；R19 WIP；v55（不预判 v56）（2026-12-27 05:1x–05:3x；D234–D269）

> 角色：独立评审 AI `independent-review`（task-99；P34 = B9 R11–R20；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9 R1–R40；**B9-R18 `a4a37aea`/回填 `ae57ff22`**（门尝试1 800.9s/1880/0/6/146+QEMU 8/8 PASSED；CI `52009625686` success 4/4 attempt1；borrow 148；B9 18/40；**R19 WIP**）；R18 本单元；R19–R20 待；不预判 v56；不碰 WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P34h；不代签/不发布/P0 不 waiver/L2）**：
> - **B9-R18 复核通过（嵌套兄弟字段 FP 收口；无新 P0/IR）**：`a4a37aea`（`crates/l-mir/src/lower.rs`+`l-borrow/src/check.rs`+borrow；`arg_same_element` 的 `recv_first`→`recv_segs: &[String]` 完整接收者段序列；`sibling` 由「首段不同」改为**逐段比较**（首个不同段两侧均为 `f:` 字段且不同 → 兄弟区；一方前缀/首异段非字段对 → 保守非兄弟）；B7-R3 `origin_disjoint` 同样逐段比较）：**R17 拒（FP）→R18 允**：`sa.inner.arr[0].r.bump(sa.inner.w.r.b)`、`sa.inner.w.s.b`、`sa.inner.arr[0].r.add_mut(&mut *sa.inner.w.r)`、反向 `sa.inner.w.r.add_mut(&mut *sa.inner.arr[0].r)`、`sa.inner.arr[0].r.add_mut(&mut *sa.inner.arr2[0].r)`（5 gate 探针 1→0；Rust 0）；**保持允**：`sa.inner.arr[0].r.bump(sa.inner2.w.r.b)`/`add_mut(&mut *sa.inner2.w.r)`（R14）、R14–R17 全部允许；**保持拒**：`sa.inner.arr[0].r.bump(p.b)`（E0503）、同元素 `&mut *sa.inner.arr[0].r`/跨索引 `&mut *sa.inner.arr[1].r`（E0499）、`sa.inner.w.r.bump(p3.b)`（E0503）、`sa.inner.w.r.add_mut(&mut *sa.inner.w.r)`（E0499）、R14–R17 全部拒；B7-R3 容器整体借用/替换保持；**本轮未发现新 FP**；无新 FN/IR；测试 7 允+5 拒；borrow 148/1880；R-12 11/11；R18 gate 12 探针（5 变化）+`%TEMP%` b9r18-probe+Rust；范围 **`l-mir/src/lower.rs`+`l-borrow/src/check.rs`+borrow**；回填 docs-only；CI `52009625686` success 4/4 attempt1；门 800.9s/1880+QEMU 8/8；evidence 1884/1880/6/1878。
> - **状态**：**v55 保持：82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 67；P0 44/41 闭**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED；**B9 18/40**；B8 归档 29/40（P32 归档 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R19 WIP；R20 待；不预判 v56；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R18**）；C+5=A；D193–D269 仅记录；教程 v0.3.2（254,082/`6f814e0a`）；verify task-100/101（R18 verify 待）；docs task-102/103；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **待办**：verify R18 到齐后交叉；R19–R20 随批复核（每轮构建/探针/Rust/回归/R-12/门/CI/回填/范围；新 P0 候选先报 Lead、不自行关闭）；P34 终稿待 R20。

## 1. B9-R18 独立复核

| 用例 | B9-R17 | B9-R18 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|
| `sa.inner.arr[0].r.bump(sa.inner.w.r.b)`/`w.s`；`sa.inner.arr[0].r.add_mut(&mut *sa.inner.w.r)`/反向；`sa.inner.arr[0].r.add_mut(&mut *sa.inner.arr2[0].r)` | 拒（FP） | **允** | 0 | **嵌套兄弟字段放行** |
| `sa.inner.arr[0].r.bump(sa.inner2.w.r.b)`/`add_mut(&mut *sa.inner2.w.r)`；R14–R17 全部允许 | 允 | 保持允 | 0 | 保持 |
| `sa.inner.arr[0].r.bump(p.b)`/`sa.inner.w.r.bump(p3.b)`（E0503）；同元素/跨索引 `&mut`（E0499）；`sa.inner.w.r.add_mut(&mut *sa.inner.w.r)`（E0499）；R14–R17 全部拒；B7-R3 容器借用 | 拒 | 保持拒 | E0499/E0503 | 保持 |
| R-12 | 11/11 | **11/11** | — | — |
- 探针：R18 gate 12 探针 R17→R18：`deep_mut`、`deep_mut_arr2`、`deep_mut_rev`、`deep_read`、`deep_read_s` 1→0（5）；`deep_borrowed`、`deep_other_mut`、`deep_self_mut`、`deep_w_root`、`deep_w_self_mut` 1→1；`inner2_mut`、`inner2_read` 0→0；`%TEMP%\b9r18-probe`：A18_deep_mut/deep_mut_arr2/deep_mut_rev/deep_read/deep_read_s 1→0；A18_inner2_mut/inner2_read 0→0；R18_deep_borrowed/other_mut/self_mut/w_root/w_self_mut 1→1；R-12 11/11。
- **探针更正（我方）**：Rust 对照初版在 `inner` 与 `inner2` 复用同一 `p3` 对，导致全部 E0499（E0499 构造错误，非 R18 证据）；已改为两套独立字段引用后复跑：deep_read/deep_mut/deep_mut_rev/deep_mut_arr2/inner2_mut/inner2_read 0；deep_w_root E0503；deep_self_mut/deep_other_mut/deep_w_self_mut E0499；deep_borrowed（`p3` 被 `inner.w` 借）E0503。
- 门/CI/回填/范围：门尝试1 800.9s/1880/0/6/146+QEMU 8/8 PASSED；CI `52009625686` success 4/4 attempt1（API 核验）；回填 `ae57ff22` docs-only；borrow 148；测试 1880；范围 **`l-mir/src/lower.rs`+`l-borrow/src/check.rs`+borrow**；无其它 crates/C+4/C+3/C+2；无新 IR。
- 边界/诚实：嵌套 `inner.arr` vs `inner.w`（读/`&mut` 双向）、`inner.arr` vs `inner.arr2` 放行；`inner` vs `inner2` 保持允；同字段/同元素/跨索引/借根保持拒（Rust E0499/E0503 对齐）；B7-R3 容器整体借用保持；本轮未发现新 FP；无新 FN/无新 IR；**全量 B8/B9 gate 探针重扫未完成（不作 0 diff 声明；R18 gate 1880/1880 含 borrow 148；verify 待）**；B7 66 诊断变化（D245/D246；分类不变）保持记录；`contract-all warn=2`（R17 报告记；非 R18 代码）保持记录。

## 2. 判定 / 状态 / 待办

- **B9-R18 复核通过**；嵌套结构兄弟字段 FP 收口；本轮未发现新 FP；R19 WIP；v55；不预判 v56。
- **v55**：**82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 67；P0 44/41 闭；P1 12；P2 26（17/2/3/4）；B9 18/40；B8 归档 29/40；B7 归档 29/40；R19 WIP；R20 待。
- **C+4/D193–D269/verify/docs/repair**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R18）；C+5=A；C+3/C+2 不动；D193–D269 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`；不审旧 346,974）；verify task-100/101（R18 verify 待）；docs task-102/103；verify task-89（repair 便携 zip；GAP-35 OPEN；不属 P34）；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **待办**：verify R18；R19–R20 到齐/收口 → P34 批次复核；新 P0 候选逐项（先报 Lead、不自行关闭）；R19+ WIP/锁不碰；P34 终稿待 R20。

## 3. 签署与限制

- 本意见为独立评审 L2 只读复核（P34h；task-99）：B9-R18 复核**通过**；嵌套结构兄弟字段 FP 收口；本轮未发现新 FP；无新 P0/IR；v55 82/OPEN 7（P0 3；P2 4；closed 67；P0 44/41）；B9 18/40；B8 归档 29/40；B7 归档 29/40；R19 WIP；R20 待；不预判 v56；C+4 冻结/D178；C+5=A；D193–D269 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-100/101/task-89 不代签；docs WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；B9 R19+ WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
