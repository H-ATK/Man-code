# 独立评审 P35g：B9-R27 复核——**保守部分收口通过（IR-83 [P0] 仍 OPEN；不关闭）**；**`vec_get` 值聚合元素复制出（E0507）+ Format/Print 字段读取（E0382）收口**；无新 FN；保守 FP（`vec_get(vv,0).inner.r.a` 读被拒）与 ack 残留；R27 未 clean/verify R27 待；B9 27/40；R28 WIP；v56（不预判 v57）（2026-12-27 11:0x–11:2x；D293–D303）

> 角色：独立评审 AI `independent-review`（task-106；P35 = B9 R21–R30；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9-R27 `5037e4ca`/回填 `e91b498e`（门尝试1 895.4s/1889/0/6/146+QEMU 8/8 PASS；CI `52048421279` success 4/4 attempt1；borrow 157；测试 1889；B9 27/40；R28 WIP）；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；按 D293 同族残留/FP 直接写 IR-83/台账、不新开 IR、不关闭；不预判 v57；不碰 WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P35g；IR-83 保持 OPEN）**：
> - **B9-R27 保守部分收口通过**：`5037e4ca`（`l-borrow/src/check.rs`：`VecGet` 值聚合元素拒（`is_agg_val`；不含裸 `&mut`）；`agg_collect_place_paths` 增 `Format`/`Print`/`Kprint`/`FormatInto` 操作数；`lanc/tests/borrow_soundness.rs`；fix 11 文件；回填 `e91b498e`）：**`vec_get` 值聚合元素拒**（`Vec<W2>`/`Vec<Wn>`/`Vec<(W2,i64)>`；使用/忽略/作实参/格式化均 R26 0→R27 1；Rust E0507）；**Format/Print 字段读取跟踪**（`sa.arr[0]=sa.w; print("@{sa.w.inner.r.a}")`、`take_wn(sa.w.inner); print(...)`、`take_w2(sa.w); print(...)`、`vec_push(v2, sa.w); print(...)`、`let h=sa.w; print(...)` 均 R26 0→R27 1；Rust E0382；目标/兄弟/重初始化后/分支互斥/纯调用移出保持允）；**`Vec<&mut i64>` 重借用保持**（`&mut *vec_get` + `&mut *q` 允；R27 预检教训收窄 `is_agg_val` 验证）；`Vec<i64>` vec_get、`vec_remove`/`vec_pop` 聚合、分支互斥字段移出/else 格式化读允；R26 gate 20/R25 20/R24 12/R23 13/R22 10/R21 13/R20 19/R19 12 探针 0 diff；R27 gate 11=6 允+5 拒；b9r27-probe 11（3 变化）；我的 29 例探针与 Rust 对照一致；borrow 157/157；R-12 11/11；门 895.4s/1889；CI `52048421279` success 4/4。
> - **无新残留 FN（P35g 探测）**：R27 修复未发现新增 FN；format/vec_get/分支/重初始化/重借用均与 Rust 对照一致（`take_w2(vec_get(vv,0))` 0→1=FN 修复；`vec_get` Wn/元组/忽略 0→1；`vec_get(vv,0).inner.r.a` 读为保守 FP）。
> - **保守 FP（非新；→R28+）**：`let z: i64 = vec_get(vv,0).inner.r.a`（字段读/格式化读）R26/R27 均拒，Rust 允（`vv[0].inner.r.a` 读；Man 按 `VecGet` 复制整聚合保守拒）——R27 报告「使用/忽略均拒」为有意保守；`return t.0`/`return w` 返回引用 GAP；`VecExtend`/嵌套 `Vec<Vec<W2>>`/`HashMapGet`、复杂/循环重初始化、闭包 env 字段按报告 §4 ack。
> - **备注（探针）**：mainline `b9r27-probe` 的 `A27_vec_get_ref_ok` 用 `vec_push(vv, q)`（`q: &mut i64`）被既有「&mut 按值放进 Vec」规则拒（1），非有效 allow 探针；正确形式 `vec_push(vv, &mut *q)` + `&mut *vec_get(vv,0)` 实测允（R26/R27 0；Rust 0）——R27 重借用保持已独立确认。
> - **状态**：**v56 保持**：83 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；**OPEN 8（P0 4：IR-01/02/03/83；P2 4：IR-28/29/35/38；P1 0）**；closed 67；P0 45/41 闭；**B9 27/40**（R1–R27）；R27 未 clean；verify R27 待；R28 WIP；R29–R40 待；B8 归档 29/40；B7 归档 29/40；不预判 v57；C+4 冻结/D178；C+5=A；D193–D303 仅记录；教程 v0.3.2；verify task-100/101（R27 待）；docs task-105 完成/task-108；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；task-106 in_progress。

## 1. 复核证据（R27）

