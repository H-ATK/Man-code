# 独立评审 P32a：B8 R22 单元复核——**R22 通过（FP 修复；无新 IR；残余 C1–C3 候选 R23+）**；P32 继续等 R23–R31；v45 不变（不预判 v46）（2026-12-26 17:5x–18:0x；D219–D222）

> 角色：独立评审 AI `independent-review`（task-90；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：D221 P31 收口（IR-73..77 CLOSED；v45 77/OPEN 7；B8 21/40）；D222 R22 收口（`0b2b508c`/回填 `0cc293a6`；门尝试1 并发 flake→尝试2 1086.1s/1853；CI `51927171521` success；borrow 121；B8 22/40；R23 WIP）；**P32 = B8 R22–R31（10 轮）**；先做 R22；R23–R31 到齐/收口后按批；R32–R40 下一批；不预判 v46；不碰 B8 R23+ WIP/锁。
> **结论（P32a；不代签/不发布/P0 不 waiver/L2）**：
> - **R22 复核通过**：`0b2b508c`（R21 残留 S6 收口 / R11 边界 FP 修复；**不新增 P0/IR**）；R22 探针 R21→R22：**仅 S6/S6d 2 处 FP 修复**（`ref_field_binary_root_rhs_allowed`、`ref_field_binary_other_root_rhs_allowed` 1→0）；S6g/S6h/R1/R2 保持拒；S6b/S6e 及 S7/S8 在 R21 已允（**R22 报告 §3 把 S6/S6d/S6e/S6b 同列“R21 拒→R22 允”过宽；实际仅 S6/S6d 为 R21 FP；S6e/S6b R21 已允；Rust 实测均允；更正记录**）；**残余 C1（调用实参）/C2（Tuple）/C3（Array）仍拒（Rust 允）→ 已知 FP 候选 R23+（不属 R22；R23 WIP 已见 `b8r23_call_args/tuple/array` 探针；未审）**；Rust：S6/S6d/S6b/S6e 0；S6g/S6h/R1 E0503；C1/C2/C3 0（残留 FP）。
> - **独立证据**：R21 基线 + R22 独立构建；R22 8 探针；B8 R1–R21 探针 R21→R22 仅 2 diff（上）；B7 探针 255 R21→R22 **0 diff**；R-12 **11/11**；测试 **4 允+4 拒**（S6/S6d/S6e/S6b 允；S6g/S6h/R1/R2 拒）；borrow 120→**121**；总 1852→**1853**（1857/6/1851/1853）；`checks` 406；bins 129；诊断码 102；范围仅 `check.rs`+`borrow_soundness.rs`；回填 `0cc293a6` docs-only；**CI `51927171521` success 4/4**（独立 API 核验）；门尝试1 并发 flake（`cli doctor` D10 `lanc lsp` 5s 超时；单跑 cli 65/65 绿）→ **尝试2 通过 1086.1s/1853/0/6/146+QEMU 8/8**；无其它 crates/C+4/C+3/C+2。
> - **不关闭/不 v46**：R22 无新 IR；**残余 C1–C3 → R23+**；**R23 WIP（未提交/无报告/未审；锁/WIP 未触碰）**；R24–R31 待；P32 批次未到齐；**v45 保持：77 发现；CLOSED_BY_REVIEW 61；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 62；P0 39/36 闭；P1 12；P2 26（17/2/3/4）**；不预判 v46；B7 归档 29/40；**B8 22/40=55%**；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R22**）；C+5=A；D193–D222 仅记录；设计 26/27 不在本任务；教程 v0.3.2 `76e09be5`/HTML 254,082/`6f814e0a`（不审旧 346,974）；verify task-86 已完成（P31；`8af31022`）；verify task-89（repair 便携 zip D180；`0a999265`/`58256df1`；GAP-35 OPEN；真实 zip/clean VM/编辑器未验；不属 P32）；docs task-84 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **待办**：等 R23–R31 到齐/收口后加入 P32 批次复核（IR 新候选待 Lead 登记；通过且登记后按实际关闭/v46+；不预判）；R22 残余 C1–C3 由 R23+ 处理；B8 R23+ WIP/锁不碰；verify/docs 对齐；C+4 冻结/C+5=A。

## 1. R22 独立复核

