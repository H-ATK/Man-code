# 独立评审 P35j：B9-R30 复核（**P35 最后一轮**）——**保守部分收口通过（IR-83 [P0] 仍 OPEN；不关闭）**；**`vec_get` 只读链 Index 读（P35i FP）收口**；绑定/传参/可变/写/整体保持拒；**保守 FP：`vec_get` 可变·写、闭包整根 env、`vec_extend` 值传递、返回引用 GAP**→R31+/P36；无新残留 FN；**R30 未 clean（门已完；§6/CI/回填待；CI 代码已有绿 run）**；verify R30 待；B9 29/40；R31 未起；v56（不预判 v57）（2026-12-27 13:4x–14:1x；D293–D313）

> 角色：独立评审 AI `independent-review`（task-106；P35 = B9 R21–R30；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9-R30 `2a3996de` WIP 提交（13:41:39；P35 最后一轮；门已完 13:56:40；**主线路 §6 仍 ⏳ 至 14:16**；CI `0d5d9356` run `52065047575` success 4/4、`89376923` run `52065010855` success 4/4 均含 R30 代码；`2a3996de` run `52064220697` attempt2 in_progress；`7e0dbbee` run `52064918161` failure；R30 未 clean；verify R30 待；R31 未起）；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；按 D293 同族残留/FP 直接写 IR-83/台账、不新开 IR、不关闭；不预判 v57；不碰 WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P35j；IR-83 保持 OPEN；P35 第 10/10 轮）**：
> - **B9-R30 保守部分收口通过**：`2a3996de`（`l-borrow/src/check.rs`：`vec_get_reads_only` 的 `scalar_read` 允许 Index；`safe` 边/`field_copy_def` 允许 `Field | Index`；`lanc/tests/borrow_soundness.rs`；测试 1892；borrow 160）：**P35i/R29 §4 FP 修复**——`vec_get(vv,0).arr[0].inner.r.a` 读/格式化/`+1` R29 拒→R30 允（含 `arr[1]`、动态下标 `arr[i]`、直接 `.r.a`、共享标量引用、标量实参、return、两次读、读后 remove）；`vec_get(vv,0).ix[1]`、`w.inner.r.a` 保持允（Rust 允）；**保持拒**：`let w: W2 = vec_get(vv,0).arr[0]`、`let s: SA2 = vec_get(vv,0)`、`let h: Wn = vec_get(vv,0).w.inner`、`take_w2(vec_get(..).arr[0])`、`take_wn(vec_get(..).arr[0].inner)`、`take_sa2(vec_get(..))`、`vec_get(..).arr[0].inner.r.bump(1)`、`&mut *vec_get(..)`、写 `vec_get(..).arr[0].inner.r.a = 9`、写 `ix[1]`、无使用绑定、`arr`/`ix` 整体、format 整体、复制 `&mut`、读后再整体绑定（Rust E0507/拒一致；写=Man E-NOT-A-PLACE 保守）；R29 gate 10/R28 10/R27 11/R26 20/R25 20/R24 12/R23 13/R22 10/R21 13/R20 19/R19 12 探针 0 diff；R30 gate 10=5 允+5 拒；b9r30-probe 8（2 变化）；P35i FP 探针 1→0（`vec_get(vs,0).arr[0].inner.r.a` 读）；我的 30 例探针与 Rust 对照一致；borrow 160/160；R-12 11/11。
> - **无新残留 FN（P35j 探测）**：R30 放宽仅 Index 只读链；绑定/传参/可变/写/无使用/整体保持拒；Rust 对照一致。
> - **保守 FP/边界（→R31+/P36）**：`vec_get(...).arr[0].inner.r.bump(1)`/`&mut *vec_get(...)`/写 `vec_get(...).arr[0].inner.r.a = 9` 拒 vs Rust 允（Man 复制 `&mut` 进临时后可变/写保守；报告 ack）；闭包整根 env（目标+兄弟+arg-move 后读）；`vec_extend(v1,v2)` 值传递保守拒（Rust `extend` 移动允）；`return t.0`/`return w` 返回引用 GAP；Vec-of-agg 嵌套 `Vec<Vec<W2>>`/`HashMapGet`/`VecExtend` 其余路径；复杂/循环重初始化；闭包 env 其余；`HashMapInsert`/`HashMapGetOrInsert` 字段来源仍未独立验证。
> - **CI/回填（截至 14:16）**：门已完（13:56:40；主线路 §6 ⏳；不写未证实数字）；**CI 实查（只读凭据）**：`0d5d9356` run `52065047575` **success 4/4**、`89376923` run `52065010855` **success 4/4**（均含 R30 代码）；`16839a90` run `52064862945` success 4/4；`2a3996de` run `52064220697` attempt2 仍 in_progress（attempt1 失败保留）；`7e0dbbee` run `52064918161` failure（未逐项查；不写通过）；**R30 未 clean**；回填待；verify R30 待；R31 未起。
> - **状态**：**v56 保持**：83 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；**OPEN 8（P0 4：IR-01/02/03/83；P2 4：IR-28/29/35/38；P1 0）**；closed 67；P0 45/41 闭；**B9 29/40**（R30 WIP）；R30 未 clean；verify R30 待；R31 未起；B8 归档 29/40；B7 归档 29/40；不预判 v57；C+4 冻结/D178；C+5=A；D193–D313 仅记录；教程 v0.3.2；verify task-100/101（R30 待）；docs task-105/108 完成/task-109；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；task-106 in_progress。
> - **P35 终稿**：待 R30 收口/回填 + verify R30 + Lead 记 clean 后出（P35 = R21–R30 10/10；本 P35j 为 R30 单轮复核，非终稿）。