| 项 | 结果 |
|---|---|
| 范围 | `5037e4ca` 11 文件（`check.rs`：`VecGet` 值聚合拒 + Format/Print/Kprint/FormatInto 路径收集；`borrow_soundness.rs`；docs/台账/证据/manifest/Gate/设计 17）；回填 `e91b498e` docs-only |
| 门/CI/回填 | 门尝试1 895.4s/1889/0/6/146+QEMU 8/8 PASSED；CI `52048421279` success 4/4 attempt1；回填 `e91b498e`；contract-all warn=2（0 fail） |
| 测试/borrow | 1889（新 `aggregate_vec_get_and_format_field_use_r27` 6 允+5 拒）；borrow 157/157；`checks` 406；R-12 11/11；evidence 1893/1889/6/1887 |
| 探针 | R26 gate 20/R25 20/R24 12/R23 13/R22 10/R21 13/R20 19/R19 12 0 diff；R27 gate 11=6 允+5 拒（5 变化 0→1）；b9r27-probe 11：3 变化；我的 29 例：vec_get/format/分支/重初始化/重借用与 Rust 一致 |
| Rust 对照 | `vec_get(vv,0)` 值聚合 E0507；`vec_get(vv,0).inner.r.a` 读允（Man 保守拒）；`vec_remove`/`vec_pop` 允；`Vec<i64>` get 允；`&mut *vv[0]` 重借用允；format 后移出字段 E0382；目标/兄弟/分支互斥/纯调用移出允 |

## 2. 行为明细（P35g）

- **收口（R26→R27；Rust 一致）**：`vec_get` 聚合元素（W2/Wn/元组；使用/忽略/实参/格式化）；Format/Print 字段读取（字段移出/实参移动/容器写入/整 w 移出后；含 `+1` 表达式、分支 join）；`take_w2(vec_get(vv,0))`；目标/兄弟/重初始化后/分支互斥/纯调用移出/正常读保持允；`Vec<&mut i64>` 重借用 + `&mut *q` 允。
- **保守 FP**：`vec_get(vv,0).inner.r.a` 字段读/格式化读拒（Rust 允；R26 已有，R27 有意保守）；返回引用 GAP；VecExtend/嵌套/复杂重初始化/闭包 env（ack）。
- **探针缺陷记录**：`A27_vec_get_ref_ok`（`vec_push(vv, q)`）被既有 `&mut`-入-Vec 规则拒（非 R27 允许探针）；正确重借用形式已独立确认允。

## 3. 判定 / 状态 / 待办

- **B9-R27 保守部分收口通过**；**IR-83 保持 OPEN [P0]（不关闭；不新开 IR）**；vec_get 值聚合元素 + Format 字段读取收口；无新 FN；保守 FP（vec_get 字段读）/返回引用 GAP/报告 §4 ack → R28+；R27 未 clean；verify R27 待；R28 WIP 未碰。
- v56：83 发现；OPEN 8（P0 4：IR-01/02/03/83；P2 4；P1 0）；closed 67；P0 45/41；B9 27/40；R27 未 clean；R28 WIP；R29–R40 待；B8 归档 29/40；B7 归档 29/40；不预判 v57；C+4 冻结/D178；C+5=A；D193–D303 仅记录；教程 v0.3.2；verify task-100/101（R27 待）；docs task-105 完成/task-108；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；task-106 in_progress。
- **待办**：verify R27 到齐后交叉；R28 收口后 P35h（按 D293 批次/里程碑：R27–R28 批次 verify、残留 ack、vec_get 字段读保守 FP、HashMap 字段来源、路径敏感 FN/FP、门/CI/回填、R-12/回归）；P35 终稿；不预判 v57；WIP/锁不碰。

## 3A. 补记（2026-12-27 12:2x；verify R27 批次）

- **verify R27（task-107；`verify-b9-r27-2026-12-27.*`；`da260a35`）**：**28 探针 × R26/R27 = 56/56**；Rust 28=10 拒+18 允；**`vec_get` 值聚合元素收口 4 例**（`Vec<W2>` 忽略/使用、`Vec<Wn>`、`take_w2(vec_get(vv,0))`；R26 允→R27 拒；E0507）；**Format/Print 字段读取收口 2 例**（`sa.arr[0]=sa.w` 后 `print("@{sa.w.inner.r.a}")`、`take_wn(sa.w.inner)` 后 print；R26 允→R27 拒；E0382）；**合法保持 8**（格式读未移动/目标/兄弟、标量 `Vec<i64>` vec_get、`vec_remove`/`vec_pop` 聚合、`Vec<&mut i64>` 重借用、`vec_push(vv,sa.w)` 源不用）；**保守 FP**：`vec_get(vv,0).inner.r.a` 字段读 R26/R27 均拒（Rust 允）→R28+（与 P35g 注一致）；保持拒 4（元素实参、双移、写子字段、`take_two`）；R21–R26 保持 9 例；回归 R26 30/R25 30/R24 29/R23 28/R22 29/R21 21/R20 19/R19 12/R18 13/R17 13/R16 13/R15 22/R14 24/R13 22/R12 20/R11 19/R10..R1、B8 171、B7 55/54/66 **全 0 diff**；R-12 11/11；borrow 157/157；`real_bench` 1 passed 17.99s；P35g A27 探针更正核实（`vec_push(vv,q)` 非有效；正确形式重借 Man/Rust 均允）。
- **一致**：verify R27 与 P35g 一致；R27 未 clean（P35g/Lead）；R28 未 clean（CI linux-full 磁盘满 D306；清盘修复 `2f97fb82`；待 CI success+回填后 verify R28）；R29 未起；不伪造通过。

## 4. 签署与限制

- 本意见为独立评审 L2 只读复核（P35g；task-106）：B9-R27 保守部分收口通过；**IR-83 保持 OPEN [P0]**；vec_get 值聚合 + Format 字段读取收口；无新 FN；保守 FP + ack → R28+；R27 未 clean/verify 待；v56 83/OPEN 8；B9 27/40；R28 WIP；不预判 v57；C+4 冻结/D178；C+5=A；D193–D303 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-100/101/task-89 不代签；docs task-105/task-108；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/83/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；R28 WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
