# B9-R22（IR-83 残留——裸局部含 `&mut` 聚合移出后源再用 → 拒；合法移动/移动链/闭包保持；P35=B9 R21–R30）——2026-12-27

> **状态**：实现/测试完成；门/CI 回填 §6；**D284：R21 verify `8532d40b` + R21 clean 由 Lead 记；6 真 FN 收口；4 保守 FP（`sa.w.inner`/`sa.w`/`w2.inner`/`let h=t.0`→R22+）；5 残留 FN→R22+；更正 `sa.w=t.0` 非 FP；IR-83 保持 OPEN、不新开 IR；v56 不变**；**D283：B9-R21 收口 21/40（`968b7b7c`/回填 `70a53ce5`；门 905.3s/1883 PASS；CI `52029651798` success 4/4 attempt1；borrow 151；P35a `9e5fe4c9`；verify R21 `8532d40b`）**；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；**B9 21/40；B9-R22 WIP→本报告收口**；**P35=B9 R21–R30（R21 完成；R22 本轮；R23–R30 待）**；**B9-R22 未 clean/未独立复核**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS**；**P34=B9 R11–R20 收口 10/10（终稿 `c2c632e2`；verify 354 checks）**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；D179/D180；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs`（+`check_aggregate_move_uses`） + `crates/l-mir/src/verify.rs`（`rvalue_used_locals`/`used_locals` pub）+ `crates/l-mir/src/lib.rs`（re-export） + `crates/lanc/tests/borrow_soundness.rs`；测试 **1883→1884**；`borrow_soundness` 151→**152**；`checks` 406 不变；诊断码 102。

## 1. 背景/目标（B9-R22；基线 B9-R21 `968b7b7c`；**IR-83 残留**）
R21 已保守收口「投影来源（元素/字段/元组/实参）复制含 `&mut` 嵌套聚合」；**IR-83 残留**：
`let h: W2 = w2`、`O2(w2)`、`(w2, 1)` 把**裸局部**含 `&mut` 聚合按值移出后，源局部旧仍可再用 → 与副本形成两个独占别名（rustc E0382；`let h: W2 = w2; h.inner.r.bump(1); w2.inner.r.bump(1)` 旧 exit 0）。
R22 目标：实现**裸局部聚合移动-使用跟踪**——移出后源视为已移动；再使用源（字段读/写/借用/移出/return/链式再用）→ 拒；合法移动（源此后不再用）、移动链（`a=b; c=a`）与闭包 env 捕获保持。
（Lead P35a/D284 记 5 残留：裸局部 W2/Wn 源再用 E0382；`o.w=sa.arr[0].inner` E0508；`o.w=w` E0382；`a[0]=sa.arr[0].inner` E0508；独立根裸 Wn E0382。R22 覆盖前两项——裸局部 W2/Wn 移动后源再用；**字段/元素为目标的 3 项残留 → R23+**。）

## 2. 修（`crates/l-borrow/src/check.rs` R22；`crates/l-mir` 小改）
- `l-mir/src/verify.rs`：`used_locals` 与新增 `pub fn rvalue_used_locals(rv: &Rvalue) -> Vec<l_hir::LocalId>` 公开（复用既有全 Rvalue 遍历，避免漂移）；`l-mir/src/lib.rs` re-export。
- `check.rs` 新 `check_aggregate_move_uses(f, types, diags)`（在 `check_closure_mut_capture` 之后调用）：
  - 顺序扫描语句；`Rvalue::Use(src 裸局部)` 或 `Rvalue::Aggregate` 字段为裸局部、类型含 `&mut` 聚合（`ty_agg_contains_mut_ref`）、目标非闭包 env → 记源为「已移动」；
  - 其后任何使用（字段读/写/借用/实参/return/switch 判别/循环/链式再移出/again move）→ 拒「不能使用已移动的聚合（`…`）：含 `&mut` 引用；移动/复制后源不可再用」/「再次移动」；
  - 目标裸局部重初始化（`a = b`、`c = a` 的目标）→ 重新存活；闭包 env/闭包值、字段到字段移动 `sa.a = sb.a`、内部临时保持既有语义。
- 不改：R21 规则（投影来源复制拒 + 其保守 FP）；IR-83 不关闭；不新开 IR；诊断码 102；`checks` 406。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R22 前 | R22 后 | rustc |
|---|---|---|---|
| `let h: W2 = w2; h.inner.r.bump(1); w2.inner.r.bump(1)`；`let o = O2(w2); …; w2…`；`let t=(w2,1); …; w2…` | 允（FN 别名） | **拒**（使用已移动源） | E0382 |
| `let h = w2; w2.inner.r.a`（读）、`w2.inner.r.a = 9`（写）、`return w2.inner.r.a`、`a=b; *b.a=9`（链源再用） | 允（FN） | **拒** | E0382 |
| `let h = w2; let o = O2(w2)`（同一源二次移出） | 允（FN） | **拒**（再次移动） | E0382 |
| `let h: W2 = w2; h.inner.r.bump(1)`（合法移动，源不再用）；`let o = O2(w2); o.w.inner.r.bump(1)`；移动链 `a=b; c=a; *c.a=9` | 允 | **保持允** | 允 |
| `let w: Wn = Wn(&mut p,&mut q); let h = w; h.r.bump(1)`（合法 Wn 移动） | 允（旧 conflict 已消） | **允**；源再用 → **拒** | 允 / E0382 |
| 闭包 env 捕获（`w` 捕获后仍可 `*w.r=6`）/闭包值/字段到字段移动/`O12(w)`/移动链 | 允 | 保持（`borrow_soundness` 152/152） | 允 |
| R7–R21 全部允许/拒用例、R21 保守 FP | — | 保持一致 | — |

## 4. 边界（诚实）
- **更正（P35b 实测；D285/D286）**：§4 原列「② 字段目标 ← 裸局部 `o.w = w`（源再用 E0382）」为残留——**实测 R22 已拒**：`sa.w = w`（W2）、`sa.arr[0] = w`、`sa.w.inner = w`（Wn）源再用时 R21 0→R22 1（Rust E0382）；move 跟踪对 `Use` 源生效、与目标是否投影无关，故 ② 实际已收口。R22 后仅残留 **①③ 元素来源 → 字段/元素目标**（`sa.w = sa.arr[0]`、`sa.arr[0] = sa.arr[1]` 等；E0508）→ R23 收口。
- **R22 收口（IR-83 残留 2/5）**：裸局部含 `&mut` 聚合（`W2`/`Wn`）移出后源再用 → 拒；合法移动、移动链、闭包 env 保持。**IR-83 保持 OPEN（未关闭）**。
- **仍残留（→R23+；IR-83 边界）**：① 字段目标 ← 元素来源 `o.w = sa.arr[0].inner`（rustc E0508）；② 字段目标 ← 裸局部 `o.w = w`（源再用 E0382）；③ 元素目标 ← 元素来源 `a[0] = sa.arr[0].inner`（E0508）。R22 的移动跟踪只覆盖**裸局部目标**与**聚合字面量字段**，未覆盖字段/元素目标赋值。
- **保守 FP（→R23+）**：路径不敏感的顺序扫描——某分支移出、另一分支使用（互斥路径）可能被拒；分支/循环内移动后的 join 使用按线性顺序近似；R21 的 4 FP 保持；`let h: Wn = w` 现合法移动；`sa.w=t.0` 非 FP（D284 更正）。
- 无其它新 FP/FN；R7–R21 全部保持；`borrow_soundness` 152/152；`checks` 406；17 套件全绿；R-12 11/11；示例 19 正确。

## 5. 测试
- 新增 `aggregate_move_use_after_move_rejected_r22`（**3 允 + 7 拒**）：拒 let/聚合移出后使用源、读/写已移动字段、tuple 移出复用、移动链源再用、二次移出；允合法 let 移动、聚合移动、移动链。
- R7–R21 测试保持；新增仅本测试。
- `borrow_soundness` 151→**152**；总测试 1883→**1884**（1888/6/1882/1884）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 152/152；`l-borrow` 6/6；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 152/checks 406）。
- 探针：`%TEMP%\b9r22-probe`（R22_use_moved_after_let/after_agg/read_moved_field/write_moved_field/use_moved_tuple/move_chain_use_source/double_move/return_moved；A22_legal_move_let/legal_move_agg/move_chain；R22_wn_legal_move/wn_use_after_move）；rustc 对照（R21 探针：`copy_local_w2_alias` E0382；`copy_elem_unused`/`copy_local_array_elem` E0508；`copy_field_unused`/`copy_w2_field_unused`/`copy_tuple_move`/`aggregate_arg_bare` exit 0）。

## 6. 全量门/CI（回填）
- 全量门：**通过：尝试1 `08:37:48–08:52:02`（850.7s ≈14.2min；exit 0；1884 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；contract-all warn=1（0 fail；诊断码 102/属性/关键字/CLI PASS；docs/格式 Step PASS）；孤儿 0）**；开跑 HEAD `57d4ac22`；门期间无新提交（HEAD 保持 `57d4ac22`）；B9-R22 只跑 CI。
- CI：**`57d4ac22` CI run `52032601148` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`；attempt1）**；release 未触发；**B9-R22 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **IR-83 [P0] OPEN（D282；v56 83/OPEN 8：P0 4 IR-01/02/03/83；P2 4；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；closed 67；P0 45/41 闭；不变；不新开 IR）**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS**；**P34=B9 R11–R20 收口 10/10（终稿 `c2c632e2`；verify 354 checks；R20 clean）**；**P35=B9 R21–R30（R21 完成/clean；R22 本轮；R23–R30 待）**；**array X3/X4 已收口（R7）；动态下标 RB4 已收口（R8）；字段读下标无关根放行（R9）；无关根实参 R10 已修；死亡借用根 R11 已修；活跃共享借用 R12 已修；Vec 共享+读 R13 已修；结构兄弟字段 R14 已修；同字段名跨数组字段 R15 已修；Vec 死亡可变持有者 R16 已修；字段引用链兄弟区 `&mut` R17 已修；嵌套兄弟字段 R18 已修；下标后嵌套兄弟字段 `&mut` R19 已修；深层兄弟/写兄弟矩阵锁定 R20；含 `&mut` 嵌套聚合复制出地点 R21 保守部分收口（IR-83 OPEN）；裸局部聚合移出后源再用 R22 收口（IR-83 残留 2/5；仍 OPEN）**；**B8/P32 归档（R22–R29；R30–R31 未跑）**；B8 归档 29/40；B7 归档 29/40；**B9 22/40**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；无发布；L2。