| 用例 | R21 | R22 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|
| S6 `w.r.b + p.b` | 拒（FP） | **允** | 0 | R22 修 |
| S6d `w.r.b + q.b` | 拒（FP） | **允** | 0 | R22 修 |
| S6b `w.r.b + w.s.b` | 允 | 允 | 0 | R21 已允（报告行过宽更正） |
| S6e `w.r.b + w.r.b` | 允 | 允 | 0 | R21 已允（报告行过宽更正） |
| S7 `w.r.a + w.r.b`；S8 `w.r.a + w.s.b` | 允 | 允 | 0 | 保持（不在 8 探针内；报告确认） |
| S6g `...; w.s.b`；S6h `...; w.r.a` | 拒 | 拒 | E0503 | 保持 |
| R1 `p.b + w.r.b`；R2 `...; w.s.b` | 拒 | 拒 | E0503 | 保持 |
| **C1 `f(w.r.b,p.b)`；C2 `(w.r.b,p.b)`；C3 `[w.r.b,p.b]`** | 拒 | 拒（**残留 FP**） | **0** | **候选 R23+** |
| R-12 | 11/11 | **11/11** | — | — |
- 探针：R22 8 探针 R21→R22 仅 2 变化；B8 R1–R21 探针 R21→R22 **2 diff**（同上）；B7 255 探针 **0 diff**；无 FN 回归；R22 报告 §3“S6/S6d/S6e/S6b R21 拒”与 R21 探针不符（S6e/S6b R21 已允）——**更正为仅 S6/S6d 为 R21 FP**；R22 报告 S6g/S6h/R1/R2 保持拒与实测一致。
- 范围/门/CI/回填：fix `0b2b508c` 仅 `check.rs`+`borrow_soundness.rs`；回填 `0cc293a6` docs-only（crates=[]）；门尝试1 并发 flake（cli doctor D10 lsp 超时）→尝试2 1086.1s/1853/0/6/146+QEMU 8/8；CI `51927171521` success 4/4（仅 ci）；borrow 121；测试 1853（1857/6/1851/1853）；checks 406；evidence OK；`0cc293a6`/`0b2b508c` 无其它 crates/C+4/C+3/C+2。

## 2. 判定 / 状态 / 待办

- **R22 复核通过**（FP 修复；无新 IR）；残余 C1–C3 已知 FP→R23+；R22 报告 §3 过宽更正；R23 未审/未触碰；**P32 批次未齐**（R23–R31 待）；v45 保持不变；不预判 v46。
- **v45**：**77 发现；CLOSED_BY_REVIEW 61；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 62；P0 39/36 闭；P1 12；P2 26（17/2/3/4）；61+1+4+4+7=77；IR-73..77 CLOSED（D221）；R22 无新 IR；残余 C1–C3→R23+ 候选（待 Lead 登记）；B8 22/40；B7 归档 29/40；R23 WIP；R24–R31 待；R32–R40 下一批。
- **C+4/D219–D222/verify/docs/repair**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29/B8 R1–R22）；C+5=A；C+3/C+2 不动；D193–D222 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`；不审旧 346,974）；verify task-86 P31 完成（`8af31022`）；verify task-89 repair 便携 zip D180（`0a999265`/`58256df1`；本机 fixture 157/0、25/0、19/0；旧 F2P 58/99；GAP-35 OPEN；真实 zip/clean VM/编辑器未验；**不属 P32**；不代签）；docs task-84 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **待办**：等 R23–R31 到齐/收口 → 加入 P32 批次复核（每轮临时构建/探针/Rust/回归/R-12/门/CI/回填/范围；新 P0 候选逐项复核；通过且 Lead 登记后按实际关闭/v46+；不预判）；R22 残余 C1–C3 由 R23+ 处理；R23+ WIP/锁不碰；verify/docs 对齐。

## 3. 签署与限制

- 本意见为独立评审 L2 只读复核（P32a；task-90）：B8 R22 复核**通过**；残余 C1–C3 候选 R23+；R22 报告 §3 过宽更正；R23–R31 未到/未审；v45 不变；不预判 v46；B8 22/40；B7 归档 29/40；C+4 冻结/D178；C+5=A；D193–D222 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-86 完成/task-89 未验（不代签）；docs WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38 或 IR-73..77。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B8 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；R22 独立 worktree/`%TEMP%`；CI 只读 API）；B8 R23+ WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
