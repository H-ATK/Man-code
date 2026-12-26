# 独立评审 P34c：B9-R13 单元复核——**B9-R13 行为通过（Vec 共享借用+只读访问放行；Vec 死亡可变/循环可变持有者 FP→B9-R14+；无新 IR）**；**CI attempt1 仅 windows-latest DAP 偶发→重跑待/未 clean**；B9 13/40（按 Lead 记录；未 clean）；R14 WIP；v55（不预判 v56）（2026-12-27 03:0x–03:3x；D234–D259）

> 角色：独立评审 AI `independent-review`（task-99；P34 = B9 R11–R20；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9 R1–R40；**B9-R13 `af95bbff`/回填 `7e1d62b9`**（门尝试1 808.3s/1875/0/6/146+QEMU 8/8 PASSED；**CI attempt1 `51994532518` failure=仅 windows-latest DAP `dap_pause_during_step_in_into_long_call_then_continue`；其余 3/4 success；本地 dap 107/107；非 R13 回归；重跑 run `51996376635` 进行中**；borrow 143；B9 13/40 按 Lead 记录、**R13 未 clean**；**R14 WIP**）；R13 本单元；R14–R20 待；不预判 v56；不碰 WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P34c；不代签/不发布/P0 不 waiver/L2）**：
> - **B9-R13 行为复核通过（Vec 共享借用+只读访问 FP 收口；无新 P0/IR）**：`af95bbff`（`crates/l-mir/src/lower.rs`+borrow；新增 `borrow_all_mut_counts` 全函数可变借用根计数；`scan_arg_borrows_*` 增 `muts`；**Vec 分支只读看可变借用**、`&mut` 访问看可变+活跃共享；可变借用仍 R10 上界；数组分支不变）：**Vec 共享借用+只读访问 R12 拒（FP）→R13 允**：`let x=&o; v[0].r.bump(o.i); let y=x.i`、`o.i+1`、`for { v[0].r.bump(o.i) }`（x 循环后用）、`let x=&o2; v[0].r.bump(o2.a); let y=x.a`、dead shared `let x=&o; v[0].r.bump(o.i)`、G4/G9b（5 gate 探针 1→0；Rust 0）；**保持拒**：Vec 共享+`&mut`（Rust E0502）、活跃可变+读（E0503）、`o` 活跃（E0503）、Vec X1/X2/X5/X6/X7、VX3/VX4、AR3/AR15、数组 X1/X2/X5/X6/X7/D13/`p.b+o.i`；数组 R11/R12 全部保持；**保守 FP→B9-R14+**：Vec 死亡可变持有者（`o=W(&mut p,…); v=…; v[0].r.bump(p.b)`；o 不用；Rust 0）、Vec 循环内可变持有者；其余 R7–R12 FP 边界；无新 FN（可变借用仍 R10 上界；`&mut Vec` 别名/嵌套容器 VX1/VX2/VX5/Z11 保持拒）；测试 7 允+10 拒；borrow 143/1875；R-12 11/11；R13 gate 17 探针（5 变化）+`%TEMP%` b9r13-probe+Rust；范围 l-mir/lower.rs+borrow；回填 docs-only；门 808.3s/1875+QEMU 8/8；verify `9b46b21c` 行为 44/44（R12 1 项预期 diff=Vec live shared read 拒→允；R11..R1/B8/B7 0 diff；Rust 22=9 拒+13 允；R13 无新 IR/FN）；**CI attempt1 failure（仅 windows-latest DAP 偶发；linux/arm success；本地 dap 107/107；非 R13 回归）→ 重跑 run `51996376635`（ubuntu+arm success；windows/linux-full 进行中）→ 未 success 不写 clean**。
> - **状态**：**v55 保持：82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 67；P0 44/41 闭**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED；**B9 13/40（按 Lead 记录；R13 未 clean）**；B8 归档 29/40（P32 归档 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；**R14 WIP**；R15–R20 待；不预判 v56；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R13**）；C+5=A；D193–D259 仅记录；教程 v0.3.2（254,082/`6f814e0a`）；verify task-100/101（R13 verify `9b46b21c`）；docs task-102；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **待办**：**跟踪 R13 CI 重跑 `51996376635` 实际结果**（成功/失败如实记；未 success 不写 clean；失败则等重跑/回填）；R13 clean 后再确认；R14–R20 随批复核（每轮构建/探针/Rust/回归/R-12/门/CI/回填/范围；新 P0 候选先报 Lead、不自行关闭）；Vec 死亡/循环可变持有者 FP→B9-R14+；P34 终稿待 R20。

## 1. B9-R13 独立复核

