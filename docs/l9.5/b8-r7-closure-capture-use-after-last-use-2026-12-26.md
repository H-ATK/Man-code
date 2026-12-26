# B8-R7（R15/R16 边界收口——**FP 修复；不新增 P0/IR**）：闭包捕获 ③ 窗口化——闭包最后一次使用后/未用闭包后再用捕获局部（NLL）——2026-12-26

> **状态**：实现/测试完成；门/CI 回填 §5；**B8 R1–R40 重启（用户 2026-12-25 23:0x；B7 归档 29/40；R24–R28 批待 P30）**；**v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6 为 R3/R5 边界收口；R7 为 R15/R16 边界收口（FP 修复；均不新增 P0/IR）；`de7b8ef9` 提交/门 908.0s/1838/CI `51882849733` success/回填；B8-R7 未 clean/未独立复核**；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R7 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1837→1838**；`borrow_soundness` 105→**106**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B8-R7；B8-R6 `07cd5366` 代码；rustc 1.100.101 对照）
R15/R16 的「捕获后任何使用 q → 拒」过保守：闭包**最后一次使用之后**（或闭包未用）再使用捕获的 `&mut` 局部/聚合，Rust NLL 允（T1/T4/T9/TA），Man 旧一律拒（FP）：
```man
let mut z1: i64 = 3i64
let r: &mut i64 = &mut z1
let c = |d: i64| -> i64 { *r = 7i64; return d }
let a: i64 = c(0i64)
*r = 8i64                 // T1：闭包最后一次使用之后 → rustc 允；旧 exit 1（FP）
```
- **T1** `c(0); *r=8` → 旧 exit 1（FP；Rust 允）。
- **T4** `w=WR(&mut z1); c=||*w.r=7; c(0); *w.r=8` → 旧 exit 1（FP；Rust 允）。
- **T9** `r=&mut z1; c=||*r=7; *r=8`（闭包未用）→ 旧 exit 1（FP；Rust 允）。
- **TA** `f=||*q; f(); *q=6`（只读闭包后写）→ 旧 exit 1（FP；Rust 允）。
- **RA1** `r=&mut z1; c=||*r=7; r=&mut z2; c(0)`（闭包存活期间重赋值 r）→ 旧 exit 1（FP；Rust 允：闭包捕获 `*r` 而非 r 本身）。
- **保持（Rust 拒）**：T2 `*r=8; c(0)`；T3 `c(0); *r=8; c(1)`（两调用之间）；T5/C8 `*w.r=8; c(0)`；CL3b（写前调用）；CL3c/UD 两闭包同捕获；被捕获 q 的**根**写由 R28/R2 窗口（c 最后使用前）拒。
- 根因：R15 ③ 扫描 `q` 的所有使用（仅跳过捕获构造），未按闭包存活窗口限定。

## 2. 修（`crates/l-borrow/src/check.rs`，`check_closure_mut_capture` ③）
- 与 R28 同法：闭包本地别名链（`Use` 复制/移动）→ **闭包最后一次使用** `last`（含各次调用）；仅窗口（捕获后 `(eb,es)`、`last` 前）内 `uses` 含 q → 拒；`last` 之后 / 闭包未用 → 允。
- 保留 ② 重复捕获拒（CL3c/UD）；保留 R28/R2 根窗口（根写/读在闭包存活前拒）；保留未用闭包根写允等。
**不改**：R1–R29/B8-R1..R6 既有语义；R15 捕获 env 模型；R28/R2 根窗口；R6 重赋值语义；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B8-R6 | B8-R7 | rustc |
|---|---|---|---|
| T1 `c(0); *r=8` | 拒（FP） | **允** | 允 |
| T4 `c(0); *w.r=8` | 拒（FP） | **允** | 允 |
| T9 闭包未用 `*r=8` | 拒（FP） | **允** | 允 |
| TA `f(); *q=6`（只读闭包） | 拒（FP） | **允** | 允 |
| RA1 `r=&mut z2` 在闭包存活期间 | 拒（FP） | **允** | 允 |
| T2 `*r=8; c(0)`；T3 `c(0); *r=8; c(1)`；T5/C8 `*w.r=8; c(0)`；CL3b | 拒 | 拒（保持） | E0506 |
| CL3c/UD 两闭包同捕获 | 拒 | 拒（保持） | E0524/E0499 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b8r7.json`；binary sha `4E8FEF7C…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `closure_capture_use_after_last_use_allowed`（**5 允 + 3 拒**）：T1/T4/T9/TA/RA1 允；T2/T3/T5 拒。
- 更新 R15/R16 保守固化用例（rustc 允，R7 起允）：CL3、CL3d、TA、TB、UB、UC 由 `rej` 改 `acc`；保留 CL3b/CL3c/UA/UD 拒。`borrow_soundness` 105→**106**；总测试 1837→**1838**（1842/6/1836/1838）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 106/106；`method_receiver` 9/9；`nll_driver` 3/3；`closure_owned_capture` 7/7；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 106/checks 406）。
- 探针：`%TEMP%\b8r7-probe`（T1–T11、C1–C7、B1–B6、K1–K12、L1–L10 等）；rustc 对照 `%TEMP%\b8r7-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `10:17:29–10:32:41`（908.0s ≈15.1min；exit 0；1838 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `de7b8ef9`；门期间无提交（HEAD 恒定）；B8-R7 只跑 CI。
- CI：**`de7b8ef9` CI run `51882849733` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R7 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6/R7 为边界收口（不新增 P0/IR）**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **B8 R1–R40 重启**（用户 2026-12-25 23:0x；scheduled tasks 0；B7 归档 29/40；R24–R28 批待 P30）；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R7 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B8-R7 只把 R15/R16 ③ 的「使用 q」按**闭包最后一次使用**窗口化（T1/T4/T9/TA/RA1 允；T2/T3/T5/CL3b 保持拒）；闭包经参数/返回逃逸时窗口按本地最后使用近似；条件/循环窗口按 (bi,si) 线性近似；被捕获 q 的根写仍由 R28/R2 窗口；R15 env 复制模型（非 move）不变；R6 重赋值语义；R28/R2 闭包边界；R1 数组元素路径精度；含 &mut 的 Vec 聚合/共享聚合等既有边界不变；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R7 未 clean/未独立复核**。
