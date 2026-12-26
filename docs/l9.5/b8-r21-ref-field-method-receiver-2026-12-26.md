# B8-R21（`&mut` 引用字段的方法接收者自动重借用——**lowering 修复 FP；不新增 P0/IR**）——2026-12-26

> **Lead correction（B9-R4，2026-12-26）**：§4 S4「`w.r.a = 9`（`let mut w` 与否均可）」不实——B8-R21–B9-R3 实现要求 `let mut w`（不可变 w 报 `这个变量没有用 let mut 声明`；FP）；**B9-R4 已修复**（`place_mutability` Field/Index + `behind_shared`；现 `let mut w` 与否均可；s: &W 的 `s.r.a = 9` 仍拒）；见 `b9-r4-ref-field-assign-mut-2026-12-26.md`/P-256。


> **状态**：实现/测试完成；门/CI 回填 §5；**D216 暂停令（用户 2026-12-26 16:16「让所有ai本轮结束后先暂停」）**：**B8 R21 收尾/回填后暂停；R22–R40 不启动**；**B8 R1–R20 已收口；R21 本轮收口 → 21/40**；B7 归档 29/40；P30 R24–R29 复核/verify 收尾后暂停；docs WIP 不提交；恢复需用户明确指令；**v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6–R9 为边界收口（FP 修复）；R10 为 R27/R1 边界收口（FN 修复）；R11 为 R8 边界收口（FP 修复）；R12 为 R8/R24 边界收口（FN+FP 修复）；R13–R15 为 R27 边界收口（FP 修复）；R16–R18 为 R13 边界收口（FP+FN/FP 修复）；R19–R20 为赋值求值序边界收口（FP 修复）；R21 为 `&mut` 引用字段方法接收者边界收口（lowering 修复 FP；均不新增 P0/IR）；`0215873d` 提交/门 859.8s/1852/CI `51921479878` success/回填；B8-R21 未 clean/未独立复核**；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R21 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-mir/src/lower.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1851→1852**；`borrow_soundness` 119→**120**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B8-R21；B8-R20 `cb156138` 代码；rustc 1.100.1 对照）
方法接收者是结构体里的 `&mut` 引用字段（`w.r.bump(..)`；`w.r: &mut Pair`）时，Rust 对方法接收者**自动重借用** `&mut *w.r`（不是把 `&mut` 按值复制出来）；旧 lowering 直接 `copy w.r` → `check_mut_ref_copy_out` 报「不能把 `&mut` 引用（`w.r`）按值复制出来」→ FP：
```man
let mut w: W21 = W21(&mut p, &mut q)
let v: i64 = w.r.bump(1i64)   // S2：旧 exit 1（FP；rustc 允：方法接收者自动重借用 &mut *w.r）
```
- **FP（旧 exit 1；rustc 允）**：S2 `w.r.bump(1)`；S5/R1 `w.r.bump(w.r.b + 1)`；R3 `w.r.add_mut(&mut *w.s)`；R4 `let s=&w; w.r.bump(s.r.b + 1)`。
- **允许（确认；rustc 允）**：S1 `w.r.a` 读；S3 显式 `&mut *w.r`；S4 `w.r.a = 9`（`let mut w` 与否均可）；B1 Box 复合自读；B3 `let s:&Box<_>=&b; b.bump(s.a+1)`；B4 `let q=&mut b.a; *q + b.b`。
- **保持拒（rustc 拒）**：R2 `w.r.bump(p.b + 1)`（E0503：经原地点读）；X1 `w.r.add_mut(&mut *w.r)`（E0499）；X2 `let r=&mut *w.r; r.bump(p.b+1)`（E0503）；X3 `w.r.add_mut(&mut p)`（E0499）；B2 `let q=&mut b.a; b.bump(*q+1)`（Box 整体解引用 E0499）。
- **已知残留 FP（rustc 允、本实现仍拒；候选 R22，暂停期间不启动）**：S6 `w.r.b + p.b`（经 `&mut` 引用字段读后读根；R11 仅剥离 `*h` 形）。
- 根因：`HirExprKind::MethodCall` Static 分支 `already = recv.ty == Some(recv_ty)` 为真时直接 `lower_operand(recv)` = `copy w.r`；对带投影地点复制 `&mut` 被 B7-R7 `check_mut_ref_copy_out` 拒；方法接收者应重借用。

