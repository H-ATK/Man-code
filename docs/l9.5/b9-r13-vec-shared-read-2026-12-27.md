# B9-R13（Vec 共享借用 + 只读访问放行——`let x=&o; v[0].r.bump(o.i); let y=x.i` 等 FP 收口；可变借用仍 R10 上界；Vec 死亡可变持有者/循环可变持有者 FP→R14+；无新 IR；P34=B9 R11–R20）——2026-12-27

> **状态**：实现/测试完成；门/CI 回填 §6；**D256：B9-R12 收口 12/40（`f0b5d74c`/回填 `05202acf`；门 825.2s/1874；CI `51991914221` success；borrow 142；verify `ded1f5f6` 40/40；活跃共享借用+只读访问放行；活跃可变/共享+`&mut` 仍拒；Vec 共享+读/循环持有者 FP→B9-R13+；无新 IR/FN；R11 1 diff 预期；R10–R1/B8/B7 0 diff；Rust base 更正 p3/q3）；B9-R13 WIP；P34b `ff611084` 已入库；v55 不变；不预判 v56**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246）**；**P33=B9 R1–R10 收口归档 10/10 PASS（verify `6a0d9dcd`；independent P33j/终稿 `965e2fb8`）**；**P34=B9 R11–R20（task-99/100/101；R11/R12 完成；R13 完成；R14–R20 待）**；**B9-R13 未 clean/未独立复核**（P34 R11–R20 待复核/终稿；按批）；**CI attempt1 failure（Windows DAP 偶发）→ 重跑 `51996376635` success（4/4）**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-mir/src/lower.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1874→1875**；`borrow_soundness` 142→**143**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B9-R13；基线 B9-R12 `f0b5d74c`；rustc 1.100.1 对照）
R12 数组已按借用种类区分（活跃共享借用+只读放行），但 **Vec 仍用 R10 上界全计数**（避免 `&mut Vec` 别名/嵌套容器漏计）→ **Vec 共享借用 + 只读访问** FP（D256 记 Vec 共享+读/循环持有者 FP→R13+）：
- `let x = &o; v[0].r.bump(o.i); let y = x.i`（x 活跃且后用；Rust 允：共享借用 + 读 o.i 兼容；R12 拒）；
- 同类：`v[0].r.bump(o.i + 1)`、`for { v[0].r.bump(o.i) }`（x 循环后用）、`let x=&o2; v[0].r.bump(o2.a); let y=x.a`、dead shared `let x=&o; v[0].r.bump(o.i)`（x 未用）；G4/G9b。
- **保持拒（rustc 拒）**：`let x=&o2; v[0].r.add_mut(&mut o2); let y=x.a`（共享 + `&mut` → E0502）；`let x=&mut o2; v[0].r.bump(o2.a); let y=x.a`（活跃可变 + 读 → E0503）；`o` 活跃 `v[0].r.bump(p.b); let y=o.s.a`（E0503）；Vec X1/X2/X5/X6/X7、X3/X4；数组全部保持。
- **保守 FP（→R14+）**：Vec 死亡可变持有者 `o=W(&mut p,…); v=…; v[0].r.bump(p.b)`（o 不再用 → Rust NLL 释放；Vec 仍 R10 可变上界 → 拒）；Vec 可变持有者在循环内使用保守；其余 R7–R12 FP 边界保留。

