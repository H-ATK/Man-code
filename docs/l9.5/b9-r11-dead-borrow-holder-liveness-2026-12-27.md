# B9-R11（借用持有者 NLL 近似活跃性——**死亡持有者借用放行**：F_FN2/F_FN3/dead shared/dead method FP 收口；活跃共享借用仍保守拒→R12+；无新 IR；**P34=B9 R11–R20 首轮**）——2026-12-27

> **状态**：实现/测试完成；门/CI 回填 §6；**D253：P33（B9 R1–R10）收口归档 10/10 PASS（verify `6a0d9dcd`；independent P33j/终稿 `965e2fb8`；IR-80/81/82 CLOSED；无 B9 遗留 OPEN P0；残留 NLL 死亡借用根 FP→R11+；task-92/93 完成）；P34=B9 R11–R20 启动（task-99/100/101）；B9 10/40；B9-R11 WIP；v55 不变；不预判 v56**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246）**；**B9-R11 未 clean/未独立复核**（P34 R11–R20 待复核/终稿；按批）；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-mir/src/lower.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1872→1873**；`borrow_soundness` 140→**141**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B9-R11；基线 B9-R10 `9131995e`；rustc 1.100.1 对照）
R10 以「函数内曾借用根计数（`borrow_counts`）」放行无关根实参；持有者**死亡**的借用仍计入（上界）→ 保守 FP（D252 记 NLL 死亡借用根 FP→R11+）：
- **F_FN2** `o = W(&mut p, &mut q); a = [W(&mut r3, &mut s3)]; a[0].r.bump(p.b)`（o 不再使用 → NLL 释放 o.r 对 p 的借用；Rust 允；R10 拒）；
- **F_FN3** 同 `a[0].r.add_mut(&mut p)`（Rust 允；R10 拒）；
- **dead shared** `let x = &o; a[0].r.bump(o.i)`（x 未再用 → 共享借用结束；Rust 允；R10 拒）；
- **dead method** `o2.bump(1); a[0].r.bump(o2.a)`（方法借用结束；Rust 允；R10 拒）。
- **保持拒（rustc 拒）**：`o` 活跃（`a[0].r.bump(p.b); let y = o.s.a` → Rust E0503）；`for i { a[0].r.bump(p.b) }`（E0503）；X1/X2/X5/X6/X7；Vec X1–X7；AR3/AR15；D13；`p.b + o.i`。
- **保守 FP（→R12+）**：`let x = &o; a[0].r.bump(o.i); let y = x.i`（共享借用持有者 x 活跃；Rust 共享+读允，Man 活跃借用一律计 → 拒）；循环内使用的持有者保守视为跨回边活跃。

