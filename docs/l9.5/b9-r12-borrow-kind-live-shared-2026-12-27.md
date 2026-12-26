# B9-R12（借用种类区分——**活跃共享借用 + 只读访问放行**：`let x=&o; a[0].r.bump(o.i); let y=x.i` FP 收口；活跃可变/共享+`&mut` 仍拒；Vec 共享+读 FP→R13+；无新 IR；P34=B9 R11–R20）——2026-12-27

> **状态**：实现/测试完成；门/CI 回填 §6；**D254：B9-R11 收口 11/40（`25d6e991`/回填 `59f09965`；门约 807s/1873；CI `51987157446` success；borrow 141；verify `930e2388` 38/38；死亡持有者借用放行；活跃共享借用 FP→B9-R12+；无新 IR/FN；R10 2 diff 预期；R1–R9/B8/B7 0 diff）；B9-R12 WIP；P34a `987e8848` 已入库；v55 不变；不预判 v56**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246）**；**P33=B9 R1–R10 收口归档 10/10 PASS（verify `6a0d9dcd`；independent P33j/终稿 `965e2fb8`）**；**P34=B9 R11–R20（task-99/100/101；R11 完成；R12 完成；R13–R20 待）**；**B9-R12 未 clean/未独立复核**（P34 R11–R20 待复核/终稿；按批）；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-mir/src/lower.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1873→1874**；`borrow_soundness` 141→**142**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B9-R12；基线 B9-R11 `25d6e991`；rustc 1.100.1 对照）
R11 以「持久借用持有者活跃性」放行死亡持有者借用，但活跃持有者一律计 → **活跃共享借用 + 只读访问** FP（D254 记活跃共享借用 FP→R12+）：
- `let x = &o; a[0].r.bump(o.i); let y = x.i`（x 活跃且之后使用；Rust 允：共享借用 + 读 o.i 兼容；R11 拒）；
- 同类：`a[0].r.bump(o.i + 1)`、`for { a[0].r.bump(o.i) }`（x 循环后用）、`let x=&o2; a[0].r.bump(o2.a); let y=x.a`（Rust 允；R11 拒）。
- **保持拒（rustc 拒）**：`let x=&mut o2; a[0].r.bump(o2.a); let y=x.a`（活跃可变借用 + 读 → E0503）；`let x=&o2; a[0].r.add_mut(&mut o2); let y=x.a`（共享 + `&mut` → E0502）；`let x=&o; a[0].r.bump(p.b); let y=x.i`（p 被 a 可变借用 → E0503）；`o` 活跃 `a[0].r.bump(p.b); let y=o.s.a`（E0503）；X1/X2/X5/X6/X7；Vec X1–X7；AR3/AR15；`p.b + o.i`。
- **剩余 FP（→R13+）**：Vec 接收者共享借用 + 读（`let x=&o; v[0].r.bump(o.i); let y=x.i`；Vec 仍用 R10 上界全计数 → 拒；Rust 允）；循环内使用可变持有者保守视为跨回边活跃。

