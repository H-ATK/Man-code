# B9-R17（字段引用链兄弟区 `&mut`——`sa.w.r.add_mut(&mut *sa.arr[0].r)` 与反向放行；同字段/同元素/跨索引/借根仍拒；B7-R3 容器整体借用保持；无新 IR；P34=B9 R11–R20）——2026-12-27

> **状态**：实现/测试完成；门/CI 回填 §6；**D267：B9-R16 收口 16/40（`8abe93ea`/回填 `d7e364e7`；门 779.8s/1878；CI `52004571143` success 4/4；borrow 146；Vec 死亡可变持有者放行；w→arr `&mut` FP→R17+；无新 IR/FN；P34f `4e0f1542`；verify R16 待）；B9-R17 WIP；v55 不变；不预判 v56**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246）**；**P33=B9 R1–R10 收口归档 10/10 PASS（verify `6a0d9dcd`；independent P33j/终稿 `965e2fb8`）**；**P34=B9 R11–R20（task-99/100/101；R11–R17 完成；R18–R20 待；P34a–P34f 已入库）**；**B9-R17 未 clean/未独立复核**（P34 R11–R20 待复核/终稿；按批）；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/lib.rs` + `crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1878→1879**；`borrow_soundness` 146→**147**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B9-R17；基线 B9-R16 `8abe93ea`；rustc 1.100.1 对照）
接收者 `sa.w.r`（`&mut` 字段）自动重借用把借用事实挂到根 `p3`、祖先 `sa`（来源路径 `[Field w, Field r]`）；实参 `&mut *sa.arr[0].r` 新借用 root=`sa`、path 首段 `Field(arr)`。B7-R3「容器整体借用 vs 元素借用」按 `fd.ancestors.first() == Some(&new.root)` 判冲突 → 兄弟字段 `&mut` 被保守拒（FP；D262/D264/D267 记 w→arr &mut FP→R17+）：
- `sa.w.r.add_mut(&mut *sa.arr[0].r)` / `&mut *sa.arr[0].s`（Rust 允；R16 拒）；
- `sa.arr[0].r.add_mut(&mut *sa.w.r)` / `&mut *sa.w.s`（Rust 允；R16 拒）；
- `sa.w.r.add_mut(&mut *sa.w.s)`、`sa.arr[0].r.add_mut(&mut *sa.arr[0].s)`（Rust 允；R16 拒）。
- **保持允（rustc 允）**：`sa.arr[0].r.add_mut(&mut *sa.arr[2].r)` 越界非本；`sa.arr[0].r.add_mut(&mut *sa.arr2[0].r)`（R15）、`sa.w.r.bump(sa.arr[0].r.b)` / 反向（R14/R15）。
- **保持拒（rustc 拒）**：`sa.w.r.add_mut(&mut *sa.w.r)`（E0499 同字段）；`sa.arr[0].r.add_mut(&mut *sa.arr[0].r)`（E0499 同元素）；`sa.arr[0].r.add_mut(&mut *sa.arr[1].r)`（E0499 跨索引）；`sa.arr[0].r.bump(p.b)`（E0503）；`sa.w.r.bump(p3.b)`（E0503）；`sa.w.r.add_mut(&mut p3)`（E0499）；**B7-R3 容器整体借用/替换**（`&sv`/`&sv.v`/`sv.v = …`/`sv = …`；回归）；B9-R2 S7/S7d/S7g 保持；R11–R16 全部。
- **保守 FP（→R18+）**：本轮未发现新 FP（w→arr &mut 收口）；R7–R16 其余边界保留。

