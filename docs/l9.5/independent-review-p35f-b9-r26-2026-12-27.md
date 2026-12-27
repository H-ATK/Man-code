# 独立评审 P35f：B9-R26 复核——**保守部分收口通过（IR-83 [P0] 仍 OPEN；不关闭）**；**P35e A–E 容器字段/元素来源 + R21 ① 实参/聚合字段部分移动 FP 收口**；无新残留 FN；R26 未 clean/verify R25–R26 待；B9 26/40；R27 WIP；v56（不预判 v57）（2026-12-27 10:4x–11:0x；D293–D299）

> 角色：独立评审 AI `independent-review`（task-106；P35 = B9 R21–R30；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9-R26 `58bb550b`/回填 `0dbc5d5b`（AGENTS fix `33d57227`；门尝试1 796.1s/1888/0/6/146+QEMU 8/8 PASS；CI `52045956329` success 4/4 attempt1；borrow 156；测试 1888；B9 26/40；R27 WIP）；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；按 D293 同族残留/FP 直接写 IR-83/台账、不新开 IR、不关闭；不预判 v57；不碰 WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P35f；IR-83 保持 OPEN）**：
> - **B9-R26 保守部分收口通过**：`58bb550b`（`l-borrow/src/check.rs` +119/-36：R21 ① 仅对 `Index`/`Deref` 投影来源拒；字段移动扩展到 `Call{args}`/`Aggregate{fields}`/容器 value 字段链（`field_key_of`/`field_moves_of_value`）；容器元素/解引用来源拒；同语句重复移动拒；`lanc/tests/borrow_soundness.rs` +93；fix 11 文件；回填 `0dbc5d5b`；AGENTS fix `33d57227`）：**P35e A–E 全部收口**（`vec_push/vec_set/vec_insert` 字段来源复用、`Vec<Wn>` 字段复用、容器元素/解引用来源、`vec_push(vv, sa.w)` 后源再用/祖先/子字段写/双移 → 拒；源不用合法 push/set 允）；**R21 ① 实参/聚合字段部分移动 FP 修复**（`take_wn(sa.w.inner)`、`(sa.w.inner,5)`、`O2(sa.w)`、`take_w2(t.0)` R25 拒→R26 允；源再用/祖先/根/同语句重复移出 [`take_two(sa.w,sa.w)`、`(sa.w,sa.w)`、`take_mix`] → 拒）；**元素/解引用进实参/容器保持拒**（`take_w2(sa.arr[0])`、`take_wn(sa.arr[0].inner)`、`O2(sa.arr[0])`、`take_w2(*r)`、`vec_push(vv, sa.arr[0].inner)`、`vec_push(vv, *r)` → Rust E0508/E0507 一致）；R25 gate 20/R24 12/R23 13/R22 10/R21 13/R20 19/R19 12 探针 0 diff；b9r26-probe 14（5 变化）；我的 33 例字段/元组/容器/重初始化/分支探针与 Rust 对照一致；borrow 156/156；R-12 11/11；门 796.1s/1888；CI `52045956329` success 4/4。
> - **无新残留 FN（P35f 探测）**：R26 修复未发现新增 FN；字段/元组部分移动、同语句重复移出、容器字段/元素/解引用来源、重初始化（祖先/子字段/双分支/分支互斥/join）、`O2` 聚合、`t.0` 入容器等均与 Rust E0382/E0508/E0507/允 一致。
> - **残留（ack；→R27+）**：`return t.0`/`return w` 系「函数不能返回引用（v1 无生命周期）」GAP；`VecExtend`/`VecGet`/`HashMapGet` 等未跟踪；复杂/循环重初始化组合；闭包 env 字段捕获（既有闭包规则）；`HashMapInsert`/`HashMapGetOrInsert` 字段来源在 R26 报告称已跟踪（本批未独立构造探针，语法未确认，**如实记录未验证**）。
> - **状态**：**v56 保持**：83 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；**OPEN 8（P0 4：IR-01/02/03/83；P2 4：IR-28/29/35/38；P1 0）**；closed 67；P0 45/41 闭；**B9 26/40**（R1–R26）；R26 未 clean；verify R25/R26 待；R27 WIP；R28–R40 待；B8 归档 29/40；B7 归档 29/40；不预判 v57；C+4 冻结/D178；C+5=A；D193–D299 仅记录；教程 v0.3.2；verify task-100/101（R25/R26 待）；docs task-105 完成/task-108；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；task-106 in_progress。

## 1. 复核证据（R26）

| 项 | 结果 |
|---|---|
| 范围 | `58bb550b` 11 文件（`check.rs` +119/-36、`borrow_soundness.rs` +93、docs/台账/证据/manifest/Gate/设计 17）；回填 `0dbc5d5b` docs-only；AGENTS fix `33d57227` |
| 门/CI/回填 | 门尝试1 796.1s/1888/0/6/146+QEMU 8/8 PASSED；CI `52045956329` success 4/4 attempt1；回填 `0dbc5d5b`；contract-all warn=2（0 fail） |
| 测试/borrow | 1888（新 `aggregate_move_arg_and_aggregate_field_partial_r26` 9 允+12 拒）；borrow 156/156；`checks` 406；R-12 11/11；evidence 1892/1888/6/1886 |
| 探针 | R25 gate 20/R24 12/R23 13/R22 10/R21 13/R20 19/R19 12 0 diff；b9r26-probe 14：5 变化（R21 ① 4 例 + 容器字段 1 例）；我的 P35e A–E 6 例 0→1、R21 ① 2 例 1→0；33 例自定义探针与 Rust 一致 |
| Rust 对照 | 字段/元组部分移动允；源再用/祖先/根/同语句重复 E0382；容器字段/元素来源 E0382/E0508；`*r` E0507；重初始化祖先/双分支/互斥允、单分支/子字段写拒；`O2(sa.w)` 允；`vec_push` 字段/元组来源合法允 |