| 用例 | B9-R12 | B9-R13 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|
| Vec 共享+只读：`let x=&o; v[0].r.bump(o.i); let y=x.i`；`o.i+1`；`for`（x 循环后用）；`o2.a`/`x.a`；dead shared | 拒（FP） | **允** | 0 | **Vec 只读看可变借用** |
| Vec 共享+`&mut` 实参；活跃可变+读；`o` 活跃；Vec X1/X2/X5/X6/X7；VX3/VX4；AR3/AR15；数组 X1/X2/X5/X6/X7/D13/`p.b+o.i` | 拒 | 拒 | E0502/E0503/E0499 | 保持 |
| 数组 R11/R12（F_FN2/F_FN3/dead shared/dead method/live shared read/loop/G1/G4/G5/G8b/G9b/G10–G13） | 允 | 允 | 0 | 保持 |
| **Vec 死亡可变持有者（`o=W(&mut p,…); v=…; v[0].r.bump(p.b)`）；循环内可变持有者** | 拒 | 拒（**FP**） | 0 | **→B9-R14+** |
| R7–R12；R-12 | 11/11 | **11/11** | — | — |
- 探针：R13 gate 17 探针 R12→R13：`vec_dead_shared_read`、`vec_live_shared_binary`、`vec_live_shared_loop`、`vec_live_shared_o2`、`vec_live_shared_read` 1→0（5）；`vec_g4`/`vec_g9b` 0→0；`vec_live_mut_read`、`vec_live_shared_mut_arg`、`vec_owner_alive`、`vec_root_field`、`vec_root_mut2`、`vec_root_mut`、`vec_root_read2`、`vec_root_read`、`vec_self_mut`、`vec_self_read` 1→1；`%TEMP%\b9r13-probe`：A_v_dead_shared_read/A_v_live_shared_binary/loop/o2_read/read 1→0；A_v_G4/G9b 0→0；R_v_VX3/VX4/X1/X2/X5/X6/X7/dead_owner_mut_read/live_mut_read/live_shared_mut_arg/owner_alive_mut_read 1→1；R-12 11/11。
- 门/CI/回填/范围：门尝试1 808.3s/1875/0/6/146+QEMU 8/8 PASSED；**CI attempt1 `51994532518` failure=仅 windows-latest DAP `dap_pause_during_step_in_into_long_call_then_continue`（linux/ubuntu-latest、arm success；3/4 success；本地 dap 107/107；非 R13 回归）；重跑 run `51996376635` 进行中（ubuntu+arm success；windows/linux-full 进行中）→ 未 success 不写 clean**；回填 `7e1d62b9` docs-only；borrow 143；测试 1875；范围 **`l-mir/src/lower.rs`+borrow**；无其它 crates/C+4/C+3/C+2；无新 IR。
- 边界/诚实：Vec 共享+只读允；共享+`&mut`/活跃可变+读/`o` 活跃/Vec X1–X7/VX3/VX4/AR3/AR15/数组全部保持拒（Rust E0502/E0503 对齐）；Vec 死亡/循环可变持有者仍 FP→B9-R14+；无新 FN/无新 IR；**全量 B8/B9 gate 探针重扫未完成（不作 0 diff 声明；R13 gate 1875/1875 含 borrow 143；verify `9b46b21c` 44/44、R12 1 项预期 diff、R11..R1/B8/B7 0 diff）**；B7 66 诊断变化（D245/D246；分类不变）保持记录。

## 1A. 补记（2026-12-27 03:3x；CI 重跑结果）

- **R13 CI 重跑 run `51996376635` success 4/4（head `7e1d62b9`；11m22s；回填 `e512e303`/台账补全 `b0ab2876`）**：attempt1 `51994532518` failure 仅 windows-latest DAP `dap_pause_during_step_in_into_long_call_then_continue`；重跑后 4/4 success；**R13 仍未 clean（按 Lead 记录/流程；本报告不写已 clean，clean 状态以 Lead/verify 后续为准）**；B9 13/40（按 Lead 记录）；R14 WIP；v55 不变；不预判 v56。
- **对齐**：P34c 结论（R13 行为通过；Vec 共享+只读放行；Vec 死亡/循环可变持有者→B9-R14+；无新 IR）不变；CI 重跑实际 success 已记；全量 B8/B9 探针重扫仍未完成（不作 0 diff 声明；0 diff=verify `9b46b21c`：R12 1 项预期 diff、R11..R1/B8/B7 0 diff）。

## 2. 判定 / 状态 / 待办

- **B9-R13 行为复核通过**；Vec 共享+只读 FP 收口；Vec 死亡/循环可变持有者 FP→B9-R14+；**CI 重跑待；R13 未 clean**；R14 WIP；v55；不预判 v56。
- **v55**：**82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 67；P0 44/41 闭；P1 12；P2 26（17/2/3/4）；B9 13/40（按 Lead 记录；R13 未 clean）；B8 归档 29/40；B7 归档 29/40；R14 WIP；R15–R20 待。
- **C+4/D193–D259/verify/docs/repair**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R13）；C+5=A；C+3/C+2 不动；D193–D259 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`；不审旧 346,974）；verify task-100/101（R13 verify `9b46b21c`）；docs task-102；verify task-89（repair 便携 zip；GAP-35 OPEN；不属 P34）；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **待办**：R13 CI 重跑结果；R14–R20 到齐/收口 → P34 批次复核；Vec 死亡/循环可变持有者 FP→B9-R14+；新 P0 候选逐项（先报 Lead、不自行关闭）；R14+ WIP/锁不碰；P34 终稿待 R20。

## 3. 签署与限制

- 本意见为独立评审 L2 只读复核（P34c；task-99）：B9-R13 **行为通过**；Vec 共享+只读 FP 收口；Vec 死亡/循环可变持有者 FP→B9-R14+；无新 P0/IR；**CI attempt1 仅 windows-latest DAP 偶发→重跑待；R13 未 clean**（不写已 success/已 clean）；v55 82/OPEN 7（P0 3；P2 4；closed 67；P0 44/41）；B9 13/40（按 Lead 记录）；B8 归档 29/40；B7 归档 29/40；R14 WIP；R15–R20 待；不预判 v56；C+4 冻结/D178；C+5=A；D193–D259 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-100/101/task-89 不代签；docs WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；B9 R14+ WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
