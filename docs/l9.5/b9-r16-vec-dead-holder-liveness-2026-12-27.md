# B9-R16（Vec 死亡可变持有者——`o=W(&mut p,…)` 未用后 `v[0].r.bump(p.b)` 放行；逃逸/被借/后续使用/容器别名仍拒；`w→arr &mut` FP→R17+；无新 IR；P34=B9 R11–R20）——2026-12-27

> **状态**：实现/测试完成；门/CI 回填 §6；**D264：B9-R15 收口 15/40（`f2757418`/回填 `fce62e43`；门 809.0s/1877；CI `52001846488` success 4/4；borrow 145；verify `2f67a01a` 44/44；同字段名跨数组字段互斥借用放行；w→arr &mut、Vec 死亡/循环可变持有者→R16+；无新 IR/FN；R14 1 diff 预期；R13–R1/B8/B7 0 diff；探针更正）；B9-R16 WIP；P34e `9ad29c0b` + 2A `639981b8` 已入库；R15 clean 确认；v55 不变；不预判 v56**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246）**；**P33=B9 R1–R10 收口归档 10/10 PASS（verify `6a0d9dcd`；independent P33j/终稿 `965e2fb8`）**；**P34=B9 R11–R20（task-99/100/101；R11–R16 完成；R17–R20 待；P34a/P34b/P34c/P34d/P34e 已入库）**；**B9-R16 未 clean/未独立复核**（P34 R11–R20 待复核/终稿；按批）；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-mir/src/lower.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1877→1878**；`borrow_soundness` 145→**146**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B9-R16；基线 B9-R15 `f2757418`；rustc 1.100.1 对照）
R13 起 Vec 分支仍用 R10 全量可变借用计数（`borrow_all_mut_counts`），不区分持有者是否已死 → `let o: W = W(&mut p,&mut q); let mut v=vec_new(); vec_push(v,W(&mut r3,&mut s3)); v[0].r.bump(p.b)` 中 `o` 未被使用（Rust 允：NLL 下 `o` 对 `p` 的借用已结束）被保守拒（FP；D262/D264 记 Vec 死亡/循环可变持有者 FP→R16+）：
- `v[0].r.bump(p.b)` / `p.b + q.b` / `v[0].r.add_mut(&mut p)`（`o` 未用；Rust 允；R15 拒）；
- `let y: i64 = o.s.a` 在调用**前**读（`o` 最后使用在前 → NLL 死；Rust 允；R15 拒）；
- 循环内调用而 `o` 未用（`o` 在循环外、循环后不用；Rust 允；R15 拒）。
- **保持拒（rustc 拒）**：`vec_push(v, o)`（移动 `o`，Rust E0503）；`let x=&o; … x.s.a`（借出 `o`，E0503）；`o.s.a` 在调用后读（`o` 活跃，E0503）；循环后读 `o.s.a`（E0503）；`mr=&mut v` 容器别名（`vec_push`/`mr` 逃逸）；`vec_push(v, W(&mut p,…))` 后 `v[0].r.bump(p.b)`（容器借入，E0503）；`v[0].r.bump(v[0].r.b)`（自读）；Vec 活跃可受/共享/跨字段等 R11–R13 全拒保持。
- **保守 FP**：`sa.w.r.add_mut(&mut *sa.arr[0].r)`（Rust 允；Man 借用检查器根 `sa` 借 `p3` 后再借 `sa` → 拒；**B9-R17 已修→允**）；其余 R7–R15 FP 边界保留。

