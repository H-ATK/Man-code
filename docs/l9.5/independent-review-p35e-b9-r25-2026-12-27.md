# 独立评审 P35e：B9-R25 里程碑复核——**保守部分收口通过（IR-83 [P0] 仍 OPEN；不关闭）**；**R21 4 FP（字段/元组部分移动）修复**；**P35d 容器 API 裸局部移动 + a/b/c 字段路径 CFG 修复**；**P35e 新残留 FN：容器 API 字段/元素来源实参未跟踪（A–E）**；无新 FN；R25 未 clean/verify 待；B9 25/40；R26 WIP；v56（不预判 v57）（2026-12-27 10:2x–10:4x；D293–D294）

> 角色：独立评审 AI `independent-review`（task-106；P35 = B9 R21–R30；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9-R25 `c91b5f27`/回填 `5325e630`（AGENTS fix `2f3bc8f6`；门尝试1 820.3s/1887/0/6/146+QEMU 8/8 PASS；CI `52043234024` success 4/4 attempt1；borrow 155；测试 1887；B9 25/40；R26 WIP）；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；按 D293 同族残留/FP 直接写 IR-83/台账、不新开 IR、不关闭；不预判 v57；不碰 WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P35e；IR-83 保持 OPEN）**：
> - **B9-R25 保守部分收口通过**：`c91b5f27`（`l-borrow/src/check.rs` +338/-145：移除 R21 ② 一律拒；元素来源扩展到具名局部目标；`Deref` 移出拒；`VecPush`/`VecSet`/`VecInsert`/`HashMapInsert`/`HashMapGetOrInsert` 裸局部值聚合移动跟踪；字段/元组移动改 CFG 路径敏感；`lanc/tests/borrow_soundness.rs` +96；fix 14 文件；回填 `5325e630` docs-only；AGENTS fix `2f3bc8f6`）：**R21 4 保守 FP 修复**（`let h: Wn = sa.w.inner`、`let h: W2 = sa.w`、`let h = w2.inner`、`let h = t.0` R24 拒→R25 允；源再用/祖先/根/二次移出拒，Rust E0382 一致）；**P35d a/b/c 字段路径 FP 修复**（分支互斥字段移出/使用、两分支各移一次、字段重初始化后使用 R24 拒→R25 允；branch join/单分支重初始化保持拒；Rust 对照一致）；**容器 API 裸局部移动**（`vec_push`/`vec_set`/`vec_insert` 源再用 R24 允→R25 拒；合法 push/set 允）；**`*r` 移出/元素来源局部目标拒**（Rust E0507/E0508）；R24 gate 12/R23 13/R22 10/R20 19/R19 12 探针 0 diff；R21 gate 13 仅 4 变化（4 FP 修复）；b9r25-probe 20 中 8 变化（6 FP 修复 + `vec_push`/`vec_set` 源再用转拒）；borrow 155/155；R-12 11/11；门 820.3s/1887；CI `52043234024` success 4/4。
> - **无新 FN（P35e 探测字段/元组/重初始化/容器裸局部/deref）**：与 Rust 对照一致（祖先/根/兄弟/二次移出、重初始化祖先/self/双分支、分支互斥/join/单分支、`field_target` W2/Wn、`field→elem`、`vec_insert`/`vec_push` 二次移出、`vec_set` 再用、deref 等）。
> - **P35e 新残留 FN（IR-83 同族；R25 报告未列；R25 仍允；Rust 拒；→R26+）**：**容器 API 字段/元素来源实参未跟踪**——(A) `vec_push(vv, sa.w); …; sa.w…` Man 0 / Rust **E0382**；(B) `vec_push(vv, sa.w.inner)`（`Vec<Wn>`）后 `sa.w.inner` 再用 Man 0 / **E0382**；(C) `vec_push(vv, sa.arr[0])` Man 0 / Rust **E0508**（元素不可移出；源不用也拒；复制 `&mut` 进容器→别名）；(D) `vec_set(vv, 0, sa.w); …; sa.w…` Man 0 / **E0382**；(E) `vec_insert(vv, 0, sa.w); …; sa.w…` Man 0 / **E0382**。根因：容器 API 仅跟踪**裸局部**值聚合；`字段/元素来源`实参未跟踪；R21 ① 不覆盖容器内建调用。源不用时 `vec_push(vv, sa.w)`/`vec_push(vv, sa.w.inner)` 允（Rust 允）✓。
> - **FP（保守；报告已列类）**：R21 ① 实参/聚合字段投影来源仍拒——`take_wn(sa.w.inner)`、`(sa.w.inner, 5)` R25 拒 vs Rust 允（`take_val(sa.arr[0].inner)` Rust E0508=正确拒）；`return t.0`/`return w` 系「函数不能返回引用（v1 无生命周期）」GAP（非本轮 FN）；`VecExtend`/`VecGet`/复杂重初始化等按报告 §4 残留。
> - **状态**：**v56 保持**：83 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；**OPEN 8（P0 4：IR-01/02/03/83；P2 4：IR-28/29/35/38；P1 0）**；closed 67；P0 45/41 闭；**B9 25/40**（R1–R25）；R25 未 clean；verify R25 待；R26 WIP；R27–R40 待；B8 归档 29/40；B7 归档 29/40；不预判 v57；C+4 冻结/D178；C+5=A；D193–D294 仅记录；教程 v0.3.2；verify task-100/101（R25 待）；docs task-105 完成/task-108；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；task-106 in_progress。