## 2. 修（`crates/l-mir/src/lower.rs` R21）
- `scan_fn_borrows` 重写为 `PersistScan`（持久借用记录 + NLL 近似活跃性）：`let` 初始化/赋值的借用归持有者；方法实参借用归接收者根（裸局部接收者归该局部）；自由函数实参归当前持有者或首参裸局部容器；方法接收者借用与其它临时借用忽略；记录 `last_use`（Local 出现最大 `span.end`）与 `loop_used`（循环体内出现/声明）；match/closure/asm/format 等未支持表达式 → `borrow_scan_disabled`（回退 R10 保守）。`FnBuilder` 增 `borrow_persistent`/`borrow_last_use`/`borrow_loop_used`/`borrow_scan_disabled`。
- `plain_ok`：**数组接收者**用持有者活跃性——根 `r` 的持久借用中持有者活跃（持有者==接收者根 / `loop_used` / `last_use > 调用接收者起点`）的计数减去当前实参借用（`arg_bcounts`）后须为 0；**Vec 接收者**仍用 R10 上界（`borrow_all_counts`，不做持有者活跃性；避免 `&mut Vec` 别名/嵌套容器下漏计 → VX1/VX2/VX5/Z11 保持拒）。
- 缓存 `borrow_all_counts`（原 `scan_arg_borrows_block` 全函数借用根计数）供 Vec 分支；未支持表达式 → `borrow_all_scan_disabled`。
**不改**：IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）；Vec X3/X4 仍拒（D231）；Z3/Z4 已允；S7 保持允；R25–R29/重借用/字段引用读；B7-R3；R22/R23/R21；R19/R20/R13–R18；`checks` 406；诊断码 102。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B9-R10 | B9-R11 | rustc |
|---|---|---|---|
| F_FN2 `o=W(&mut p,…); a=…; a[0].r.bump(p.b)`；F_FN3 同 `&mut p`；dead shared `let x=&o; a[0].r.bump(o.i)`（x 未用）；dead method `o2.bump(1); a[0].r.bump(o2.a)` | **拒（FP）** | **允** | 允 |
| G1/G4/G5/G8b/G9b/G10–G13/FN5/FN6；`for i { a[0].r.bump(o.i) }` | 允 | 保持允 | 允 |
| `o` 活跃 `a[0].r.bump(p.b); let y=o.s.a`；`for { a[0].r.bump(p.b) }`；`p.b + o.i`；X1/X2/X5/X6/X7；D13/X1s；Vec X1–X7；AR3/AR15；T3/T4/O3/V1–V3/Q1/Q3–Q7/MA11 | 拒 | **保持拒** | E0503/E0499/E0502 |
| R7–R10 全部允许/拒用例（含 G2/G3/G6/G7） | — | 保持一致（`borrow_soundness` 141/141） | 允/拒一致 |
| **保守 FP（R11 边界；B9-R12 已修→允）**：`let x=&o; a[0].r.bump(o.i); let y=x.i`（共享持有者活跃；Rust 允） | 拒 | 拒（保守） | 允 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b9r11.json`；sha `9B52E9B2…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `dead_borrow_holder_liveness_allowed_and_shared_live_fp_boundary`（**5 允 + 4 拒**）：允 F_FN2/F_FN3/dead shared/dead method/`for` 无关根；拒 `o` 活跃读、`for` 借用根、`p.b + o.i`、活跃共享借用（FP→R12+）。
- R10 `unrelated_root_args_allowed_and_liveness_fp_boundary` 四例旧 FP 拒绝 → **允**（`b9r11_*_allowed`）；测试注释更新。
- `borrow_soundness` 140→**141**；总测试 1872→**1873**（1877/6/1871/1873）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 141/141；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 141/checks 406）。
- 探针：`%TEMP%\b9r11b-probe`（A_FN2/FN3/dead shared/dead method/G1/G8b/G13/for unrelated；R_X*/R_VX*/R_AR*/R_D13/R_mixed/R_owner_alive/R_shared_used_after/R_for_borrowed_arg）；rustc 对照 `%TEMP%\b9r11-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `02:05:59–02:19:26`（约 807s ≈13.5min；日志完整 `QUALITY GATE PASSED`；1873 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0；开跑 HEAD `25d6e991`；门期间无新提交（HEAD 保持 `25d6e991`）；B9-R11 只跑 CI；后台包装进程在日志完成后未退出，已 `job_kill`（无 cargo/rustc/lanc/qemu 残留进程））**。
- CI：**`25d6e991` CI run `51987157446` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B9-R11 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v55 82/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；closed 67；P0 44/41 闭**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246；不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS（verify `6a0d9dcd`；independent P33j/终稿 `965e2fb8`；无 B9 遗留 OPEN P0）**；**P34=B9 R11–R20 启动（task-99/100/101；R11 WIP；R12–R20 待）**；**array X3/X4 已收口（R7）；动态下标 RB4 已收口（R8）；字段读下标无关根放行（R9）；无关根实参 R10 已修；死亡借用根 F_FN2/F_FN3/dead shared/dead method R11 已修；活跃共享借用 R12 已修；Vec 共享+读/循环持有者 FP→R13+**；**B8/P32 归档（R22–R29；R30–R31 未跑；P32 终稿 R22–R29；task-90/91 completed）**；B8 归档 29/40；B7 归档 29/40；**B9 11/40（`25d6e991` 提交/门约 807s/1873/CI `51987157446` success/回填）**；**D178** C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- **R11 修**：F_FN2/F_FN3/dead shared/dead method 允（Rust 允）；G1/G4/G5/G8b/G9b/G10–G13/FN5/FN6 保持允；X1/X2/X5/X6/X7、D13、Vec X1–X7、AR3/AR15、`o` 活跃、循环内借用根、`p.b + o.i` 保持拒；Vec 分支回退 R10 上界（避免 `&mut Vec` 别名/嵌套容器漏计；R11 曾因 Vec 用持有者活跃性导致 `mr[0].r.bump(p.b)`/Z11 变允，已修）。
- **保守 FP**：**活跃共享借用** `let x=&o; a[0].r.bump(o.i); let y=x.i`——**B9-R12 已修（借用种类区分→允）**；R11 当时活跃借用一律计→拒；R11 后剩余 FP 为 Vec 共享+读/循环内可变持有者（→R13+）；holder 路径级 liveness（o.r 死亡但 o.s 活跃；Rust E0503，R11 拒一致）；其余 R7–R10 FP 边界保留。
- IR-78/IR-79/IR-80/IR-81/IR-82 保持 CLOSED_BY_REVIEW（不重开）；S7 保持允；R25–R29 保持；B9-R1–R10 回归保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R11 未 clean/未独立复核**（`25d6e991` 门约 807s/1873/CI `51987157446` success/回填）；**P34 R11–R20：R11 完成、R12–R20 待；P34 复核/终稿待**。