## 2. 修（`crates/l-mir/src/lower.rs` R21）
- `PersistScan` 增 `escaped: HashSet<u32>`：`ps_expr` 增 `in_place`；裸局部（非字段/下标只读链基）出现于实参/`&`/`&mut` 操作数/返回/数组·元组元素/赋值目标根 → 逃逸（`&o` 操作数按非地点读；`*p`、字段/下标链按地点读）；`Assign`/`AssignOp` 根记逃逸。
- 去掉 Vec 的 `borrow_all_mut_counts`（FnBuilder 字段改为 `borrow_escaped`）；数组/Vec 统一 `plain_ok`：`live(h) = h == 接收者根 || escaped(h) || loop_used(h) || last_use(h) > call_pos`；`total = persistent[br==r && (need_mut || is_mut) && live(h)]`；`in_args = arg_bcounts`；`&mut` 访问仍与任何活跃借用冲突、只读只与活跃可变冲突（R12 语义保持）。
**不改**：IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）；Vec X3/X4 仍拒（D231）；Z3/Z4 已允；S7 保持允；R25–R29/重借用/字段引用读；B7-R3；R22/R23/R21；R19/R20/R13–R18；`checks` 406；诊断码 102。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B9-R15 | B9-R16 | rustc |
|---|---|---|---|
| `o=W(&mut p,&mut q)` 未用；`v[0].r.bump(p.b)` / `p.b+q.b` / `add_mut(&mut p)`；`let y=o.s.a` 在调用前；循环内调用且 `o` 未用 | **拒（FP）** | **允** | 允 |
| `vec_push(v,o)` 移动（E0503）；`let x=&o; … x.s.a`（E0503）；`o.s.a` 调用后读（E0503）；循环后读 `o.s.a`（E0503）；`mr=&mut v`（E0503）；`vec_push(v,W(&mut p,…))` 后 `v[0].r.bump(p.b)`（E0503）；`v[0].r.bump(v[0].r.b)`（自读） | 拒 | **保持拒** | E0503/E0502 |
| R7–R15 全部允许/拒用例（数组/Vec/结构兄弟/跨数组字段） | — | 保持一致（`borrow_soundness` 146/146） | 允/拒一致 |
| **保守 FP（→R17+）**：`sa.w.r.add_mut(&mut *sa.arr[0].r)`（Rust 允；根 sa 借用检查） | 拒 | 拒（保守） | 允 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b9r16.json`；sha `437F0830…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `vec_dead_holder_liveness_and_escape_conservative`（**5 允 + 7 拒**）：允死亡持有者读/二元/`&mut`、调用前读、循环内且未用；拒移动逃逸、借出逃逸、调用后读、循环后读、容器别名 `mr`、容器借入根、自读。
- R13 测试注释更新（Vec 死亡可变持有者未用 R16 已修；容器借入/逃逸/活跃仍拒）；R11/R12/R14/R15 保持。
- `borrow_soundness` 145→**146**；总测试 1877→**1878**（1882/6/1876/1878）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 146/146；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 146/checks 406）。
- 探针：`%TEMP%\b9r16-probe`（A16_vec_dead_owner/_i2/_mut、R16_vec_escaped_move/borrowed_owner/owner_alive/owner_read_before/mr_regress/loop_owner/dead_owner_self/loop_escaped）；rustc 对照 `%TEMP%\b9r16-rust`（dead_owner_no_use 允、dead_owner_mut_nouse 允、owner_read_before 允、loop_owner_nouse 允；owner_alive/escaped_move/loop_owner_used_after/borrowed_owner/mr_regress E0503；`let _=o` 使 Rust 视为使用→E0503）。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `04:31:08–04:44:11`（779.8s ≈13.0min；exit 0；1878 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=1）；孤儿 0）**；开跑 HEAD `8abe93ea`；门期间无新提交（HEAD 保持 `8abe93ea`）；B9-R16 只跑 CI。
- CI：**`8abe93ea` CI run `52004571143` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`；attempt1）**；release 未触发；**B9-R16 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v55 82/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；closed 67；P0 44/41 闭**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246；不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS（verify `6a0d9dcd`；independent P33j/终稿 `965e2fb8`；无 B9 遗留 OPEN P0）**；**P34=B9 R11–R20 启动（task-99/100/101；R11–R16 完成；R17–R20 待；P34a/P34b/P34c/P34d/P34e 已入库）**；**array X3/X4 已收口（R7）；动态下标 RB4 已收口（R8）；字段读下标无关根放行（R9）；无关根实参 R10 已修；死亡借用根 R11 已修；活跃共享借用 R12 已修；Vec 共享+读 R13 已修；结构兄弟字段 R14 已修；同字段名跨数组字段 R15 已修；Vec 死亡可变持有者 R16 已修；w→arr &mut R17 已修**；**B8/P32 归档（R22–R29；R30–R31 未跑；P32 终稿 R22–R29；task-90/91 completed）**；B8 归档 29/40；B7 归档 29/40；**B9 16/40（`8abe93ea` 提交/门 779.8s/1878/CI `52004571143` success/回填）**；**D178** C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- **R16 修**：Vec 可变借用改用持有者 NLL 近似 + 逃逸集合（裸局部出现/传参/借出/移动/赋值/返回 → 恒活跃）；`o` 未用/调用前读/循环内未用且循环后不用 → 死亡放行（Rust 允）；移动/借出/后续使用/容器别名/容器借入 → 拒（E0503 对齐）；数组逻辑统一（R11–R15 行为保持）；无新 FN（escaped 保守放大活跃；R11/R12/R13/R14/R15 全部测试 + mr/Z11 回归通过）。
- **保守 FP**：`sa.w.r.add_mut(&mut *sa.arr[0].r)`（Rust 允；Man 借用检查器根 sa 借 p3 后再借 sa → 拒；**B9-R17 已修→允**）；其余 R7–R15 FP 边界保留。
- IR-78/IR-79/IR-80/IR-81/IR-82 保持 CLOSED_BY_REVIEW（不重开）；S7 保持允；R25–R29 保持；B9-R1–R15 回归保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R16 未 clean/未独立复核**（`8abe93ea` 门 779.8s/1878/CI `52004571143` success/回填）；**P34 R11–R20：R11–R16 完成、R17–R20 待；P34 复核/终稿待**。