## 1. 复核证据（R30；截至 14:16）

| 项 | 结果 |
|---|---|
| 范围 | `2a3996de`：`check.rs`（`vec_get_reads_only` scalar_read 允许 Index；safe 边 Field\|Index）+ `borrow_soundness.rs`（新 `aggregate_vec_get_index_read_through_r30` 5 允+5 拒）；测试 1892；borrow 160；报告 §6 门/CI/回填 ⏳；R31 未起 |
| 门/CI/回填 | 门进程 13:42–13:56:40 已结束（§6 未回填，不写数字）；CI 实查：`0d5d9356` run `52065047575` success 4/4、`89376923` run `52065010855` success 4/4（含 R30 代码）；`2a3996de` run `52064220697` attempt2 in_progress；`7e0dbbee` run `52064918161` failure；**R30 未 clean/回填待** |
| 测试/borrow | 1892（报告 §5）；borrow 160/160；`checks` 406；R-12 11/11（我复跑）；evidence 报告称 1896/6/1890/1892 |
| 探针 | R29 gate 10/R28 10/R27 11/R26 20/R25 20/R24 12/R23 13/R22 10/R21 13/R20 19/R19 12 0 diff；R30 gate 10=5+5；b9r30-probe 8（2 变化）；P35i FP 探针 1→0；我的 30 例与 Rust 一致 |
| Rust 对照 | `vv[0].arr[0].inner.r.a` 读/格式化/共享引用/实参/return/动态下标/读后 remove 允；绑定元素/整体/传参 E0507；`bump`/写标量/读后写允（Man 保守拒/直索引写允一致）；`elem_then_whole_bind` E0507 |

## 2. 行为明细（P35j）

- **收口（R29→R30）**：`vec_get(vv,0)` 只读链 Index——`arr[0].inner.r.a` 读/格式化/`+1`/共享引用/标量实参/return/第二元素/直接 `.r.a`/动态下标/两次读/读后 remove；`ix[1]`/`w.inner.r.a`；绑定元素/整体/字段聚合、传参、可变 bump、`&mut *vec_get`、写 `vec_get` 元素/标量数组、无使用、`arr` 整体、format 整体、复制 `&mut`、读后整体绑定保持拒；`vv[0].arr[0].inner.r.a` 直接索引读/写后读允。
- **保守 FP/边界**：`vec_get` 可变/写；闭包整根 env；`vec_extend` 值传递；返回引用 GAP；Vec-of-agg/`HashMapGet`/`VecExtend`/复杂重初始化/闭包 env 其余；HashMap 字段来源未验证。
- **CI 记录**：`0d5d9356`/`89376923` 4/4；`2a3996de` attempt2 进行中；`7e0dbbee` failure 保留；R30 未 clean；不伪造通过。

## 3. 判定 / 状态 / 待办

- **B9-R30 保守部分收口通过（P35 第 10/10 轮代码层）**；**IR-83 保持 OPEN [P0]（不关闭；不新开 IR）**；`vec_get` 只读链 Index 读收口；无新 FN；FP/ack（可变/写、闭包整根 env、`vec_extend` 值传递、返回引用 GAP、Vec-of-agg/HashMapGet/复杂重初始化）→R31+/P36；**R30 未 clean**（CI/回填/verify R30 待）；R31 未起。
- v56：83 发现；OPEN 8（P0 4：IR-01/02/03/83；P2 4；P1 0）；closed 67；P0 45/41；B9 29/40；R30 未 clean；R31 未起；B8 归档 29/40；B7 归档 29/40；不预判 v57；C+4 冻结/D178；C+5=A；D193–D313 仅记录；教程 v0.3.2；verify task-100/101（R30 待）；docs task-105/108 完成/task-109；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；task-106 in_progress。
- **待办**：R30 回填/verify R30 到齐后 2A；**P35 终稿（10/10）**（R30+verify R30+Lead 记 clean 后；汇总 P35a–P35j + verify R21–R30 + IR-83 状态 + 残留清单）；R31–R40 → P36（按 D293 批次）；不预判 v57；WIP/锁不碰。

