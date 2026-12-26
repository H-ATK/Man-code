# B8-R9（R8/R27 边界收口——**FP 修复；不新增 P0/IR**）：实参临时 `&mut` 借用次序（`f2(*q, &mut z1)` / `f2(z1, &mut z1)`）——2026-12-26

> **状态**：实现/测试完成；门/CI 回填 §5；**B8 R1–R40 重启（用户 2026-12-25 23:0x；B7 归档 29/40；R24–R28 批待 P30）**；**v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6/R7/R8/R9 为边界收口（FP 修复；均不新增 P0/IR）；`74af7799` 提交/门 916.2s/1840/CI `51889878851` success/回填；B8-R9 未 clean/未独立复核**；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R9 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1839→1840**；`borrow_soundness` 107→**108**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B8-R9；B8-R8 `7ca47073` 代码；rustc 1.100.1 对照）
调用实参从左到右求值，`&mut` 实参的临时借用概念上在其实参位置创建；lowering 把 `tmp = ref mut z1` 放在调用前语句，旧检查在临时创建点就与「更早实参的最后使用」冲突（R8 记录的 M1 残留 FP）：
```man
let mut z1: i64 = 3i64
let q: &mut i64 = &mut z1
let r: i64 = f2(*q, &mut z1)   // M1：arg0 *q 为 q 最后使用 → arg1 借 &mut z1；rustc 允；旧 exit 1（FP）
```
- **M1** `f2(*q, &mut z1)` → 旧 exit 1（FP；Rust 允）。
- **M1b** `f2(z1, &mut z1)`（arg0 读 z1，arg1 `&mut z1`）→ 旧 exit 1（FP；Rust 求值顺序允）。
- **M1g** `q=&mut z2; q2=&mut z3; f2(*q, &mut z2); *q2=9` → 旧 exit 1（FP；Rust 允）。
- **C3** `r=&z1; f2(*r, &mut z1)`（r 最后使用 arg0）→ 旧 exit 1（FP；Rust 允）。
- **保持（Rust 拒）**：M1c `f3(&mut z1, z1)`；M1d `f2(*q,&mut z1); *q=9`；C1 `q=&mut z1; r=&mut z1; f2(*q, r)`（具名 r 创建即冲突）；C2 `r=&z1; f2(*r,&mut z1); *r`；C4 `f4(*q,&mut z1,*q)`；C8 具名 r 后写。
- 根因：① `tmp = ref mut z1` 的新事实创建点（`check_fn` 新事实循环）直接与 state 中 q 事实冲突，早于「arg0 `*q` 是 q 最后使用」；② R27 实参两两检查把「arg0 读 z1 + arg1 临时 `&mut z1`」当重叠（M1b）。

## 2. 修（`crates/l-borrow/src/check.rs`）
1. **新事实创建点延迟**（`Rvalue::Ref` 临时，holder 名 `tmp`）：若该临时将被后续 Call 用作 arg j，且冲突事实持有者 h 是较早实参 i<j 的读穿引用（`*h`）且 h 在 `args[j..]`/后续 stmt 不再使用 → 延迟到 arg j 再判（`defer_tmp_holder`/`defer_holders`；跳过该冲突）。具名局部（C1 `r=&mut z1`）/引用实参/后续仍用（M1d）/q 在后续实参仍用（C4）/r 后续仍用（C2）不延迟。
2. **同一调用实参两两检查**：较早实参为非引用读（`arg_reads[i]`）、较后实参为临时 `&mut`（全部 entry `Mut` 且 holder 为 `tmp`）→ 求值顺序允许（M1b）；反序 `f3(&mut z1, z1)`（M1c）仍拒。
**不改**：R1–R29/B8-R1..R8 既有语义；`arg_reads`/`arg_direct` 两阶段豁免；引用值实参（N1e）；R28/R2 闭包边界；R6 重赋值；R3/R4/R5 容器；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B8-R8 | B8-R9 | rustc |
|---|---|---|---|
| M1 `f2(*q, &mut z1)` | 拒（FP） | **允** | 允 |
| M1b `f2(z1, &mut z1)` | 拒（FP） | **允** | 允 |
| M1g `q=&mut z2; q2=&mut z3; f2(*q,&mut z2); *q2=9` | 拒（FP） | **允** | 允 |
| C3 `r=&z1; f2(*r, &mut z1)` | 拒（FP） | **允** | 允 |
| M1c `f3(&mut z1, z1)` | 拒 | 拒（保持） | E0503 |
| M1d `f2(*q,&mut z1); *q=9` | 拒 | 拒（保持） | E0499 |
| C1 具名 `r=&mut z1` + `f2(*q, r)` | 拒 | 拒（保持） | E0499 |
| C2 `r=&z1; f2(*r,&mut z1); *r` | 拒 | 拒（保持） | E0502 |
| C4 `f4(*q,&mut z1,*q)`；C8 具名 r 后写 | 拒 | 拒（保持） | E0499 |
| M1e/M1j/C5（确认） | 允 | 允 | 允 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b8r9.json`；binary sha `0E737C1D…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `call_arg_temp_mut_order_allowed`（**4 允 + 4 拒**）：M1/M1b/M1g/C3 允；M1c/M1d/C1/C2 拒。
- `borrow_soundness` 107→**108**；总测试 1839→**1840**（1844/6/1838/1840）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 108/108；`method_receiver` 9/9；`nll_driver` 3/3；`closure_owned_capture` 7/7；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 108/checks 406）。
- 探针：`%TEMP%\b8r9-probe`（M1/M1b/M1c/M1d/M1e/M1g/M1j/C1/C2/C3/C4/C5/C8）；rustc 对照 `%TEMP%\b8r9-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `11:22:51–11:38:11`（916.2s ≈15.3min；exit 0；1840 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `74af7799`；门期间无提交（HEAD 恒定）；B8-R9 只跑 CI。
- CI：**`74af7799` CI run `51889878851` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R9 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6/R7/R8/R9 为边界收口（不新增 P0/IR）**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **B8 R1–R40 重启**（用户 2026-12-25 23:0x；scheduled tasks 0；B7 归档 29/40；R24–R28 批待 P30）；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R9 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B8-R9 只把实参临时 `&mut` 的借用创建点按实参次序延迟（M1/M1b/M1g/C3），并允许「先读后临时 `&mut`」；具名局部（C1/C8）、引用实参、后续仍用（M1d/C2/C4）、反序（M1c）保持拒；仅 `tmp` 引用临时可延迟；Call 后的临时若被别的语句先用、跨块/循环 → 不延迟（保守）；逃逸按 stmt 线性近似；R8 的 N1a 类仍允；N1e 引用实参仍拒；R28/R2 闭包边界；R6 重赋值；R3/R4/R5 容器；R1 数组元素路径精度；含 &mut 的 Vec 聚合/共享聚合等既有边界不变；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R9 未 clean/未独立复核**。