## 2. 行为明细（P35f）

- **收口（R25→R26；Rust 一致）**：P35e A–E；R21 ① 字段/元组部分移动进实参/聚合字段（`take_wn`、`take_w2`、`(sa.w.inner,5)`、`O2(sa.w)`、`take_w2(t.0)`、局部 `take_wn(w2.inner)`）；同语句重复移动拒；容器字段/元素/解引用来源拒；`vec_push(vv, sa.w)` 后源再用/祖先/子字段写/双移拒；字段重初始化祖先（`sa.w = W2(…)`）后使用允；子字段重初始化（`sa.w.inner = Wn(…)`）拒；`vec_push` 后重初始化再 push 允。
- **保持拒（Rust 一致）**：元素/解引用进实参/容器；`sa.arr[0]` 源再用；`take_w2(sa.arr[0])` 等；同语句重复；`take_sa(sa)` 根用；`*r` 移出。
- **FP/GAP（ack）**：`return t.0`/`return w`（返回引用 GAP）；`VecExtend`/`VecGet`/`HashMapGet`、复杂重初始化、闭包 env 字段；`HashMapInsert`/`HashMapGetOrInsert` 字段来源未独立验证（报告称已跟踪）。

## 3. 判定 / 状态 / 待办

- **B9-R26 保守部分收口通过**；**IR-83 保持 OPEN [P0]（不关闭；不新开 IR）**；P35e A–E + R21 ① 收口；无新 FN；残留 ack → R27+；R26 未 clean；verify R25/R26 待；R27 WIP 未碰。
- v56：83 发现；OPEN 8（P0 4：IR-01/02/03/83；P2 4；P1 0）；closed 67；P0 45/41；B9 26/40；R26 未 clean；R27 WIP；R28–R40 待；B8 归档 29/40；B7 归档 29/40；不预判 v57；C+4 冻结/D178；C+5=A；D193–D299 仅记录；教程 v0.3.2；verify task-100/101（R25/R26 待）；docs task-105 完成/task-108；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；task-106 in_progress。
- **待办**：verify R25/R26 到齐后交叉；R27 收口后 P35g（按 D293 批次/里程碑：剩余 ack、容器/路径 FN、R-12/回归/门/CI/回填）；P35 终稿；不预判 v57；WIP/锁不碰。

## 3A. 补记（2026-12-27 11:0x；verify R25–R26 批次）

- **verify R25–R26 批次（task-107；`verify-b9-r25-r26-2026-12-27.*`；D293 每 2 轮一批）**：
  - **R25**：30 探针 × R24/R25 = **60/60**；Rust 30=12 拒+18 允；R21 4 FP 修复 7 允许探针、容器裸局部 2 例收口；保持拒 11；合法保持 10；回归 R24 3 diff 预期、R23 3、R22 2、R21 4（4 FP）；R20..R1/B8 171/B7 55/54/66 0 diff；R-12 11/11；`real_bench` 通过；R25 未 clean。
  - **R26**：30 探针 × R25/R26 = **60/60**；Rust 30=13 拒+17 允；P35e A–E+元素/解引用容器来源 7 例收口；R21 ① 字段/元组部分移动 6 例收口；保持拒 6；合法保持 11；回归 R25 1 diff 预期（R21 ① 字段 FP 修复）；R24..R1/B8/B7 全 0 diff；R-12 11/11；`real_bench` 通过；R26 未 clean。
  - **残留 ack**：`return t.0`/`return w` 返回引用 GAP；`VecExtend`/`VecGet`/`HashMapGet`；复杂/循环重初始化；闭包 env 字段；`HashMapInsert`/`HashMapGetOrInsert` 字段来源 **verify 亦未独立构造验证（不视为已验证）**；字段跟踪仍为块序/CFG 近似；**无新残留 FN**。
- **P35e/P35f 与 verify 一致**：R25 的 R21 4 FP/容器裸局部/a-b-c、R26 的 A–E/R21 ①/保持拒/合法/无新 FN 均一致；`HashMapInsert`/`HashMapGetOrInsert` 字段来源待 R27+ 验证；R25/R26 未 clean（verify 已到；待 Lead 记）；R27 WIP 未碰。

## 4. 签署与限制

- 本意见为独立评审 L2 只读复核（P35f；task-106）：B9-R26 保守部分收口通过；**IR-83 保持 OPEN [P0]**；P35e A–E + R21 ① 收口；无新残留 FN；ack 残留→R27+；R26 未 clean/verify R25–R26 待；v56 83/OPEN 8；B9 26/40；R27 WIP；不预判 v57；C+4 冻结/D178；C+5=A；D193–D299 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-100/101/task-89 不代签；docs task-105/task-108；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/83/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；R27 WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