## 2. 修（`crates/l-mir/src/lower.rs`，MethodCall Static 分支）
- 当 `already` 且 `recv_ty` 为 `&mut` 引用（`TyData::Ref { mutable: true, .. }`）且接收者 `try_place(recv)` 带投影（字段/下标/解引用）→ 给 place 追加一层 `Deref { ty: self_ty }`，发射 `_t = ref mut <place>` 临时（`stmt_dead.push(tmp)`），以 `Operand::Copy(_t)` 作接收者实参（与显式 `let r=&mut *w.r; r.bump(..)` 同形；S3 已有路径）。
- 局部 `&mut` 变量（无投影）仍直接传（既有 R6/B5 语义）；`&` 字段/方法不变；非接收者的 `&mut` 字段复制仍由 B7-R7 拒。
**不改**：check.rs（本轮仅 lowering）；R1–R29/B8-R1..R20 既有语义；`checks` 406；诊断码 102；R13/R14 保留窗口；R15 trait impl；R16/R17/R18 方法两阶段；R19/R20 赋值/复合赋值；R28/R2 闭包；R6 重赋值；R3/R4/R5 容器。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B8-R20 | B8-R21 | rustc |
|---|---|---|---|
| S2 `w.r.bump(1)`；S5/R1 `w.r.bump(w.r.b+1)` | 拒（FP） | **允** | 允 |
| R3 `w.r.add_mut(&mut *w.s)`；R4 `let s=&w; w.r.bump(s.r.b+1)` | 拒（FP） | **允** | 允 |
| R2 `w.r.bump(p.b+1)`；X1 `w.r.add_mut(&mut *w.r)`；X2；X3 | 拒 | 拒（保持） | E0503/E0499 |
| B2 `let q=&mut b.a; b.bump(*q+1)` | 拒 | 拒（保持） | E0499 |
| S1/S3/S4/B1/B3/B4 | 允 | 允（确认） | 允 |
| S6 `w.r.b + p.b` | 拒 | 拒（**残留 FP**；候选 R22） | 允 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b8r21.json`；sha `8D43784A…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `ref_field_method_receiver_auto_reborrow_allowed`（**4 允 + 4 拒**）：S2/S5/R4/R3 允；R2/X1/X2/B2 拒。
- `borrow_soundness` 119→**120**；总测试 1851→**1852**（1856/6/1850/1852）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 120/120；`nll` 2/2；`l-mir` 单测 53/0；`method_receiver` 9/9；`nll_driver` 3/3；`closure_owned_capture` 7/7；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 120/checks 406）。
- 探针：`%TEMP%\b8r21-probe`（S1–S6、B1–B4、R1–R4、X1–X3、P1–P12）；rustc 对照 `%TEMP%\b8r21-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `16:24:55–16:39:19`（859.8s ≈14.3min；exit 0；1852 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `0215873d`；门期间/门后他人 docs-only 提交（D217/D218 教程/状态）未改代码；B8-R21 只跑 CI。
- CI：**`0215873d` CI run `51921479878` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R21 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。**D216 暂停：R21 收尾/回填后停；R22–R40 不启动。**
- **v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68..77 候选**；**R6–R21 为边界收口（不新增 P0/IR；R21 残留 S6 候选 R22）**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **D216 暂停令**（用户 2026-12-26 16:16）：**B8 R21 收尾/回填后暂停；R22–R40 不启动；恢复需用户明确指令**；B7 归档 29/40；P30 R24–R29 复核/verify 收尾后暂停；docs WIP 不提交；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R21 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B8-R21 只在**方法接收者**（`already` 且目标 `&mut self`）为**带投影地点**时自动重借用 `&mut *place`；非接收者的 `&mut` 字段复制仍拒（B7-R7 不变）；局部 `&mut` 接收者直传不变；`&` 字段方法不变；Box 字段借用+方法仍按 E0499 拒（B2）；经原地点读/同一引用两次仍拒（R2/X1/X2/X3）；**S6 `w.r.b + p.b` 仍拒（已知残留 FP；候选 R22；暂停期间不启动）**；R19/R20 赋值/复合赋值、R16/R17/R18 方法两阶段、R13/R14 保留窗口、R15 trait impl 保持；R8–R12 语义保持；R28/R2 闭包边界；R6 重赋值；R3/R4/R5 容器；R1 数组元素路径精度；含 &mut 的 Vec 聚合/共享聚合等既有边界不变；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R21 未 clean/未独立复核**。
