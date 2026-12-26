# 独立评审 P34b：B9-R12 单元复核——**B9-R12 通过（借用种类区分：活跃共享借用+只读访问放行；活跃可变/共享+`&mut` 仍拒；Vec 共享+读/循环持有者 FP→B9-R13+；无新 IR）**；B9 12/40；R13 WIP；v55（不预判 v56）（2026-12-27 02:5x–03:0x；D234–D255）

> 角色：独立评审 AI `independent-review`（task-99；P34 = B9 R11–R20；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9 R1–R40；**B9-R12 `f0b5d74c`/回填 `05202acf`**（门 825.2s/1874/0/6/146+QEMU 8/8；CI `51991914221` success 4/4；borrow 142；B9 12/40；**R13 WIP**）；R12 本单元；R13–R20 待；不预判 v56；不碰 WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P34b；不代签/不发布/P0 不 waiver/L2）**：
> - **B9-R12 复核通过（活跃共享借用+只读访问 FP 收口；无新 P0/IR）**：`f0b5d74c`（`crates/l-mir/src/lower.rs`+borrow；`PersistScan` 持久借用记录增借用种类 `(u32,u32,bool)`；`plain_ok(x, need_mut)`：数组接收者只读访问只与活跃**可变**借用冲突（活跃共享兼容）；`&mut` 访问与任何活跃借用冲突；Vec 仍用 R10 全计数上界）；**`let x=&o; a[0].r.bump(o.i); let y=x.i`、`o.i+1`、`for { a[0].r.bump(o.i) }`（x 循环后用）、`let x=&o2; a[0].r.bump(o2.a); let y=x.a` R11 拒（FP）→R12 允**（4 gate 探针 1→0；Rust 0）；**保持拒：`let x=&mut o2; a[0].r.bump(o2.a); let y=x.a`（Rust E0503）、`let x=&o2; a[0].r.add_mut(&mut o2); let y=x.a`（E0502）、`let x=&o; a[0].r.bump(p.b); let y=x.i`（E0503）、`o` 活跃（E0503）、X1/X2/X5/X6/X7、Vec X1–X7、AR3/AR15、`p.b+o.i`、D13/X1s**；F_FN2/F_FN3/dead shared/dead method、G1/G4/G5/G8b/G9b/G10–G13/FN5/FN6 保持允；**保守 FP→B9-R13+**：Vec 接收者共享借用+读（`let x=&o; v[0].r.bump(o.i); let y=x.i`；Vec 仍 R10 上界→拒；Rust 允）、循环内使用可变持有者保守跨回边活跃；无新 FN（Vec 分支未改，R11 教训保持）；测试 4 允+4 拒+R11 5 允+3 拒；borrow 142/1874；R-12 11/11；R12 gate 8 探针（4 变化）+`%TEMP%` b9r12-probe+Rust；范围 l-mir/lower.rs+borrow；回填 docs-only；CI `51991914221` success 4/4；门 825.2s/1874+QEMU 8/8；evidence 1878/1874/6/1872。
> - **状态**：**v55 保持：82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 67；P0 44/41 闭**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED；**B9 12/40**；B8 归档 29/40（P32 归档 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R13 WIP；R14–R20 待；不预判 v56；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R12**）；C+5=A；D193–D255 仅记录；教程 v0.3.2（254,082/`6f814e0a`）；verify task-100/101（R12 verify 待）；docs task-101；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **待办**：verify R12 到齐后交叉；R13–R20 随批复核（每轮构建/探针/Rust/回归/R-12/门/CI/回填/范围；新 P0 候选先报 Lead、不自行关闭）；Vec 共享+读/循环持有者 FP→R13+；P34 终稿待 R20。

## 1. B9-R12 独立复核

