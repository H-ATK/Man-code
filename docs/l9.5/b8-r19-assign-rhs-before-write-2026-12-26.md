# B8-R19（赋值先求值 RHS 再写目标——**FP 修复；不新增 P0/IR**）：RHS 直读 `*q` 的 NLL 赋值——2026-12-26

> **状态**：实现/测试完成；门/CI 回填 §5；**B8 R1–R40 重启（用户 2026-12-25 23:0x；B7 归档 29/40；R24–R28 批待 P30）**；**v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6–R9 为边界收口（FP 修复）；R10 为 R27/R1 边界收口（FN 修复）；R11 为 R8 边界收口（FP 修复）；R12 为 R8/R24 边界收口（FN+FP 修复）；R13–R15 为 R27 边界收口（FP 修复）；R16–R18 为 R13 边界收口（FP+FN/FP 修复）；R19 为赋值求值序边界收口（FP 修复；均不新增 P0/IR）；`28127bb7` 提交/门 886.0s/1850/CI `51916045646` success/回填；B8-R19 未 clean/未独立复核**；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R19 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs` + `crates/lanc/tests/nll.rs`；测试 **1849→1850**；`borrow_soundness` 117→**118**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B8-R19；B8-R18 `69f65ac1` 代码；rustc 1.100.1 对照）
赋值是**先求值 RHS、再写目标**：`let q=&mut z1; z1 = *q`（RHS 读穿 `*q` 后 q 借用结束）→ rustc 允；旧实现先查写目标（state 仍含 q 事实）→ FP：
```man
fn main() i64 { let mut z1: i64 = 3i64; let q: &mut i64 = &mut z1; z1 = *q; return z1 }   // A5：旧 exit 1（无法写入 z1；rustc 允）
```
- **FP（旧 exit 1；rustc 允）**：A5 `z1 = *q`；B5 `let q=&mut p.a; p.a = *q`；C1 `let q=&mut a[0]; a[0] = *q`。
- **已允/确认（rustc 允）**：C5 `p.a=*q; p.b=9`；C3 `z1 = *q + z1`；C4 `z1 = *q + *q`；B1 `z1 = *q + 1`；B2 `z1 = 1 + *q`；B6 `p.a = *q + 1`；B7 `p.a = *q + p.b`；B8 `p.a = p.b + *q`；A2 `*q = *q`。
- **保持拒（rustc 拒）**：A8 `z1=*q; *q=7`（E0506）；B9 同；C2 `a[0]=*q; *q=7`；C6 `z1=*q; while { *q=7 }`；A1 `*q = z1`（E0503）；A3 `*q = z1+1`；A4 `*q += z1`；B4 `z1 = z1 + *q`（E0503）。
- **已知残留 FP（rustc 允、本实现仍拒；候选 R20，未在本轮通过）**：复合赋值 A6 `let q=&mut z1; z1 += *q`（MIR 降为 lhs 先读的 `add`；Rust 先求值 RHS）。本轮不声称修复。
- **nll 测试对齐**：`let r=&x; x=*r`（旧 nll 负向用例 `nll_conflict_shared_read_in_write.man`）经 rustc 验证**允许**（赋值先 RHS；r 最后用于 RHS）→ 移入 `nll_positive` §14（`nll.rs`）；负向保留持有者仍活跃用例。
- 根因：`Statement::Assign` 检查顺序为 write→read；对直接 RHS（`Rvalue::Use` 读 `*q`）q 的最后使用即本语句时，写目标与 RHS 同根，旧逻辑先写检查冲突。

## 2. 修（`crates/l-borrow/src/check.rs`）
- `Statement::Assign` 且 RHS 为 `Rvalue::Use`（直接读）时：收集 RHS 使用的持有者 h，满足 ① h 是**引用局部**（`TyData::Ref`）；② h 不被再借（`state` 无 `root==h && holder!=Some(h)` 的事实；`let r=&mut r0; *r0` 里 r0 被 r 借 → 不剥离；`*w.a` 的 w 是聚合 → 不剥离）；③ `h != place.local.0`（写目标不经过 h；`*q = ..` 不剥离）；④ `!holder_used_after_call(h, (bi,si))`（h 本语句后不再活跃；含 `nll.live_after[stmt]`）→ 构造 `assign_state`（剥离这些 h 事实）用于 `check_write_place` 与 RHS 读检查（R13 `read_state` 也基于 `assign_state`）；其余 state 更新照旧。
**不改**：R1–R29/B8-R1..R18 既有语义；R16 原地点读、R17 不相交 `&mut`、R18 共享重借用；R13/R14 保留窗口；R15 trait impl；R10/R27；R28/R2 闭包；R6 重赋值；R3/R4/R5 容器；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B8-R18 | B8-R19 | rustc |
|---|---|---|---|
| A5 `let q=&mut z1; z1=*q`；B5 `p.a=*q`；C1 `a[0]=*q` | 拒（FP） | **允** | 允 |
| A8 `z1=*q; *q=7`；B9；C2 `a[0]=*q; *q=7`；C6 循环后用 | 拒 | 拒（保持） | E0506 |
| A1 `*q=z1`；A3 `*q=z1+1`；A4 `*q+=z1`；B4 `z1=z1+*q` | 拒 | 拒（保持） | E0503 |
| A2 `*q=*q`；C3/C4/C5；B1/B2/B6/B7/B8 | 允 | 允（确认） | 允 |
| A6 `z1 += *q` | 拒 | 拒（**残留 FP**；候选 R20） | 允 |
| nll `let r=&x; x=*r` | 拒（旧保守） | **允**（rustc 对齐；nll 正向 §14） | 允 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b8r19.json`；sha `042BD4E4…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `assign_rhs_deref_before_write_allowed`（**4 允 + 4 拒**）：A5/B5/C1/C5 允；A8/A1/B4/C6 拒。
- `borrow_soundness` 117→**118**；总测试 1849→**1850**（1854/6/1848/1850）；`checks` 406 不变；bins 129；诊断码 102。
- `nll.rs`：负向移除 `nll_conflict_shared_read_in_write.man`（`x=*r`）；正向 §14 加 `let rw3=&w3; w3=*rw3`；`nll` 2/2 通过。
- 回归：`borrow_soundness` 118/118；`nll` 2/2；`method_receiver` 9/9；`nll_driver` 3/3；`closure_owned_capture` 7/7；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 118/checks 406）。
- 探针：`%TEMP%\b8r19-probe`（A1–A8、B1–B9、C1–C6、L1–L5、I1–I5、W1–W8、H1–H7）；rustc 对照 `%TEMP%\b8r19-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `15:32:49–15:47:40`（886.0s ≈14.8min；exit 0；1850 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `28127bb7`；门期间无提交（HEAD 恒定）；B8-R19 只跑 CI。
- CI：**`28127bb7` CI run `51916045646` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R19 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6–R19 为边界收口（不新增 P0/IR；R19 残留复合赋值 FP 候选 R20）**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **B8 R1–R40 重启**（用户 2026-12-25 23:0x；scheduled tasks 0；B7 归档 29/40；R24–R28 批待 P30）；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R19 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B8-R19 只对 **`Rvalue::Use` 直接 RHS**、**引用局部持有者**（不被再借、非写目标）、**语句后不活跃** 的赋值剥离写前事实（`z1=*q`/`p.a=*q`/`a[0]=*q`）；聚合局部/被再借引用/写目标经 q 不剥离；持有者语句后仍用仍拒；`*q=z1` 等写目标经 q 仍拒；`z1=z1+*q` 普通二元序仍拒；**复合赋值 `z1 += *q` 仍拒（已知残留 FP，候选 R20；不以本轮通过）**；nll `x=*r` 对齐 Rust 允（旧保守拒改）；R16/R17/R18/R13/R14/R15 保持；R8–R12 语义保持；R28/R2 闭包边界；R6 重赋值；R3/R4/R5 容器；R1 数组元素路径精度；含 &mut 的 Vec 聚合/共享聚合等既有边界不变；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R19 未 clean/未独立复核**。
