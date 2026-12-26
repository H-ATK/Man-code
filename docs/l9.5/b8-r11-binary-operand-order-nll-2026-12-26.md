# B8-R11（R8/R27 边界收口——**FP 修复；不新增 P0/IR**）：二元操作数从左到右 NLL（`*q + z1` / `*q == z1`）——2026-12-26

> **状态**：实现/测试完成；门/CI 回填 §5；**B8 R1–R40 重启（用户 2026-12-25 23:0x；B7 归档 29/40；R24–R28 批待 P30）**；**v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6–R9 为边界收口（FP 修复）；R10 为 R27/R1 边界收口（FN 修复）；R11 为 R8 边界收口（FP 修复；均不新增 P0/IR）；`fd7eb8a7` 提交/门 964.8s/1842/CI `51895670415` success/回填；B8-R11 未 clean/未独立复核**；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R11 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1841→1842**；`borrow_soundness` 109→**110**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B8-R11；B8-R10 `4e49337a` 代码；rustc 1.100.1 对照）
二元运算操作数从左到右求值：`q=&mut z1; *q + z1` 中 lhs `*q` 是 q 的最后使用（读穿引用），之后 rhs 读 z1 不再与 q 冲突（Rust 允）；Man 旧按全 state 检查 rhs → 误报 FP：
```man
let mut z1: i64 = 3i64
let q: &mut i64 = &mut z1
let r: i64 = *q + z1   // B1：lhs *q 为 q 最后使用；rhs 读 z1 → rustc 允；旧 exit 1（FP）
```
- **B1** `*q + z1` → 旧 exit 1（FP；Rust 允）；**B3** `*q == z1` → 旧 exit 1（FP；Rust 允）。
- **确认允**：C1 `*q + z1; z1=5`；C6 `*q < z1`；B4 `*q + *q`；C8 `*q + *q; z1=5`；C14 `*q + z2 + z1`。
- **保持（Rust 拒）**：B2 `z1 + *q`（根在前）；B5 `*q + z1 + *q`（后续仍用 q）；C2 `*q + z1; *q=9`；C7 `z1 < *q`；C3 `z1 + *q; z1=5`；C15 `*q+z1; z1+*q`。
- **聚合/元组构造**：B6 `Pm(&mut a[0], a[0])`、B7 `(&mut a[0], a[0])`、B8 `Pm(&mut z1, z1)` Man 已拒（Rust E0503 拒）→ 不改。
- 根因：`check_reads_in_rvalue` 未单列 Binary 臂，落入默认 `collect_operands` 全量 state 循环；rhs 读根与 q 事实冲突。

## 2. 修（`crates/l-borrow/src/check.rs`）
- `check_reads_in_rvalue` 新增 `Rvalue::Binary { lhs, rhs, .. } | Rvalue::BinaryUnchecked { lhs, rhs, .. }` 臂：
  1. 先查 lhs（全 state；`*q` 读穿引用允许）；
  2. lhs 为读穿引用 `*h`（h 为 ref 局部）且 h 在 rhs 与后续 stmt 不再使用 → 剥离 `holder==h` 的事实后查 rhs；`overflow_flag` 是同一算术表达式的溢出检查（同表达式复读，不做独立借用检查）→ 不算 h 的后续使用；
  3. 否则 rhs 用全 state（B2/B5/C2/C7/C15 保持拒）。
**不改**：R1–R29/B8-R1..R10 既有语义；Call 实参（R8/R9/R10）；聚合/元组/数组构造；R28/R2 闭包；R6 重赋值；R3/R4/R5 容器；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B8-R10 | B8-R11 | rustc |
|---|---|---|---|
| B1 `*q + z1` | 拒（FP） | **允** | 允 |
| B3 `*q == z1` | 拒（FP） | **允** | 允 |
| C1 `*q + z1; z1=5`；C6 `*q < z1`；B4/C8 `*q+*q`；C14 | 允 | **允**（确认） | 允 |
| B2 `z1 + *q` | 拒 | 拒（保持） | E0503 |
| B5 `*q + z1 + *q`；C2 `*q+z1; *q=9`；C7 `z1 < *q`；C3；C15 | 拒 | 拒（保持） | E0503 |
| B6/B7/B8 聚合/元组 `(&mut a[0], a[0])` 等 | 拒 | 拒（保持） | E0503 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b8r11.json`；binary sha `874152CD…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `binary_operand_left_to_right_nll_allowed`（**4 允 + 4 拒**）：B1/B3/C1/C6 允；B2/B5/C2/C7 拒。
- `borrow_soundness` 109→**110**；总测试 1841→**1842**（1846/6/1840/1842）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 110/110；`method_receiver` 9/9；`nll_driver` 3/3；`closure_owned_capture` 7/7；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 110/checks 406）。
- 探针：`%TEMP%\b8r11-probe`（B1–B8、C1–C15）；rustc 对照 `%TEMP%\b8r11-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `12:17:56–12:34:04`（964.8s ≈16.1min；exit 0；1842 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `fd7eb8a7`；门期间无提交（HEAD 恒定）；B8-R11 只跑 CI。
- CI：**`fd7eb8a7` CI run `51895670415` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R11 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6–R11 为边界收口（不新增 P0/IR）**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **B8 R1–R40 重启**（用户 2026-12-25 23:0x；scheduled tasks 0；B7 归档 29/40；R24–R28 批待 P30）；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R11 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B8-R11 只把二元操作数按从左到右 NLL 处理（B1/B3/C1/C6 允）；根在前（B2/C7）、后续仍用 q（B5/C2/C15）、根在前后写（C3）保持拒；聚合/元组构造（B6/B7/B8）保持拒（与 rustc 同）；仅算术/比较/位二元（`Binary`/`BinaryUnchecked`）；逻辑短路/条件表达式未改；条件/循环按 stmt 线性近似；overflow_flag 同表达式复读跳过；R8/R9/R10 调用实参语义保持；R28/R2 闭包边界；R6 重赋值；R3/R4/R5 容器；R1 数组元素路径精度；含 &mut 的 Vec 聚合/共享聚合等既有边界不变；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R11 未 clean/未独立复核**。