## 2. 修（`crates/l-mir/src/lower.rs` R21）
- `PersistScan` 持久借用记录增**借用种类**：`Vec<(u32, u32, bool)>`（`Unary Ref`=shared、`RefMut`=mut）；`FnBuilder::borrow_persistent` 同步。
- `plain_ok(x, need_mut)`：数组接收者只读访问（`need_mut=false`）只与活跃**可变**借用冲突（活跃共享借用兼容）；`&mut` 访问（`need_mut=true`）与任何活跃借用冲突；Vec 仍用 R10 上界（`borrow_all_counts`，不看种类/持有者活跃性，保持 VX1/VX2/VX5/Z11 拒）。
- `arg_same_element`/`vec_plain_arg` 增 `need_mut` 参数：只读字段/下标 → `plain_ok(e,false)`；`&mut` 目标 → `plain_ok(target,true)`。
**不改**：IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）；Vec X3/X4 仍拒（D231）；Z3/Z4 已允；S7 保持允；R25–R29/重借用/字段引用读；B7-R3；R22/R23/R21；R19/R20/R13–R18；`checks` 406；诊断码 102。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B9-R11 | B9-R12 | rustc |
|---|---|---|---|
| `let x=&o; a[0].r.bump(o.i); let y=x.i`；`o.i+1`；`for { a[0].r.bump(o.i) }`；`let x=&o2; a[0].r.bump(o2.a); let y=x.a` | **拒（FP）** | **允** | 允 |
| F_FN2/F_FN3/dead shared/dead method；G1/G4/G5/G8b/G9b/G10–G13/FN5/FN6；`for i { a[0].r.bump(o.i) }` | 允 | 保持允 | 允 |
| `let x=&mut o2; a[0].r.bump(o2.a); let y=x.a`（E0503）；`let x=&o2; a[0].r.add_mut(&mut o2); let y=x.a`（E0502）；`let x=&o; a[0].r.bump(p.b); let y=x.i`（E0503）；`o` 活跃（E0503）；X1/X2/X5/X6/X7；Vec X1–X7；AR3/AR15；`p.b+o.i`；D13/X1s；T3/T4/O3/V1–V3/Q1/Q3–Q7/MA11 | 拒 | **保持拒** | E0503/E0502/E0499 |
| R7–R11 全部允许/拒用例 | — | 保持一致（`borrow_soundness` 142/142） | 允/拒一致 |
| **保守 FP（R12 边界；B9-R13 已修→允）**：Vec 接收者共享借用+读（`let x=&o; v[0].r.bump(o.i); let y=x.i`）；循环内使用可变持有者 | 拒 | 拒（保守） | 允 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b9r12.json`；sha `2DEDAAB9…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `live_shared_borrow_read_allowed_and_live_mut_or_mut_access_rejected`（**4 允 + 4 拒**）：允活跃共享 read/binary/loop/o2；拒活跃可变读、共享+`&mut`、共享无关+读被 a 借用根、`o` 活跃。
- R11 `dead_borrow_holder_liveness_allowed_and_shared_live_fp_boundary` 共享活跃 FP 拒绝 → **允**（`b9r12_live_shared_read_allowed`）；R11 测试恢复并保留（5 允+3 拒；dead owner/dead shared/dead method/for 无关；owner alive/for 借用根/混合）。
- `borrow_soundness` 141→**142**；总测试 1873→**1874**（1878/6/1872/1874）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 142/142；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 142/checks 406）。
- 探针：`%TEMP%\b9r12-probe`（A_live_shared_read/binary/loop/o2、A_FN2/dead shared/G1/G8b；R_live_mut_read/R_live_shared_mut_arg/R_X1/X2/X5/X7/R_owner_alive/R_mixed/R_shared_borrowed_root_read/R_AR3）；rustc 对照 `%TEMP%\b9r12-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `02:45:13–02:59:02`（825.2s ≈13.8min；exit 0；1874 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `f0b5d74c`；门期间无新提交（HEAD 保持 `f0b5d74c`）；B9-R12 只跑 CI。
- CI：**`f0b5d74c` CI run `51991914221` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B9-R12 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v55 82/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；closed 67；P0 44/41 闭**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246；不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS（verify `6a0d9dcd`；independent P33j/终稿 `965e2fb8`；无 B9 遗留 OPEN P0）**；**P34=B9 R11–R20 启动（task-99/100/101；R11 完成；R12 完成；R13–R20 待）**；**array X3/X4 已收口（R7）；动态下标 RB4 已收口（R8）；字段读下标无关根放行（R9）；无关根实参 R10 已修；死亡借用根 R11 已修；活跃共享借用 R12 已修；Vec 共享+读 R13 已修；Vec 死亡可变持有者/循环可变持有者 FP→R14+**；**B8/P32 归档（R22–R29；R30–R31 未跑；P32 终稿 R22–R29；task-90/91 completed）**；B8 归档 29/40；B7 归档 29/40；**B9 12/40（`f0b5d74c` 提交/门 825.2s/1874/CI `51991914221` success/回填）**；**D178** C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- **R12 修**：活跃共享借用 + 只读访问（数组接收者）→ 允；活跃可变借用 + 读、共享 + `&mut`、共享无关 + 读被 a 借用根、`o` 活跃 → 拒（Rust E0503/E0502 对齐）；X1/X2/X5/X6/X7、Vec X1–X7、AR3/AR15、D13 保持拒；无新 FN（Vec 分支未改，仍 R10 上界；R11 Vec 回归教训保持）。
- **保守 FP（→R13+）**：Vec 接收者共享借用 + 读（`let x=&o; v[0].r.bump(o.i); let y=x.i`；Vec 用 R10 全计数 → 拒）；循环内使用可变持有者保守视为跨回边活跃；其余 R7–R10 FP 边界保留。
- IR-78/IR-79/IR-80/IR-81/IR-82 保持 CLOSED_BY_REVIEW（不重开）；S7 保持允；R25–R29 保持；B9-R1–R11 回归保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R12 未 clean/未独立复核**（`f0b5d74c` 门 825.2s/1874/CI `51991914221` success/回填）；**P34 R11–R20：R11/R12 完成、R13–R20 待；P34 复核/终稿待**。
