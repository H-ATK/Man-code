# 独立评审 P35i：B9-R29 复核——**保守部分收口通过（IR-83 [P0] 仍 OPEN；不关闭）**；**`vec_get` 值聚合共享标量读链（P35g FP）收口**；可变/整体/传参/绑定保持拒；**保守 FP：字段后 Index、可变借用/写、闭包整根 env、返回引用 GAP**→R30+；无新残留 FN；R29 未 clean/verify R28–R29 待；B9 29/40；R30 WIP；v56（不预判 v57）（2026-12-27 12:5x–13:3x；D293–D311）

> 角色：独立评审 AI `independent-review`（task-106；P35 = B9 R21–R30；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9-R29 `9f29ef6b`/回填 `7cad988a`（门尝试1 928.6s/1891/0/6/146+QEMU 8/8 PASS；CI `9f29ef6b` run `52059086531` attempt1 windows-latest DAP 偶发→attempt2 success 4/4；后续 `f1c06c70` run `52060732333` success 4/4；borrow 159；测试 1891；B9 29/40；R30 WIP）；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；按 D293 同族残留/FP 直接写 IR-83/台账、不新开 IR、不关闭；不预判 v57；不碰 WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P35i；IR-83 保持 OPEN）**：
> - **B9-R29 保守部分收口通过**：`9f29ef6b`（`l-borrow/src/check.rs`：`vec_get_reads_only` 只读链分析 + B7-R17 内部临时源放行；`lanc/tests/borrow_soundness.rs`；测试 1891；borrow 159）：**P35g FP 修复**——`let z: i64 = vec_get(vv,0).inner.r.a`（含推断/直接 `.r.a`/`Vec<Wn>`）、`print("@{vec_get(vv,0).inner.r.a}")`、`+1`、共享标量引用 `&vec_get(...).inner.r.a`、标量实参/return/if 条件/两次读/tuple/读后 remove·push R28 拒→R29 允（Rust 允）；**保持拒**：绑定整体/字段、`take_wn(vec_get(...).inner)`、`take_w2(vec_get(...))`、`vec_get(...).inner.r.bump(1)`、`&mut *vec_get(...)`、写标量 `vec_get(...).inner.r.a = 9`、无使用绑定、复制 `&mut`、format 整体（Rust E0507/保守）；`Vec<i64>` vec_get、`vec_remove`/`vec_pop` 聚合、`&mut *vec_get` 重借用、`vv[0].inner.r.a`/`vs[0].arr[0]...` 直接索引读允；R28 gate 10/R27 11/R26 20/R25 20/R24 12/R23 13/R22 10/R21 13/R20 19/R19 12 探针 0 diff；R29 gate 10=5 允+5 拒；b9r29-probe 16（6 变化）；P35g FP 探针 3 例 1→0（`vec_get(vv,0).inner.r.a` 读/格式化/字段读）；我的 37 例探针与 Rust 对照一致；borrow 159/159；R-12 11/11；门 928.6s/1891；CI attempt2 `52059086531` 4/4 + `f1c06c70` `52060732333` 4/4（attempt1 windows DAP 偶发保留；`1a26b2d8` windows `boot.rs:272` QEMU 偶发经 D311 note；均非 R29 代码回归）。
> - **无新残留 FN（P35i 探测）**：R29 修复未发现新增 FN；读链只放宽标量只读；绑定/传参/可变/写/无使用/索引/整体保持拒；Rust 对照一致。
> - **保守 FP/边界（→R30+）**：`vec_get(vs,0).arr[0].inner.r.a`（字段后 Index 读）R28/R29 拒 vs Rust 允（报告 ack；R30+ 或记录边界）；`vec_get(...).inner.r.bump(1)`/`&mut *vec_get(...)`/写标量 `vec_get(...).inner.r.a = 9` 拒 vs Rust 允（Man 复制 `&mut` 进临时后可变借用/写保守；报告 ack；R30+）；闭包整根 env（目标+兄弟+arg-move 后读）；`return t.0`/`return w` 返回引用 GAP；Vec-of-agg 嵌套 `Vec<Vec<W2>>`/`HashMapGet`/`VecExtend` 其余路径、复杂/循环重初始化、闭包 env 其余按报告 §4。
> - **状态**：**v56 保持**：83 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；**OPEN 8（P0 4：IR-01/02/03/83；P2 4：IR-28/29/35/38；P1 0）**；closed 67；P0 45/41 闭；**B9 29/40**（R1–R29）；R29 待 clean 复核；verify R28/R29 待；R30 WIP；R31–R40 待；B8 归档 29/40；B7 归档 29/40；不预判 v57；C+4 冻结/D178；C+5=A；D193–D311 仅记录；教程 v0.3.2；verify task-100/101（R28/R29 待）；docs task-105/108 完成/task-109；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；task-106 in_progress。

## 1. 复核证据（R29）

