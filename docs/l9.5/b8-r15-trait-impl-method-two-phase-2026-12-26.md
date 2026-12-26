# B8-R15（R27/R13 边界收口——**FP 修复；不新增 P0/IR**）：trait impl 方法接收者两阶段（`impl_*`）——2026-12-26

> **状态**：实现/测试完成；门/CI 回填 §5；**B8 R1–R40 重启（用户 2026-12-25 23:0x；B7 归档 29/40；R24–R28 批待 P30）**；**v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6–R9 为边界收口（FP 修复）；R10 为 R27/R1 边界收口（FN 修复）；R11 为 R8 边界收口（FP 修复）；R12 为 R8/R24 边界收口（FN+FP 修复）；R13–R15 为 R27 边界收口（FP 修复；均不新增 P0/IR）；`46b7bf14` 提交/门 893.3s/1846/CI `51905779713` success/回填；B8-R15 未 clean/未独立复核**；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R15 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1845→1846**；`borrow_soundness` 113→**114**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B8-R15；B8-R14 `019e65a6` 代码；rustc 1.100.1 对照）
trait impl 方法（MIR 名 `impl_Tr_Pair_bumpT`）同样是方法接收者 `&mut self` 两阶段借用；R27/R13/R14 的方法判定只认 `inherent_*` → trait impl 方法被当自由函数：
```man
let v: i64 = p.bumpT(p.b + 1i64)   // TR1：trait impl 方法接收者两阶段；rustc 允；旧 exit 1（FP）
let v: i64 = p.bumpT(p.b)          // TR2：直接读实参；rustc 允；旧 exit 1（同一调用实参冲突，FP）
```
- **FP（旧 exit 1；rustc 允）**：TR1 `p.bumpT(p.b + 1)`；TR2 `p.bumpT(p.b)`；TR5 `let r=&p; p.bumpT(r.b)`；TR10 `s.a.bumpT(s.a.b + 1)`；TR11 `p.bump2T(p.a+1, p.b+1)`；TR12 `s.a.addT(&mut s.b)`（不同字段）；TR13 两个共享 `p.bumpT(r.b + s.a)`。
- **保持（Rust 拒）**：TR3 `let r=&mut p; p.bumpT(r.b)`；TR4 `let r=&p; p.bumpT(r.b); let x=r.a`（调用后仍用）；TR14 `p.addT(&mut p)`；TR15 `s.a.addT(&mut s.a)`；ST1 `P15::assoc(&mut p, p.b)`（**静态关联函数**，无 self，自由函数语义）。
- 根因：方法判定 `starts_with("inherent_")` 未含 trait impl 方法 `impl_*`（`resolve.rs` 生成 `impl_{trait}_{ty}_{method}`）；R10 per-arg 排除 / R13 接收者保留记录 / R27 pair 两阶段豁免三处都依赖该判定。

## 2. 修（`crates/l-borrow/src/check.rs`）
- 新增 `fn is_method_name(name: &str) -> bool { name.starts_with("inherent_") || name.starts_with("impl_") }`；三处方法判定改用：① B8-R10 预扫描 `is_method_call`（`receiver_reserved` 记录）；② R27 实参两两 `is_method`；③ R10 per-arg `is_method_here`。
- 静态关联函数（无 self 的 `Pair::assoc`）不享两阶段：ST1 仍拒（保持 R27/R13 之前结果；两阶段只对 `&mut self` 接收者调用的 arg0 生效，静态调用 arg0 不是接收者；冲突在 pair/新事实检查中被拒）。
**不改**：R1–R29/B8-R1..R14 既有语义；R13 保留窗口 `read_state`；R14 保留创建共享放行；R27 两阶段 pair 豁免；自由函数 `take(r, p.b)`；R28/R2 闭包；R6 重赋值；R3/R4/R5 容器；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B8-R14 | B8-R15 | rustc |
|---|---|---|---|
| TR1 `p.bumpT(p.b + 1)`；TR2 `p.bumpT(p.b)` | 拒（FP） | **允** | 允 |
| TR5 `let r=&p; p.bumpT(r.b)`；TR13 两共享 | 拒（FP） | **允** | 允 |
| TR10 `s.a.bumpT(s.a.b+1)`；TR11 两实参复合；TR12 不同字段 mut | 拒（FP） | **允** | 允 |
| TR3 `let r=&mut p; p.bumpT(r.b)`；TR4 `...; let x=r.a` | 拒 | 拒（保持） | E0499/E0502 |
| TR14 `p.addT(&mut p)`；TR15 `s.a.addT(&mut s.a)` | 拒 | 拒（保持） | E0499 |
| ST1 `P15::assoc(&mut p, p.b)`（静态关联） | 拒 | 拒（保持） | E0503 |
| 既有 `inherent_*` 方法（R13/R14 T/M/H）；R8/R9/R10/R11/R12 | 允/拒 | 保持 | — |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b8r15.json`；binary sha `EA81AD1B…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `trait_impl_method_two_phase_allowed`（**4 允 + 4 拒**）：TR1/TR2/TR10/TR12 允；TR3/TR4/TR14/ST1 拒。
- `borrow_soundness` 113→**114**；总测试 1845→**1846**（1850/6/1844/1846）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 114/114；`method_receiver` 9/9；`nll_driver` 3/3；`closure_owned_capture` 7/7；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 114/checks 406）。
- 探针：`%TEMP%\b8r15-probe`（TR1–TR15、ST1、F1/F2、S1、R1、P1、TR_plain）；rustc 对照 `%TEMP%\b8r15-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `13:55:09–14:10:06`（893.3s ≈14.9min；exit 0；1846 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `46b7bf14`；门期间无提交（HEAD 恒定）；B8-R15 只跑 CI。
- CI：**`46b7bf14` CI run `51905779713` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R15 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6–R15 为边界收口（不新增 P0/IR）**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **B8 R1–R40 重启**（用户 2026-12-25 23:0x；scheduled tasks 0；B7 归档 29/40；R24–R28 批待 P30）；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R15 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B8-R15 只把 trait impl 方法（`impl_*`）纳入方法接收者两阶段判定（与 `inherent_*` 同规则：R13 保留窗口读、R14 保留创建共享放行、R10 接收者保留到调用、R27 两阶段 pair）；静态关联函数（无 self；ST1）不享两阶段；自由函数不享；TR3/TR4/TR14/TR15 保持拒；dyn/trait 对象间接调用仍按间接调用规则（若被当作间接调用）；跨分支保守；R13/R14 保留窗口与共享放行同样适用于 trait impl 方法；R8/R9/R10/R11/R12 语义保持；R28/R2 闭包边界；R6 重赋值；R3/R4/R5 容器；R1 数组元素路径精度；含 &mut 的 Vec 聚合/共享聚合等既有边界不变；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R15 未 clean/未独立复核**。