## 1. 复核证据（R25）

| 项 | 结果 |
|---|---|
| 范围 | `c91b5f27` 14 文件（`check.rs` +338/-145 重写/扩展、`borrow_soundness.rs` +96、docs/台账/证据/manifest/Gate/设计 17·21）；回填 `5325e630` docs-only；AGENTS fix `2f3bc8f6` |
| 门/CI/回填 | 门尝试1 820.3s/1887/0/6/146+QEMU 8/8 PASSED；CI `52043234024` success 4/4 attempt1；回填 `5325e630`；contract-all warn=2（0 fail） |
| 测试/borrow | 1887（`aggregate_mut_copy_out_of_place_rejected_r21` 8 允+5 拒；新 `aggregate_move_field_partial_and_container_api_r25` 10 允+10 拒）；borrow 155/155；`checks` 406；R-12 11/11；evidence 1891/1887/6/1885 |
| 探针 | R24 12/R23 13/R22 10/R20 19/R19 12 0 diff；R21 13：4 变化=4 FP；b9r25-probe 20：8 变化（6 FP + 2 容器）；P35d 探针 3 变化（a/b/c 修复）；我的字段/元组/容器探针与 Rust 对照一致 |
| Rust 对照 | 部分移动（源再用 E0382；祖先/根/二次/重初始化后限制）；分支互斥/双分支/重初始化（允）；容器 `vec_push`/`vec_set`/`vec_insert` 裸局部再用 E0382；`vec_push` 字段/元素来源 E0382/E0508；`*r` E0507；`take_wn(sa.w.inner)`/`(sa.w.inner,5)` 允；`vec_get` E0507 |

## 2. 行为明细（P35e）

- **收口（R24→R25；Rust 对照一致）**：R21 4 FP；P35d a/b/c；容器裸局部 `vec_push`/`vec_set`/`vec_insert` 源再用；`*r` 移出；元素来源局部目标；字段/元组部分移动目标/兄弟/祖先/重初始化（`sa.w = …` 清 `{w,inner}`；`sa.w.inner = …` 清自身；双分支重初始化；单分支重初始化后使用拒）；`o2.w = sa.w`、`ow.w = sa.w.inner` 允/再用拒；`sw.arr[0] = sa.w.inner` 允/再用拒；`vec_get` 取元素拒（Rust E0507）。
- **新残留 FN（容器字段/元素来源）**：A–E 见结论；源不用合法允许。
- **FP**：`take_wn(sa.w.inner)`、`(sa.w.inner,5)`（R21 ①）；`return t.0`/`return w`（GAP 返回引用）；其余按报告 §4。

## 3. 判定 / 状态 / 待办

- **B9-R25 里程碑复核保守部分通过**；**IR-83 保持 OPEN [P0]（不关闭；不新开 IR）**；R21 4 FP + P35d 容器/字段 FP 收口；**P35e 新残留 A–E（容器字段/元素来源实参）** + R21 ① FP + 返回引用 GAP + 报告 §4 残留 → R26+；R25 未 clean；verify R25 待；R26 WIP 未碰。
- v56：83 发现；OPEN 8（P0 4：IR-01/02/03/83；P2 4；P1 0）；closed 67；P0 45/41；B9 25/40；R25 未 clean；R26 WIP；R27–R40 待；B8 归档 29/40；B7 归档 29/40；不预判 v57；C+4 冻结/D178；C+5=A；D193–D294 仅记录；教程 v0.3.2；verify task-100/101（R25 待）；docs task-105 完成/task-108；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；task-106 in_progress。
- **待办**：verify R25 到齐后交叉；R26 收口后按 D293 批次/里程碑复核（A–E 容器字段/元素来源、R21 ①、VecExtend/VecGet、路径敏感 FN、门/CI/回填、R-12/回归）；P35 终稿；不预判 v57；WIP/锁不碰。

## 4. 签署与限制

- 本意见为独立评审 L2 只读复核（P35e；task-106）：B9-R25 里程碑保守部分收口通过；**IR-83 保持 OPEN [P0]**；R21 4 FP+P35d 容器/字段 FP 收口；**P35e 新残留 A–E（容器字段/元素来源）**；R21 ①/返回引用 GAP/报告 §4 → R26+；无新 FN；R25 未 clean/verify 待；v56 83/OPEN 8；B9 25/40；R26 WIP；不预判 v57；C+4 冻结/D178；C+5=A；D193–D294 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-100/101/task-89 不代签；docs task-105/task-108；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/83/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；R26 WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