## 2. 修（`crates/l-mir/src/lower.rs` R21）
- 新增 `borrow_all_mut_counts`（全函数**可变**借用根计数：`Unary RefMut` + 方法接收者；不含共享借用）；`scan_arg_borrows_expr/block/stmt` 增 `muts` 参数（`RefMut` → muts；方法接收者 → muts）。
- **Vec 分支**（`plain_ok` 内 `array_recv == false`）：只读访问 `total = borrow_all_mut_counts(r)`（活跃共享借用不冲突）；`&mut` 访问 `total = borrow_all_mut_counts(r) + 活跃共享借用数`（共享 + `&mut` 冲突）；`arg_bcounts` 仍全计数用于减当前实参；可变借用仍 R10 上界（`&mut Vec` 别名/嵌套容器 VX1/VX2/VX5/Z11 保持拒）。
- 数组分支不变（R11/R12：持有者活跃性 + 借用种类）。`borrow_all_counts` 字段移除（Vec 不再用全计数总数；仅 `arg_bcounts` 用局部全计数）。
**不改**：IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）；Vec X3/X4 仍拒（D231）；Z3/Z4 已允；S7 保持允；R25–R29/重借用/字段引用读；B7-R3；R22/R23/R21；R19/R20/R13–R18；`checks` 406；诊断码 102。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B9-R12 | B9-R13 | rustc |
|---|---|---|---|
| `let x=&o; v[0].r.bump(o.i); let y=x.i`；`o.i+1`；`for { v[0].r.bump(o.i) }`；`let x=&o2; v[0].r.bump(o2.a); let y=x.a`；dead shared `let x=&o; v[0].r.bump(o.i)`；G4/G9b | **拒（FP）** | **允** | 允 |
| 数组 R11/R12 全部用例（F_FN2/F_FN3/dead shared/dead method/live shared read/loop/G1/G4/G5/G8b/G9b/G10–G13） | 允 | 保持允 | 允 |
| `let x=&o2; v[0].r.add_mut(&mut o2); let y=x.a`（E0502）；`let x=&mut o2; v[0].r.bump(o2.a); let y=x.a`（E0503）；`o` 活跃（E0503）；Vec X1/X2/X5/X6/X7；VX3/VX4；AR3/AR15；数组 X1/X2/X5/X6/X7/D13/`p.b+o.i`；T3/T4/O3/V1–V3/Q1/Q3–Q7/MA11 | 拒 | **保持拒** | E0503/E0502/E0499 |
| R7–R12 全部允许/拒用例 | — | 保持一致（`borrow_soundness` 143/143） | 允/拒一致 |
| **保守 FP（→R14+）**：Vec 死亡可变持有者 `o=W(&mut p,…); v=…; v[0].r.bump(p.b)`（Rust 允）；Vec 循环可变持有者 | 拒 | 拒（保守） | 允 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b9r13.json`；sha `6C79985D…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `vec_shared_read_allowed_and_mut_conservative`（**7 允 + 10 拒**）：允 live shared read/binary/loop/o2、dead shared、G4、G9b；拒共享+`&mut`、live mut read、Vec X1/X2/X5/X6/X7、VX3/VX4、`o` 活跃。
- R12 测试注释更新（Vec 共享+读由保守 FP 改为允）；R11/R10 测试保持。
- `borrow_soundness` 142→**143**；总测试 1874→**1875**（1879/6/1873/1875）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 143/143；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 143/checks 406）。
- 探针：`%TEMP%\b9r13-probe`（A_v_live_shared_read/binary/loop/o2、A_v_dead_shared_read、A_v_G4/G9b；R_v_live_shared_mut_arg/R_v_live_mut_read/R_v_X1/X2/X5/X6/X7/R_v_VX3/VX4/R_v_dead_owner_mut_read/R_v_owner_alive_mut_read）；rustc 对照 `%TEMP%\b9r13-rust`（dead_owner 无 o 使用 → Rust 允；o 使用 → E0503；live shared → 允；shared+mut → E0502；live mut read → E0503）。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `03:06:43–03:20:14`（808.3s ≈13.5min；exit 0；1875 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=1）；孤儿 0）**；开跑 HEAD `af95bbff`；门期间无新提交（HEAD 保持 `af95bbff`）；B9-R13 只跑 CI。
- CI：**`af95bbff` CI run `51994532518` attempt1 = completed/failure（仅 windows-latest `Tests`：`dap_pause_during_step_in_into_long_call_then_continue` 在 `crates/lanc/tests/dap.rs:15998` 未收到 pause 应答 → 重负载 DAP 时序竞态；linux-full/ubuntu-arm/ubuntu-latest success；本地 `dap` 107/107 绿、全量门 1875 绿；R13 仅改 l-mir 借用放行，不涉 DAP；非 R13 回归证据）；重跑 `51996376635`（head `7e1d62b9`，含 R13 代码；close 提交触发）= completed/success（`Status Success`；4/4：linux-full 6m40s、test×3；总 11m22s；仅 `ci`）；非 R13 回归**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v55 82/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；closed 67；P0 44/41 闭**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246；不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS（verify `6a0d9dcd`；independent P33j/终稿 `965e2fb8`；无 B9 遗留 OPEN P0）**；**P34=B9 R11–R20 启动（task-99/100/101；R11/R12 完成；R13 完成；R14–R20 待；P34b `ff611084`）**；**array X3/X4 已收口（R7）；动态下标 RB4 已收口（R8）；字段读下标无关根放行（R9）；无关根实参 R10 已修；死亡借用根 R11 已修；活跃共享借用 R12 已修；Vec 共享+读 R13 已修；Vec 死亡可变持有者/循环可变持有者 FP→R14+**；**B8/P32 归档（R22–R29；R30–R31 未跑；P32 终稿 R22–R29；task-90/91 completed）**；B8 归档 29/40；B7 归档 29/40；**B9 13/40（`af95bbff` 提交/门 808.3s/1875 绿；CI attempt1 DAP 偶发→重跑 `51996376635` success（4/4））**；**D178** C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- **R13 修**：Vec 共享借用 + 只读访问 → 允（live/dead/loop/o2/binary；G4/G9b）；共享 + `&mut`、活跃可变 + 读、`o` 活跃、Vec X1/X2/X5/X6/X7、VX3/VX4 → 拒（Rust E0502/E0503 对齐）；数组 R11/R12 全部保持；无新 FN（可变借用仍 R10 上界，`&mut Vec` 别名/嵌套容器 VX1/VX2/VX5/Z11 保持拒；R11 Vec 回归教训保持）。
- **保守 FP（→R14+）**：Vec 死亡可变持有者（`o=W(&mut p,…); v=…; v[0].r.bump(p.b)`；o 不用 → Rust 允；Vec 仍 R10 可变上界 → 拒）；Vec 循环内可变持有者保守；其余 R7–R12 FP 边界保留。
- IR-78/IR-79/IR-80/IR-81/IR-82 保持 CLOSED_BY_REVIEW（不重开）；S7 保持允；R25–R29 保持；B9-R1–R12 回归保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R13 未 clean/未独立复核**（门 808.3s/1875 绿；CI attempt1 DAP 偶发→重跑 `51996376635` success（4/4）；P34c 行为通过）；**P34 R11–R20：R11/R12/R13 完成、R14–R20 待；P34 复核/终稿待**。