## 7. 边界（诚实）
- **R22 性质**：IR-83 残留收口（裸局部 W2/Wn 移出后源再用；合法移动/移动链/闭包保持）；**IR-83 保持 OPEN**；字段/元素目标 3 项残留 → R23+；路径不敏感顺序扫描 → 分支互斥 FP 可能（R23+）；R21 4 FP 保持；不自行关闭 IR、不新开 IR、不宣称 v57；不重开 verify/P34；不代签。
- R7–R21 全部保持；`borrow_soundness` 152/152；`checks` 406；R-12 11/11；示例 19 正确；clippy 通过；evidence OK（B2 152/checks 406）。
- IR-78/IR-79/IR-80/IR-81/IR-82 保持 CLOSED_BY_REVIEW（不重开）；S7 保持允；R25–R29 保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R22 未 clean/未独立复核**（`57d4ac22` 门 850.7s/1884/CI `52032601148` success/回填）；**IR-83 保持 OPEN（D282；未关闭）**；**P35=B9 R21–R30（R21 完成/clean；R22 完成；R23–R30 待；P35 复核/终稿待）**；**B9-R23–R40 待**。

## Lead correction（D285；P35b/R22 复核）

- **§4 残留②过保守/不准确**：`o.w=w`（及 `sa.arr[0]=w`、`sa.w.inner=w`）R22 **实际已修**（R21 0→R22 1；P35b 实测）；不应列为残留。**仍残留**：① 字段/元素目标 ← 数组元素来源（`sa.w=sa.arr[0]`、`sa.arr[0]=sa.arr[1]`、跨局部；Rust E0508）；③ 元素目标 ← 元素来源（`a[0]=sa.arr[0].inner`；E0508）→R23+。
- **P35b 新 FN（同族；→R23+）**：(A) 调用实参移动未跟踪（`take_w2(w2); w2...`；E0382）；(B) 条件/循环重初始化清 moved 过宽（`if c { w2=W2(...) } w2...`/`while ...`；E0382）；`if c { let h=w2 } else { w2... }` 为路径不敏感保守 FP。
- **IR-83 保持 OPEN、不新开 IR**；R22 未 clean（P35b 报告/verify R22 待）；R23+ 覆盖 A/B+①③+move 路径敏感；R21 4 FP 保持；v56 不变。