| 项 | 结果 |
|---|---|
| 范围 | `9f29ef6b`：`check.rs`（`vec_get_reads_only` 只读链 + B7-R17 内部临时源放行）+ `borrow_soundness.rs`（新 `aggregate_vec_get_read_through_r29` 5 允+5 拒）；测试 1891；borrow 159；回填 `7cad988a` |
| 门/CI/回填 | 门尝试1 `12:50:53–13:06:25`（928.6s；1891/0/6/146+QEMU 8/8；contract-all warn=2；HEAD `9f29ef6b`）PASS；CI `9f29ef6b` run `52059086531` attempt1 windows DAP 偶发→attempt2 success 4/4；`f1c06c70` run `52060732333` success 4/4；`1a26b2d8` windows `boot.rs:272` QEMU 偶发（D311 note）；回填 `7cad988a` |
| 测试/borrow | 1891；borrow 159/159（我复跑 36.73s）；`checks` 406；R-12 11/11（我复跑）；evidence 报告称 1895/6/1889/1891 |
| 探针 | R28 gate 10/R27 11/R26 20/R25 20/R24 12/R23 13/R22 10/R21 13/R20 19/R19 12 0 diff；R29 gate 10=5+5；b9r29-probe 16（6 变化）；P35g FP 3 例 1→0；我的 37 例与 Rust 对照一致 |
| Rust 对照 | `vv[0].inner.r.a` 读/格式/共享引用/实参/return/if/tuple/读后 remove 允；整体/字段/`take_wn` E0507；`v[0].inner.r.bump`/`&mut *v[0].inner.r`/写标量/字段后 Index 读允（Man 保守拒）；`&mut *vec_get` 重借 Man/Rust 允 |

## 2. 行为明细（P35i）

- **收口（R28→R29）**：P35g FP——`vec_get` 值聚合共享标量读链（字段/格式化/`+1`/共享标量引用/标量实参/return/if/tuple/两次读/读后 remove·push/`Vec<Wn>` 字段读）；`vec_get` 绑定整体/字段/传参/可变/写标量/无使用/整体 format 保持拒；`Vec<&mut i64>` 重借用/标量/CB 保持允。
- **保守 FP/边界**：字段后 Index 读；`vec_get` 可变借用/写；闭包整根 env（目标+兄弟+arg-move）；返回引用 GAP；Vec-of-agg/`HashMapGet`/`VecExtend`/复杂重初始化/闭包 env 其余 ack。
- **CI 记录**：`9f29ef6b` attempt1 windows DAP 偶发（保留）→attempt2 4/4；`f1c06c70` 4/4；`1a26b2d8` windows boot.rs:272 QEMU flake（D311 note）；不伪造通过。

## 3. 判定 / 状态 / 待办

- **B9-R29 保守部分收口通过**；**IR-83 保持 OPEN [P0]（不关闭；不新开 IR）**；`vec_get` 只读链收口；无新 FN；FP（字段后 Index/可变/写/闭包整根 env/返回引用 GAP/ack）→R30+；R29 待 clean 复核；verify R28/R29 待；R30 WIP 未碰。
- v56：83 发现；OPEN 8（P0 4：IR-01/02/03/83；P2 4；P1 0）；closed 67；P0 45/41；B9 29/40；R29 待 clean 复核；R30 WIP；B8 归档 29/40；B7 归档 29/40；不预判 v57；C+4 冻结/D178；C+5=A；D193–D311 仅记录；教程 v0.3.2；verify task-100/101（R28/R29 待）；docs task-105/108 完成/task-109；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；task-106 in_progress。
- **待办**：verify R28/R29 到齐后交叉；R30 收口后 P35j（最后轮：闭包整根 env、字段后 Index、`vec_get` 可变/写、返回引用 GAP、Vec-of-agg/HashMapGet、门/CI/回填、R-12/回归）；**P35 终稿（10/10）在 R30+verify R30 后**；不预判 v57；WIP/锁不碰。

## 3A. 补记（2026-12-27 13:4x；verify R28–R29 批次；D313）

- **verify R29（同批 `verify-b9-r28-r29-*`；`16839a90`）**：**24 探针 × R28/R29 = 48/48**；Rust 24=5 拒+19 允；**`vec_get` 共享标量读链收口 5 例**（字段读/格式读/`+1`/共享标量引用/`Vec<Wn>` 字段读；R28 拒→R29 允；Rust 允）；保持拒 4（绑定整体/绑定 Wn/传参/无使用；E0507；format 读已移出字段 E0382）；**保守 FP（→R30+）**：`vec_get` 可变 bump（Man 拒/Rust 允）、**字段后 Index 读 `vec_get(vw,0).arr[0].inner.r.a`（Man 拒/Rust 允）**、闭包目标/兄弟读（Man 拒/Rust 允）；合法保持 10；**回归 R28 25 探针 1 diff（vec_get 字段读 FP 修复）/R27 28 1 diff（同）/R26..R1+B8+B7 全 0 diff**；R-12 11/11；borrow 159/159；`real_bench` 33.85s；**无新残留 FN**（P35i 一致）；**R29 clean 由 Lead 记（D313）**；R30 WIP 未碰。
- **一致**：verify R29 与 P35i 一致；字段后 Index FP 由 R30 收口（P35j）；闭包整根 env/可变/写/返回引用 GAP/Vec-of-agg 等 → R30+ / R31+。

## 4. 签署与限制

- 本意见为独立评审 L2 只读复核（P35i；task-106）：B9-R29 保守部分收口通过；**IR-83 保持 OPEN [P0]**；`vec_get` 只读链收口；无新 FN；FP/ack→R30+；R29 待 clean 复核/verify R28–R29 待；v56 83/OPEN 8；B9 29/40；R30 WIP；不预判 v57；C+4 冻结/D178；C+5=A；D193–D311 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-100/101/task-89 不代签；docs task-105/108 完成/task-109；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/83/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 经本机已存凭据只读查询、未打印令牌）；R30 WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
