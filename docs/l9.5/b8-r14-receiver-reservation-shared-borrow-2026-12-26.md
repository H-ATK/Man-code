# B8-R14（R13 边界收口——**FP 修复；不新增 P0/IR**）：方法接收者两阶段「保留」创建与共享借用——2026-12-26

> **状态**：实现/测试完成；门/CI 回填 §5；**B8 R1–R40 重启（用户 2026-12-25 23:0x；B7 归档 29/40；R24–R28 批待 P30）**；**v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6–R9 为边界收口（FP 修复）；R10 为 R27/R1 边界收口（FN 修复）；R11 为 R8 边界收口（FP 修复）；R12 为 R8/R24 边界收口（FN+FP 修复）；R13–R14 为 R27 边界收口（FP 修复；均不新增 P0/IR）；`019e65a6` 提交/门 902.3s/1845/CI `51903439549` success/回填；B8-R14 未 clean/未独立复核**；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R14 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1844→1845**；`borrow_soundness` 112→**113**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B8-R14；B8-R13 `c7e66662` 代码；rustc 1.100.1 对照）
方法接收者 `&mut self` 是两阶段借用；**保留创建**（`_t = ref mut p`）可与共享借用共存，只要该共享借用在调用激活前已结束（其持有者不在调用后活跃）：
```man
let r: &Pair = &p
let v: i64 = p.bump(r.b)   // X3：r 最后使用在实参，激活前结束 → rustc 允；旧 exit 1（`&p` 与 `&mut p` 冲突，FP）
```
- **FP（旧 exit 1；rustc 允）**：X3 `let r=&p; p.bump(r.b)`；X5 `...; p.bump(r.b); let x=p.a`；X6 两个共享 `r,s` 均最后用于实参 `p.bump(r.b + s.a)`；X11 `r=&s; s.a.bump(r.a.b)`；X20 `p.bump2(r.b, r.a)`；X21 循环内局部共享 `while { let r=&p; p.bump(r.b) }`。
- **保持（Rust 拒）**：X4 `let r=&p; p.bump(r.b); let x=r.a`（r 调用后仍用）；X8 `let r=&mut p; p.bump(r.b)`（独占冲突）；X15 `while { p.bump(r.b) }`（r 跨迭代活跃，循环回边）；X19 第二个共享 `s` 调用后仍用；M8 `p.add_mut(&mut p)`；H1/H2（`&mut` 嵌套实参）。
- 根因：R13 只处理了「接收者保留窗口内的**读检查**」；接收者临时**创建**（`_t = ref mut p` 新事实创建点）仍与现有共享借用 r 事实直接 Mut/Shared 冲突，而 Rust 两阶段保留允许共享借用（到激活前）。

## 2. 修（`crates/l-borrow/src/check.rs`）
- 新事实创建冲突循环：若当前语句是方法接收者保留创建（在 `receiver_reserved` 中，`receiver_call_pos` 为调用位置）→ 对冲突的**共享/soft 事实**放行：其持有者 h 在调用之后**无线性使用**（扫描 stmt > call_pos）**且** h 不在 `nll.live_after[call]`（含循环回边/分支）→ 跳过该冲突（continue）；否则仍冲突（X4/X15/X19）。
- X21（循环内局部共享）：r 在循环内定义、调用后不活跃 → 放行；X15（r 跨迭代）NLL `live_after[call]` 含 r → 仍拒。
**不改**：R1–R29/B8-R1..R13 既有语义；R13 保留窗口 `read_state`；R10 接收者保留到调用；R8/R9/R11/R12；`&mut` 嵌套实参；R28/R2 闭包；R6 重赋值；R3/R4/R5 容器；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B8-R13 | B8-R14 | rustc |
|---|---|---|---|
| X3 `let r=&p; p.bump(r.b)`；X5 `...; p.a`；X6 两共享；X11 父引用；X20 两实参；X21 循环局部 | 拒（FP） | **允** | 允 |
| X4 `let r=&p; p.bump(r.b); let x=r.a` | 拒 | 拒（保持） | E0502 |
| X8 `let r=&mut p; p.bump(r.b)` | 拒 | 拒（保持） | E0499 |
| X15 `while { p.bump(r.b) }`（r 跨迭代） | 允（FN） | **拒** | E0502 |
| X19 第二个共享 s 调用后仍用 | 拒 | 拒（保持） | E0502 |
| M8 `p.add_mut(&mut p)`；H1/H2；R13 T/M 全部 | 拒/允 | 保持 | — |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b8r14.json`；binary sha `046A69FC…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `method_two_phase_shared_receiver_borrow_allowed`（**4 允 + 4 拒**）：X3/X6/X11/X21 允；X4/X8/X15/X19 拒。
- `borrow_soundness` 112→**113**；总测试 1844→**1845**（1849/6/1843/1845）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 113/113；`method_receiver` 9/9；`nll_driver` 3/3；`closure_owned_capture` 7/7；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 113/checks 406）。
- 探针：`%TEMP%\b8r14-probe`（X3–X21、M6–M8、Q2；R13 T/M/H 由测试回归）；rustc 对照 `%TEMP%\b8r14-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `13:32:18–13:47:24`（902.3s ≈15.0min；exit 0；1845 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `019e65a6`；门期间无提交（HEAD 恒定）；B8-R14 只跑 CI。
- CI：**`019e65a6` CI run `51903439549` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R14 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6–R14 为边界收口（不新增 P0/IR）**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **B8 R1–R40 重启**（用户 2026-12-25 23:0x；scheduled tasks 0；B7 归档 29/40；R24–R28 批待 P30）；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R14 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B8-R14 只对**方法接收者保留创建**放行与**共享/soft**事实的冲突（持有者在调用后无线性使用且不在 NLL `live_after[call]`）；独占事实（X8）仍冲突；共享/soft 在调用后仍活跃（X4/X15/X19）仍拒；NLL 含循环回边（X15 由旧 FN → 拒）；X21 循环内局部共享允；跨分支保守（NLL 活跃即拒）；R13 保留窗口读检查保持；R8/R9/R10/R11/R12 语义保持；`&mut` 嵌套实参（H1/H2）、M8、K4 仍拒；自由函数 `take(r, p.b)` 仍拒；R28/R2 闭包边界；R6 重赋值；R3/R4/R5 容器；R1 数组元素路径精度；含 &mut 的 Vec 聚合/共享聚合等既有边界不变；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R14 未 clean/未独立复核**。