## 3A. 补记（2026-12-27 14:2x；R30 §6 / 回填 / D314）

- **R30 门/CI/回填（D314；R30 §6）**：**门尝试1 `13:41:51–13:58:02`（967.2s；1892 passed/0 failed/6 ignored/146 行；QEMU 8/8；contract-all warn=2；HEAD `2a3996de`）PASS**；**CI `2a3996de` run `52064220697` attempt1 failure（仅 windows-latest DAP 时序偶发；linux-full/ubuntu/arm 绿）→ attempt2 success 4/4**；后续 `0d5d9356` run `52065047575` 4/4、`89376923` run `52065010855` 4/4 亦含 R30 代码；回填 **`2b6f35ea`**；`2b6f35ea`→`aca2be32`（AGENTS/HANDOFF/manifest hash fix）；**B9 30/40**；**P35=B9 R21–R30 完成（终稿待）**；R31–R40 属 P36（14:22 未起）；verify R30 待；**R30 clean 待 Lead 复核/记**；不伪造通过。
- **P35j 结论不变**：R30 代码层保守部分复核通过（`vec_get` 只读链 Index 读收口；绑定/传参/可变/写/整体保持拒；无新 FN；FP/ack→R31+/P36）；**P35j 为 R30 单轮复核；P35 终稿（10/10）待 verify R30 + Lead 记 clean 后出**。
- **状态**：v56 保持 83/OPEN 8（P0 4：IR-01/02/03/83；P2 4；P1 0）；closed 67；P0 45/41；B9 30/40；R30 待 clean；verify R30 待；R31 未起；不预判 v57；C+4 冻结/D178；C+5=A；D193–D314；教程 v0.3.2；verify task-100/101（R30 待）；docs task-105/108 完成/task-109；R20 HOLD；无发布/P0 不 waiver/L2；task-106 in_progress。

## 3B. 补记（2026-12-27 14:3x；verify R30；`ba776101`）

- **verify R30（task-107；`verify-b9-r30-2026-12-27.*`；`ba776101`）**：**23 探针 × R29/R30 = 46/46**；Rust 23=5 拒+18 允；**P35i FP 修复 3 例**（`vec_get(vv,0).arr[0].inner.r.a` 字段读/格式读/`+1`；R29 拒→R30 允；Rust 允）；**合法保持 11**（`ix[1]`、`.w.inner.r.a`、共享标量引用、标量 `vec_get`、format 正常、标量 `vec_extend`、闭包正常读、`vec_remove` 聚合、`Vec<&mut i64>` 重借用、C 目标、`take_wn(sa.w.inner)`、sort_heap 代理）；**保持拒 5**（绑定元素聚合/整体/绑定 Wn/传参元素/传参 `w`；E0507）；**保守 FP（→R31+）**：`vec_get` 可变 bump（Man 拒/Rust 允）、闭包目标/兄弟读（Man 拒/Rust 允）；**写探针 ad-hoc**：`vec_get(vv,0).arr[0].inner.r.a = 9` Man **E-NOT-A-PLACE**（R29/R30 同）/Rust 允——结构性地点规则（非 FN/非普通 FP；已从矩阵剔除并记录；→R31+ ack）；回归 R29 24 探针 1 diff 预期（`B9R29_fp_vec_get_index_read` reject→allow）/R28 25/R27 28/R26 30/R25 30/R24 29/R23 28/R22 29/R21 21/R20 19..R1、B8 171、B7 55/54/66 **全 0 diff**；borrow 160/160；R-12 11/11；`real_bench` 20.22s；**verify 已逐轮覆盖 P35 R21–R30 全部 10/10 轮**；无新 P0 族/新 IR；**无新残留 FN**；**P35j 代码层通过**；**R30 未 clean（待 Lead 记）**；R31–R40 属 P36（R31 WIP 未碰）。
- **一致**：verify R30 与 P35j 一致；**P35 终稿（10/10）待 R30 clean（Lead 记）+ verify R30 到齐**（verify 已到齐）；R31–R40 → P36。

## 4. 签署与限制

- 本意见为独立评审 L2 只读复核（P35j；task-106）：B9-R30 保守部分收口通过（P35 第 10/10 轮代码层）；**IR-83 保持 OPEN [P0]**；`vec_get` 只读链 Index 读收口；无新 FN；FP/ack→R31+/P36；R30 未 clean/verify R30 待；v56 83/OPEN 8；B9 29/40；R31 未起；不预判 v57；C+4 冻结/D178；C+5=A；D193–D313 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-100/101/task-89 不代签；docs task-105/108 完成/task-109；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/83/28/29/35/38；**本 P35j 为 R30 单轮复核，非 P35 终稿**（终稿待 R30+verify R30）。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 经本机已存凭据只读查询、未打印令牌）；R31 WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