| 用例 | B9-R11 | B9-R12 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|
| 活跃共享借用 + 只读：`let x=&o; a[0].r.bump(o.i); let y=x.i`；`o.i+1`；`for`（x 循环后用）；`o2.a`/`x.a` | 拒（FP） | **允** | 0 | **借用种类区分** |
| `let x=&mut o2; ...`；`let x=&o2; ... add_mut(&mut o2); ...`；`x=&o` + 读被 a 借用根 p.b；`o` 活跃；X1/X2/X5/X6/X7；Vec X1–X7；AR3/AR15；`p.b+o.i`；D13 | 拒 | 拒 | E0503/E0502/E0499 | 保持 |
| F_FN2/F_FN3/dead shared/dead method；G1/G4/G5/G8b/G9b/G10–G13/FN5/FN6；`for` 无关根 | 允 | 允 | 0 | 保持 |
| **Vec 共享+读（`let x=&o; v[0].r.bump(o.i); let y=x.i`）；循环内可变持有者** | 拒 | 拒（**FP**） | 0 | **→B9-R13+** |
| R7–R11；R-12 | 11/11 | **11/11** | — | — |
- 探针：R12 gate 8 探针 R11→R12：`live_shared_binary`、`live_shared_loop`、`live_shared_o2`、`live_shared_read` 1→0（4）；`live_mut_read`、`live_shared_borrowed_root_read`、`live_shared_mut_arg`、`owner_alive_read` 1→1；`%TEMP%\b9r12-probe`：A_live_shared_binary/loop/o2_read/read 1→0；A_FN2/A_G1/A_G8b/A_dead_shared 0→0；R_AR3/R_X1/X2/X5/X7/R_live_mut_read/R_live_shared_mut_arg/R_mixed/R_owner_alive/R_shared_borrowed_root_read 1→1；R-12 11/11。
- 门/CI/回填/范围：门尝试1 825.2s/1874/0/6/146+QEMU 8/8；CI `51991914221` success 4/4（API 核验）；回填 `05202acf` docs-only；borrow 142；测试 1874；范围 **`l-mir/src/lower.rs`+borrow**；无其它 crates/C+4/C+3/C+2；无新 IR。
- 边界/诚实：活跃共享+只读允；活跃可变/共享+`&mut`/被 a 借用根读/o 活跃保持拒（Rust E0503/E0502 对齐）；Vec 分支未改（R10 上界；R11 教训）；无新 FN/无新 IR；**全量 B8/B9 gate 探针重扫未完成（不作 0 diff 声明；R12 gate 1874/1874 含 borrow 142；verify 待）**；B7 66 诊断变化（D245/D246 verify；分类不变）保持记录。

## 2. 判定 / 状态 / 待办

- **B9-R12 复核通过**；活跃共享+只读 FP 收口；Vec 共享+读/循环持有者 FP→B9-R13+；R13 WIP；v55；不预判 v56。
- **v55**：**82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 67；P0 44/41 闭；P1 12；P2 26（17/2/3/4）；B9 12/40；B8 归档 29/40；B7 归档 29/40；R13 WIP；R14–R20 待。
- **C+4/D193–D255/verify/docs/repair**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R12）；C+5=A；C+3/C+2 不动；D193–D255 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`；不审旧 346,974）；verify task-100/101（R12 verify 待）；docs task-101；verify task-89（repair 便携 zip；GAP-35 OPEN；不属 P34）；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **待办**：verify R12；R13–R20 到齐/收口 → P34 批次复核；Vec 共享+读/循环持有者 FP→B9-R13+；新 P0 候选逐项（先报 Lead、不自行关闭）；R13+ WIP/锁不碰；P34 终稿待 R20。

## 2A. 补记（2026-12-27 03:0x；verify `ded1f5f6`）

- **verify `ded1f5f6`（P34/B9-R12；40/40；R11 1 项预期 diff=active shared holder 拒→允；R10..R1/B8/B7 0 diff）**：活跃共享借用+只读访问放行（`let x=&o; a[0].r.bump(o.i); let y=x.i`、`o.i+1`、loop（x 后用）、`o2.a`/`x.a` R11 拒→R12 允；Rust 允）；活跃可变+读（E0503）、共享+`&mut` 实参（E0502）、共享无关+读被 a 借用根（E0503）、owner alive、X1/X5/AR3/D13 保持拒；**Vec 共享+读仍拒 FP→R13+**；Rust 20=8 拒+12 允；R12 无新 IR/无新 FN。
- **对齐**：P34b 结论（R12 通过；活跃共享+只读收口；Vec 共享+读/循环持有者 FP→R13+；无新 IR）不变；R13 WIP 未碰；v55 不变；不预判 v56；R13–R20 待。

## 3. 签署与限制

- 本意见为独立评审 L2 只读复核（P34b；task-99）：B9-R12 复核**通过**；活跃共享借用+只读访问 FP 收口；Vec 共享+读/循环持有者 FP→B9-R13+；无新 P0/IR；v55 82/OPEN 7（P0 3；P2 4；closed 67；P0 44/41）；B9 12/40；B8 归档 29/40；B7 归档 29/40；R13 WIP；R14–R20 待；不预判 v56；C+4 冻结/D178；C+5=A；D193–D255 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-100/101/task-89 不代签；docs WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；B9 R13+ WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