## 2. 修（`crates/l-borrow/src/{lib.rs,check.rs}` R21）
- `Borrow` 增 `origin: Vec<Segment>`：经祖先字段引用链解析到根时，记录从祖先到被引用点的路径（Deref 前；`Borrow::new` 默认空）。在事实解析 `hb` 分支（`check.rs` L3312 区）`b.origin = b.path[..dpos].to_vec()`。
- B7-R3 条件增 `origin_disjoint`：新借用 `path.first()` 与既有事实 `origin.first()` 均为 `Segment::Field` 且字段名不同 → 不同字段兄弟区，不冲突；否则按原 B7-R3。
**不改**：IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）；Vec X3/X4 仍拒（D231）；Z3/Z4 已允；S7 保持允；R25–R29/重借用/字段引用读；B7-R3；R22/R23/R21；R19/R20/R13–R18；`checks` 406；诊断码 102。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B9-R16 | B9-R17 | rustc |
|---|---|---|---|
| `sa.w.r.add_mut(&mut *sa.arr[0].r)` / `&mut *sa.arr[0].s`；`sa.arr[0].r.add_mut(&mut *sa.w.r)` / `&mut *sa.w.s`；`sa.w.r.add_mut(&mut *sa.w.s)`；`sa.arr[0].r.add_mut(&mut *sa.arr[0].s)` | **拒（FP）** | **允** | 允 |
| `sa.arr[0].r.add_mut(&mut *sa.arr2[0].r)`（R15）；`sa.w.r.bump(sa.arr[0].r.b)` / 反向（R14/R15） | 允 | 保持允 | 允 |
| `sa.w.r.add_mut(&mut *sa.w.r)`（E0499 同字段）；`sa.arr[0].r.add_mut(&mut *sa.arr[0].r)`（E0499 同元素）；`add_mut(&mut *sa.arr[1].r)`（E0499 跨索引）；`bump(p.b)`（E0503）；`sa.w.r.bump(p3.b)`（E0503）；`sa.w.r.add_mut(&mut p3)`（E0499） | 拒 | **保持拒** | E0499/E0503 |
| B7-R3 容器整体借用/替换（`&sv`、`&sv.v`、`sv.v = …`、`sv = …`）；B9-R2 S7/S7d/S7g；R11–R16 全部允许/拒用例 | — | 保持一致（`borrow_soundness` 147/147；l-borrow 6/6） | 允/拒一致 |
| **保守 FP（→R18+）**：本轮未发现新 FP；R7–R16 其余边界保留 | — | — | — |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b9r17.json`；sha `09EB78C3…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `sibling_field_mut_borrow_origin_disjoint`（**9 允 + 6 拒**）：允 w↔arr / w↔w.s / arr→arr.s / arr→arr2 / 跨字段读；拒同字段 w→w.r、同元素、跨索引、借根 p、w 根 p3、`add_mut(&mut p3)`。
- R14/R15 测试：两处 `b9r14_fp_w_mut_arr_rejected` / `b9r15_fp_w_mut_arr_rejected` 移除（改为 R17 允）；注释更新（w→arr 已修）；R11–R16 保持。
- `borrow_soundness` 146→**147**；总测试 1878→**1879**（1883/6/1877/1879）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 147/147；`l-borrow` 6/6；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 147/checks 406）。
- 探针：`%TEMP%\b9r17-probe`（A17_w_mut_arr/arr_mut_w/w_mut_arr_s/arr_mut_w_s/w_mut_w_s/arr_mut_arr_s/arr_mut_arr2/w_bump_arr/arr_bump_w；R17_w_mut_w_r/arr_mut_self/arr_mut_other/w_root_p3/borrowed_p/w_mut_arr_root_p3）；rustc 对照 `%TEMP%\b9r17-rust`（w_mut_arr/arr_mut_w/w_mut_arr_s/arr_mut_w_s/w_mut_w_s/arr_mut_arr_s/w_bump_arr/arr_bump_w 允；w_mut_w_r E0499）。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `04:52:29–05:05:24`（771.4s ≈12.9min；exit 0；1879 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；contract-all warn=2（0 fail；诊断码 102/属性/关键字/CLI PASS；非 R17 代码变更，未细列；docs/格式 Step PASS）；孤儿 0）**；开跑 HEAD `7b9c9458`；门期间无新提交（HEAD 保持 `7b9c9458`）；B9-R17 只跑 CI。
- CI：**`7b9c9458` CI run `52007057496` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`；attempt1）**；release 未触发；**B9-R17 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v55 82/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；closed 67；P0 44/41 闭**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246；不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS（verify `6a0d9dcd`；independent P33j/终稿 `965e2fb8`；无 B9 遗留 OPEN P0）**；**P34=B9 R11–R20 启动（task-99/100/101；R11–R17 完成；R18–R20 待；P34a–P34f 已入库）**；**array X3/X4 已收口（R7）；动态下标 RB4 已收口（R8）；字段读下标无关根放行（R9）；无关根实参 R10 已修；死亡借用根 R11 已修；活跃共享借用 R12 已修；Vec 共享+读 R13 已修；结构兄弟字段 R14 已修；同字段名跨数组字段 R15 已修；Vec 死亡可变持有者 R16 已修；字段引用链兄弟区 `&mut` R17 已修；w→arr &mut 收口**；**B8/P32 归档（R22–R29；R30–R31 未跑；P32 终稿 R22–R29；task-90/91 completed）**；B8 归档 29/40；B7 归档 29/40；**B9 17/40（`7b9c9458` 提交/门 771.4s/1879/CI `52007057496` success/回填）**；**D178** C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- **R17 修**：B7-R3 增 `Borrow.origin` 字段来源比较——新借用首段字段与既有事实来源首段字段不同 → 兄弟区不冲突（`sa.w.r` vs `sa.arr[0].r` 双向、`w.s`、`arr[0].s`）；同字段/同元素/跨索引/借根仍拒（E0499/E0503 对齐）；B7-R3 容器整体借用/替换、B9-R2 S7/S7d/S7g、R11–R16 全部保持；无新 FN（`origin` 仅在双方首段均为 Field 且不同时跳过；`origin` 为空/非 Field/同字段仍按原规则）。
- **保守 FP（→R18+）**：本轮未发现新 FP（w→arr &mut 收口）；R7–R16 其余边界保留。
- IR-78/IR-79/IR-80/IR-81/IR-82 保持 CLOSED_BY_REVIEW（不重开）；S7 保持允；R25–R29 保持；B9-R1–R16 回归保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R17 未 clean/未独立复核**（`7b9c9458` 门 771.4s/1879/CI `52007057496` success/回填）；**P34 R11–R20：R11–R17 完成、R18–R20 待；P34 复核/终稿待**。
