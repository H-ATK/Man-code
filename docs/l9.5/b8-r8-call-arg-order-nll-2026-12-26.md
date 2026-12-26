# B8-R8（R27/R1 边界收口——**FP 修复；不新增 P0/IR**）：实参从左到右 NLL（`add2(*q, z1)`；q 最后使用在较早实参 → 后续读根允）——2026-12-26

> **状态**：实现/测试完成；门/CI 回填 §5；**B8 R1–R40 重启（用户 2026-12-25 23:0x；B7 归档 29/40；R24–R28 批待 P30）**；**v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6/R7/R8 为边界收口（FP 修复；均不新增 P0/IR）**；**B8-R8 门 `7ca47073` 923.1s/1839 通过；CI attempt1 failure（P-18 族偶发）→ 重跑 `e3850291` run `51887151721` success（4/4）；回填 `ea0` 提交；B8-R8 未 clean/未独立复核**；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R8 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1838→1839**；`borrow_soundness` 106→**107**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B8-R8；B8-R7 `de7b8ef9` 代码；rustc 1.100.1 对照）
调用实参从左到右求值：`q=&mut z1; add2(*q, z1)` 中 arg0 `*q` 是 q 的最后使用（读穿引用），之后 arg1 读 z1 不再与 q 冲突（Rust 允）；Man 旧按全 state 检查 arg1 → 误报 FP：
```man
let mut z1: i64 = 3i64
let q: &mut i64 = &mut z1
let r: i64 = add2(*q, z1)   // N1a：arg0 *q 为 q 最后使用；arg1 读 z1 → rustc 允；旧 exit 1（FP）
```
- **N1a** `add2(*q, z1)` → 旧 exit 1（FP；`无法读取 z1：它正被 &mut z1 借用`；Rust 允）。
- **N1c** `add2(*q, *q)`、**N1j** q 未用 `add2(1, z1)`、**M7** `add2(*q, z1); z1=5` → 均允（保持/确认）。
- **保持（Rust 拒）**：N1h `add2(z1, *q)`（arg0 读 z1 时 q 仍活）；N1e `take2(q, z1)`（q 作引用实参，借用持续到调用返回）；N1f `take3(z1, q)`；N1l `add3(*q, z1, *q)`（q 在后续实参仍用）。
- **残留（R9 候选）**：M1 `f2(*q, &mut z1)`（arg1 `&mut z1` 的临时引用事实在调用前语句创建，早于 arg0 的 `*q` 最后使用）仍 Man 保守拒（Rust 允）；需临时借用延迟到实参次序。
- 根因：`check_reads_in_rvalue` Call 臂逐实参用**同一全量 state** 调 `check_move_or_read_operand`，未按「较早实参已结束 q 的最后使用」剥离 q 事实。

## 2. 修（`crates/l-borrow/src/check.rs`）
1. `check_reads_in_rvalue` 增 `bi, si` 参数（运行时循环传入）；Call 臂构造 `arg_places`（每个实参本地是否「读穿引用」`*h`）。
2. 逐实参 ai 构造 `call_state = state.clone()`：对每个较早实参 aj<ai 若为读穿引用 `*h`，且 h 在 `args[ai..]` 与后续 stmt 均不再使用 → 从 `call_state` 移除 `holder==h` 的事实；再用 `call_state` 调 `check_move_or_read_operand`。
3. 早先 `arg_entries` 两两冲突检查（R27/R29/R1）不变。
**不改**：R1–R29/B8-R1..R7 既有语义；引用值实参（`q` 本身）不作早结束；`p.bump(p.b)` 两阶段；直接引用参数 `take(a,*a)` 等；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B8-R7 | B8-R8 | rustc |
|---|---|---|---|
| N1a `add2(*q, z1)` | 拒（FP） | **允** | 允 |
| N1c `add2(*q,*q)`；N1j q 未用 `add2(1,z1)`；M7 调用后写 z1 | 允 | **允** | 允 |
| N1h `add2(z1, *q)` | 拒 | 拒（保持） | E0503 |
| N1e `take2(q, z1)`；N1f `take3(z1, q)` | 拒 | 拒（保持） | E0503 |
| N1l `add3(*q, z1, *q)` | 拒 | 拒（保持） | E0503 |
| M1 `f2(*q, &mut z1)` | 拒 | 拒（**残留 FP；Rust 允；R9 候选**） | 允 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b8r8.json`；binary sha `40670739…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `call_arg_left_to_right_nll_allowed`（**4 允 + 4 拒**）：N1a/N1c/N1j/M7 允；N1h/N1e/N1f/N1l 拒。
- `borrow_soundness` 106→**107**；总测试 1838→**1839**（1843/6/1837/1839）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 107/107；`method_receiver` 9/9；`nll_driver` 3/3；`closure_owned_capture` 7/7；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 107/checks 406）。
- 探针：`%TEMP%\b8r8-probe`（N1a/N1c/N1e/N1f/N1h/N1j/N1l/M1/M2/M7/M8 等）；rustc 对照 `%TEMP%\b8r8-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `10:41:08–10:56:35`（923.1s ≈15.4min；exit 0；1839 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=1）；孤儿 0）**；开跑 HEAD `7ca47073`；门期间无提交（HEAD 恒定）；B8-R8 只跑 CI。
- CI：**attempt1 `7ca47073` CI run `51885420875` = completed/failure（linux-full + windows-latest 的 `cargo test --workspace --no-fail-fast` 失败；ubuntu-latest/arm 绿；同 R22/P-18 族：`manc` 旧 crate `audit.rs` 输出偶发（P-18；CI 日志需 auth 不可读；R8 仅改 `l-borrow`+`borrow_soundness`，本地门/workspace 1839 全绿；非 R8 回归证据）；按 P-18 以同代码下一次 CI 为准 → 重跑 `e3850291` run `51887151721` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）→ P-18 族偶发成立；**B8-R8 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6/R7/R8 为边界收口（不新增 P0/IR）**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **B8 R1–R40 重启**（用户 2026-12-25 23:0x；scheduled tasks 0；B7 归档 29/40；R24–R28 批待 P30）；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R8 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B8-R8 只修 **调用实参从左到右 NLL** 的 N1a 类 FP（较早实参读穿引用为最后使用）；引用值实参（N1e）、根在前（N1h）、后续实参仍用（N1l）保持拒；**M1 `f2(*q, &mut z1)` 仍保守拒**（临时 `&mut` 事实早于实参次序；R9 候选）；条件/循环/逃逸按 stmt 线性近似；`p.bump(p.b)` 两阶段；R28/R2 闭包边界；R6 重赋值语义；R3/R4/R5 容器边界；R1 数组元素路径精度；含 &mut 的 Vec 聚合/共享聚合等既有边界不变；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R8 未 clean/未独立复核**。
