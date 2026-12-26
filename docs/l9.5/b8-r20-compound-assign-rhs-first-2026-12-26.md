# B8-R20（R19 残留 A6 收口——**复合赋值先求值 RHS**；lowering 修复 FP；不新增 P0/IR）——2026-12-26

> **状态**：实现/测试完成；门/CI 回填 §5；**B8 R1–R40 重启（用户 2026-12-25 23:0x；B7 归档 29/40；R24–R28 批待 P30）**；**v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6–R9 为边界收口（FP 修复）；R10 为 R27/R1 边界收口（FN 修复）；R11 为 R8 边界收口（FP 修复）；R12 为 R8/R24 边界收口（FN+FP 修复）；R13–R15 为 R27 边界收口（FP 修复）；R16–R18 为 R13 边界收口（FP+FN/FP 修复）；R19–R20 为赋值求值序边界收口（FP 修复；均不新增 P0/IR）；`cb156138` 提交/门 938.0s/1851/CI `51918663137` success/回填；B8-R20 未 clean/未独立复核**；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R20 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-mir/src/lower.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1850→1851**；`borrow_soundness` 118→**119**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B8-R20；B8-R19 `28127bb7` 代码；rustc 1.100.1 对照）
复合赋值 `L op= RHS` 按 Rust 语义**先求值 RHS、再读旧值**：`let q=&mut z1; z1 += *q` 中 RHS 读穿 `*q` 后 q 借用结束，随后读旧值 z1 不再冲突 → rustc 允。R19 因 MIR 降为 `add(copy z1, copy q.*)`（lhs 先读）仍拒（R19 报告已知残留 A6）：
```man
let mut z1: i64 = 3i64; let q: &mut i64 = &mut z1; z1 += *q; return z1   // G1：R19 仍拒（FP）；rustc 允
```
- **FP（R19 仍拒；rustc 允）**：G1 `z1 += *q`；G2 `z1 -= *q`；G3 `z1 *= *q`；G4 `z1 /= *q`；G5 `z1 %= *q`；G6 `p.a += *q`；G12 `a[0] += *q`。
- **允许（确认；rustc 允）**：G8 `z1 += *q + 1`；G10 `*q += *q`；G13 `z1 += *q + z1`。
- **保持拒（rustc 拒）**：G7 `z1 += *q; *q=7`（q 语句后仍用）；G9 `z1 += z1 + *q`（RHS 内先读 z1 时 q 活）；G11 `*q += z1`（写目标经 q，RHS 读根）；G14 `z1 += z1; *q=7`（读 z1 时 q 活）。
- 根因：`AssignOp` 降级直接 `add(copy target, rhs-operand)`；RHS 为 `*q` 时 `copy q.*` 与 lhs 同指令（lhs 先被读），check 在 lhs 读时 q 事实仍活。

## 2. 修（`crates/l-mir/src/lower.rs`，`HirStmt::AssignOp`）
- RHS 先 `lower_operand(value)`；若 RHS 是**带投影的地点读**（`*q`/`p.a`/`a[i]`：`Operand::Copy/Move(place)` 且 `!place.projections.is_empty()`）→ 先物化为临时 `_r = <place>`（`Rvalue::Use(place)`；`new_live_temp(place_ty)`）再 `Operand::Copy(_r)`；简单局部/常量不物化（`z1 += 2` 的 MIR 不变）。
- 之后 `old = Operand::Copy(target)` 与 `lower_checked_arith` / Div/Rem 同前；MIR 顺序为 `_r = q.*` → `add(copy z1, copy _r)`（+ overflow_flag …）→ `z1 = _t`，与 Rust「RHS 先」一致；check.rs 逻辑未改（NLL/借用检查沿用 R19/R11）。
**不改**：R1–R29/B8-R1..R19 既有语义；check.rs（本轮仅 lowering）；`check` 诊断码/计数；`checks` 406；R13/R14 保留窗口；R15 trait impl；R16/R17/R18 方法两阶段；R19 赋值 RHS 直读；R28/R2 闭包；R6 重赋值；R3/R4/R5 容器。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B8-R19 | B8-R20 | rustc |
|---|---|---|---|
| G1 `z1 += *q`；G2 `z1 -= *q`；G3 `*= *q`；G4 `/= *q`；G5 `%= *q` | 拒（FP） | **允** | 允 |
| G6 `p.a += *q`；G12 `a[0] += *q` | 拒（FP） | **允** | 允 |
| G7 `z1 += *q; *q=7`；G9 `z1 += z1 + *q`；G11 `*q += z1`；G14 `z1 += z1; *q=7` | 拒 | 拒（保持） | E0503 |
| G8 `z1 += *q + 1`；G10 `*q += *q`；G13 `z1 += *q + z1` | 允 | 允（确认） | 允 |
| R19 A5 `z1=*q`；A8/A1/B4/C6；R16/R17/R18；R13/R14/R15 | 允/拒 | 保持 | — |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b8r20.json`；sha `0F9F8F29…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `compound_assign_rhs_deref_before_old_read_allowed`（**4 允 + 4 拒**）：G1/G2/G6/G12 允；G7/G9/G11/G14 拒。
- `borrow_soundness` 118→**119**；总测试 1850→**1851**（1855/6/1849/1851）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 119/119；`nll` 2/2；`l-mir` 单元测试 53/0（21+6+26+0）；`method_receiver` 9/9；`nll_driver` 3/3；`closure_owned_capture` 7/7；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 119/checks 406）。
- 探针：`%TEMP%\b8r20-probe`（G1–G14、ops/opt1–9、plain_add）；rustc 对照 `%TEMP%\b8r20-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `15:58:31–16:14:13`（938.0s ≈15.6min；exit 0；1851 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `cb156138`；门期间无提交（HEAD 恒定）；B8-R20 只跑 CI。门后 Lead 提交 `6a82c49a`（D215 docs-only：AGENTS/manifest/19）未改代码，不影响本门。
- CI：**`cb156138` CI run `51918663137` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R20 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6–R20 为边界收口（不新增 P0/IR）**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **B8 R1–R40 重启**（用户 2026-12-25 23:0x；scheduled tasks 0；B7 归档 29/40；R24–R28 批待 P30）；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R20 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B8-R20 在 **lowering** 层把复合赋值的带投影 RHS 地点读物化到临时（RHS 先于旧值读）；`+= -= *= /= %=` 全部受益；简单局部 RHS（`z1 += z1`）不物化，保持原序（G14 仍拒）；G9/G11 仍拒（Rust 同拒）；`&=`/`|=`/`^=`/`<<=`/`>>=` 语言不支持（E-PARSE-EXPR，不新增语法）；R19 的 `assign_state` 保留；R16/R17/R18 方法两阶段、R13/R14 保留窗口、R15 trait impl 保持；R8–R12 语义保持；R28/R2 闭包边界；R6 重赋值；R3/R4/R5 容器；R1 数组元素路径精度；含 &mut 的 Vec 聚合/共享聚合等既有边界不变；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R20 未 clean/未独立复核**。
