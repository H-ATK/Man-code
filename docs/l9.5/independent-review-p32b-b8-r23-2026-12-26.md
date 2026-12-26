# 独立评审 P32b：B8 R23 单元复核——**R23 通过（FP 修复；无新 IR）**；P32 继续等 R24–R31；v45 不变（不预判 v46）（2026-12-26 18:0x–18:2x；D219–D223）

> 角色：独立评审 AI `independent-review`（task-90；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：P32 = B8 R22–R31；R22 已复核（P32a `7a287c6c`）；R23 `57fa1a0d`/回填 `14d14073` 收口（门尝试1 884.0s/1854/0/6/146+QEMU 8/8；CI `51931952350` success 4/4；B8 23/40=57.5%）；R24 WIP；R24–R31 待；R32–R40 下一批；不预判 v46；不碰 R24+ WIP/锁。
> **结论（P32b；不代签/不发布/P0 不 waiver/L2）**：
> - **R23 复核通过**：`57fa1a0d`（R22 残留 C1–C3 收口 / R8/R12 边界 FP 修复；**不新增 P0/IR**）；R22→R23 探针：**4 处 FP 修复**（`call_args_ref_field_then_root_allowed`=C1、`tuple_ref_field_then_root_allowed`=C2、`array_ref_field_then_root_allowed`=C3、`call_args_ref_field_then_other_root_allowed`=C6 1→0）；hold：`call_args_ref_field_then_other_field_rejected`（C8）、`call_args_root_first_rejected`（C9）、`tuple_root_first_rejected`（C11）、`array_ref_field_then_other_field_rejected`（C12）、`method_arg_orig_read_rejected`（M1）均 1→1；**C10（`(w.r.b,w.s.b)`）R22 已允（探针 0→0；R23 报告把 C10 列入“旧拒→允”过宽，更正）**；**C7 `f(w.r.b,w.s.b)` 不在 R23 探针/测试（报告称允；独立未覆盖；记录）**；Rust：C1/C2/C3/C6/C7/C10 0；C8/C9/M1 E0503；测试 **5 允+5 拒**（C1/C2/C3/C10/C6；C8/C9/C11/C12/M1）；无新 FN/无新 IR。
> - **独立证据**：R22 基线 + R23 独立构建；R23 10 探针；B8 R1–R22 探针 R22→R23 **4 diff**（上）；B7 255 探针 **0 diff**；R-12 **11/11**；Rust 9 例（C1/C2/C3/C6/C7/C10 0；C8/C9/M1 E0503）；borrow 121→**122**；总 1853→**1854**（1858/6/1852/1854）；`checks` 406；bins 129；诊断码 102；范围仅 `check.rs`+`borrow_soundness.rs`；回填 `14d14073` docs-only；**CI `51931952350` success 4/4**（独立 API 核验）；门尝试1 通过 884.0s/1854+QEMU 8/8；无其它 crates/C+4/C+3/C+2。
> - **不关闭/不 v46**：R23 无新 IR；**R24 WIP（未提交/无报告/未审；WIP/锁未触碰）**；R25–R31 待；P32 批次未齐；**v45 保持：77 发现；CLOSED_BY_REVIEW 61；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 62；P0 39/36 闭**；不预判 v46；B8 23/40=57.5%；B7 归档 29/40；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R23**）；C+5=A；D193–D223 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`）；verify task-86 完成；verify task-91（P32/R22；`92ab3b70`；R23–R31 待）；verify task-89（repair 便携 zip；GAP-35 OPEN；不属 P32）；docs task-84/87 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **待办**：等 R24–R31 到齐/收口后加入 P32 批次复核（每轮临时构建/探针/Rust/回归/R-12/门/CI/回填/范围；新 P0 候选逐项复核；通过且 Lead 登记后按实际关闭/v46+；不预判）；R24+ WIP/锁不碰；verify/docs 对齐。

## 1. R23 独立复核

| 用例 | R22 | R23 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|
| C1 `f(w.r.b,p.b)` | 拒（FP） | **允** | 0 | R23 修 |
| C2 `(w.r.b,p.b)` | 拒（FP） | **允** | 0 | R23 修 |
| C3 `[w.r.b,p.b]` | 拒（FP） | **允** | 0 | R23 修 |
| C6 `f(w.r.b,q.b)` | 拒（FP） | **允** | 0 | R23 修 |
| C7 `f(w.r.b,w.s.b)` | — | 允（报告；**无探针/测试**） | 0 | 记录（独立未覆盖） |
| C10 `(w.r.b,w.s.b)` | 允 | 允 | 0 | R22 已允（报告行更正） |
| C8 `f(w.r.b,p.b); w.s.b` | 拒 | 拒 | E0503 | 保持 |
| C9 `f(p.b,w.r.b)`；C11 `(p.b,w.r.b)`；C12 `[w.r.b,p.b]; w.s.b` | 拒 | 拒 | E0503 | 保持 |
| M1 `w.r.bump(p.b)` | 拒 | 拒 | E0503 | 保持（两阶段/原地点） |
| M2 `w.r.bump(w.r.b+1)` | 允 | 允（报告） | 0 | 保持 |
| R-12 | 11/11 | **11/11** | — | — |
- 探针：R23 10 探针 R22→R23 4 变化；B8 R1–R22 探针 4 diff；B7 255 探针 0 diff（无 FN 回归）；R22 报告 §3 已更正 S6b/S6e；**R23 报告 §1/§3 把 C10 列入 R22 拒（实际 R22 已允；更正）**、C7 不在探针/测试（报告称允；独立未覆盖；记录）；R23 报告 C8/C9/C11/C12/M1 保持拒与实测一致。
- 范围/门/CI/回填：fix `57fa1a0d` 仅 `check.rs`+`borrow_soundness.rs`；回填 `14d14073` docs-only；门尝试1 通过 884.0s/1854/0/6/146+QEMU 8/8；CI `51931952350` success 4/4（仅 ci）；borrow 122；测试 1854（1858/6/1852/1854）；checks 406；evidence OK；无其它 crates/C+4/C+3/C+2。

## 2. 判定 / 状态 / 待办

- **R23 复核通过**（FP 修复；无新 IR）；C10 报告行更正；C7 独立未覆盖记录；R24 未审/未触碰；**P32 批次未齐**（R24–R31 待）；v45 保持不变；不预判 v46。
- **v45**：**77 发现；CLOSED_BY_REVIEW 61；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 62；P0 39/36 闭；P1 12；P2 26（17/2/3/4）；IR-73..77 CLOSED（D221）；R22–R23 无新 IR；B8 23/40；B7 归档 29/40；R24 WIP；R25–R31 待；R32–R40 下一批。
- **C+4/D219–D223/verify/docs/repair**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29/B8 R1–R23）；C+5=A；C+3/C+2 不动；D193–D223 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`；不审旧 346,974）；verify task-86 完成；verify task-91（P32/R22 `92ab3b70`；R23–R31 待）；verify task-89（repair 便携 zip D180；task-88 `0a999265`+`58256df1`；GAP-35 OPEN；真实 zip/clean VM/编辑器未验；不属 P32；不代签）；docs task-84/87 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **待办**：等 R24–R31 到齐/收口 → 加入 P32 批次复核；新 P0 候选逐项复核（待 Lead 登记后按实际关闭/v46+；不预判）；R24+ WIP/锁不碰；verify/docs 对齐。

## 3. 签署与限制

- 本意见为独立评审 L2 只读复核（P32b；task-90）：B8 R23 复核**通过**；C10 报告行更正；C7 独立未覆盖记录；R24–R31 未到/未审；v45 不变；不预判 v46；B8 23/40；B7 归档 29/40；C+4 冻结/D178；C+5=A；D193–D223 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-86 完成/task-91/task-89 不代签；docs WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38 或 IR-73..77。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B8 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；R23 独立 worktree/`%TEMP%`；CI 只读 API）；B8 R24+ WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
