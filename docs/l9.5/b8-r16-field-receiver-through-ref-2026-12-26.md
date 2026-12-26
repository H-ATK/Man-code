# B8-R16（R13 边界收口——**FP+FN 修复；不新增 P0/IR**）：经 `&mut` 参数/引用的字段接收者两阶段——2026-12-26

> **状态**：实现/测试完成；门/CI 回填 §5；**B8 R1–R40 重启（用户 2026-12-25 23:0x；B7 归档 29/40；R24–R28 批待 P30）**；**v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6–R9 为边界收口（FP 修复）；R10 为 R27/R1 边界收口（FN 修复）；R11 为 R8 边界收口（FP 修复）；R12 为 R8/R24 边界收口（FN+FP 修复）；R13–R15 为 R27 边界收口（FP 修复）；R16 为 R13 边界收口（FP+FN 修复；均不新增 P0/IR）；`9c7d8bcf` 提交/门 917.3s/1847/CI `51908376631` success/回填；B8-R16 未 clean/未独立复核**；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R16 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1846→1847**；`borrow_soundness` 114→**115**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B8-R16；B8-R15 `46b7bf14` 代码；rustc 1.100.1 对照）
方法接收者是**经 `&mut` 参数/引用的字段**（`fn g(s:&mut SA){ s.a.bump(..) }`、`let r=&mut s; r.a.bump(..)`）时同样是两阶段保留；R13 只豁免了直接地点接收者（事实 ancestors 为空）：
```man
fn g(s: &mut SA) i64 { let v: i64 = s.a.bump(s.a.b + 1i64); return v }   // F_self_compound：旧 exit 1（FP；rustc 允）
let r: &mut S16 = &mut s
let v: i64 = r.a.bump(s.b + 1i64)   // F_ref_local_field_orig：旧 allow（FN；rustc E0503：经原地点读 r 的 &mut 根）
```
- **FP（旧 exit 1；rustc 允）**：F_self_compound `fn g(s:&mut SA){ s.a.bump(s.a.b + 1) }`；F_ref_local_field_self `let r=&mut s; r.a.bump(r.a.b + 1)`。
- **FN（旧 allow；rustc 拒）**：F_ref_local_field_orig `let r=&mut s; r.a.bump(s.b + 1)`；R_a_orig_direct `r.a.bump(s.b)`。
- **保持/确认（允许；rustc 允）**：F_self_direct `s.a.bump(s.a.b)`；F_sibling_compound/direct `s.a.bump(s.b+1)`/`s.a.bump(s.b)`；F_after_sibling_write `...; s.b=9`；F_after_field_write `...; s.a.b=9`；R_a_self_plus_one `r.a.bump(r.a.b+1)`；B1 Box 方法自读；L1 循环复合自读；N1 嵌套异接收者。
- **保持（Rust 拒）**：R_whole_orig_compound `let r=&mut p; r.bump(p.b+1)`；`r.bump(p.b)`（M2）；N2 嵌套同接收者 `p.bump(p.bump(p.b))`；T8/M2（R13）。
- 根因：R13 保留窗口 `read_state` 仅剥离 ancestors 为空的接收者事实；ancestors 非空（经 `&mut` 参数/引用）时接收者事实仍在 state → 经同一引用/参数读取 `s.a.b`/`r.a.b` 被误拦；同时经**原地点** `s.b` 读祖先 `r` 的 &mut 根（`r.a.bump(s.b+1)`）因 `r` 事实按 NLL 提前释放 + 接收者事实仅覆盖 `[a]` 而漏拦（FN）。

## 2. 修（`crates/l-borrow/src/check.rs`）
1. R13 保留窗口 `read_state` 扩展：计算本 stmt 的**聚合/引用型读局部**（`l_mir::verify::used_locals(value)` 过滤 Ref/Struct/Enum/Tuple/Array/Vec/Box，忽略标量索引/常量临时）；接收者事实 ancestors 非空时，仅当 `read_locals` 全在 `ancestors` 内（经该祖先引用访问：`s.*.a.b` 经 `s`、`r.*.a.b` 经 `r`）才豁免；直接地点（ancestors 空）保持原豁免。
2. 新增「经原地点读祖先借用的根」检查（保留窗口 `temp ≤ stmt ≤ call`）：接收者事实 ancestors 非空时，对每个祖先 `a` 找其持有事实的 root `ra`；若本 stmt 读局部含 `ra` 且 `ra` 不在 ancestors（经原地点 `s.b` 读，而非经 `r`）→ 拒（`无法读取 s：它正被 <tmp> 借用（经 &mut 接收者重借用）`；rustc E0503）。
**不改**：R1–R29/B8-R1..R15 既有语义；直接地点接收者 R13/R14；trait impl 方法 R15；R10/R27；R28/R2 闭包；R6 重赋值；R3/R4/R5 容器；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B8-R15 | B8-R16 | rustc |
|---|---|---|---|
| F_self_compound `fn g(s:&mut SA){ s.a.bump(s.a.b+1) }` | 拒（FP） | **允** | 允 |
| F_ref_local_field_self `let r=&mut s; r.a.bump(r.a.b+1)` | 拒（FP） | **允** | 允 |
| F_ref_local_field_orig `let r=&mut s; r.a.bump(s.b+1)` | 允（FN） | **拒** | E0503 |
| R_a_orig_direct `r.a.bump(s.b)` | 允（FN） | **拒** | E0503 |
| F_after_sibling_write；F_after_field_write | 拒（随 FP） | **允** | 允 |
| F_self_direct；F_sibling_compound/direct；R_a_self_plus_one | 允 | 允（确认） | 允 |
| R_whole_orig_compound `r.bump(p.b+1)`；`r.bump(p.b)`；N2 | 拒 | 拒（保持） | E0503/E0499 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b8r16.json`；binary sha `17431271…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `field_receiver_through_ref_two_phase`（**4 允 + 4 拒**）：F_self_compound/F_ref_local_field_self/F_after_sibling_write/F_after_field_write 允；F_ref_local_field_orig/R_a_orig_direct/R_whole_orig_compound/`r.bump(p.b)` 拒。
- `borrow_soundness` 114→**115**；总测试 1846→**1847**（1851/6/1845/1847）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 115/115；`method_receiver` 9/9；`nll_driver` 3/3；`closure_owned_capture` 7/7；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 115/checks 406）。
- 探针：`%TEMP%\b8r16-probe`（F_*、R_a_*、R_whole_*、B1、L1、N1/N2、V1/V2）；rustc 对照 `%TEMP%\b8r16-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `14:19:50–14:35:12`（917.3s ≈15.3min；exit 0；1847 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `9c7d8bcf`；门期间无提交（HEAD 恒定）；B8-R16 只跑 CI。
- CI：**`9c7d8bcf` CI run `51908376631` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R16 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6–R16 为边界收口（不新增 P0/IR）**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **B8 R1–R40 重启**（用户 2026-12-25 23:0x；scheduled tasks 0；B7 归档 29/40；R24–R28 批待 P30）；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R16 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B8-R16 修 **经 `&mut` 参数/引用的字段接收者** 两阶段保留窗口的读豁免（经祖先引用读：FP 修复）与「经原地点读祖先借用根」拒绝（FN 修复）；直接地点接收者（R13/R14）保持；经引用局部整体接收者（`r.bump(p.b)`/`r.bump(p.b+1)`）仍拒；`r=&mut s; r.a.bump(s.b)` 拒；`r.a.bump(r.a.b+1)` 允；读局部按聚合/引用型过滤（标量索引/常量忽略）；跨分支保守；仅保留窗口（temp ≤ stmt ≤ call）；N2 嵌套同接收者拒；B1/L1/N1 允；R8–R15 语义保持；R28/R2 闭包边界；R6 重赋值；R3/R4/R5 容器；R1 数组元素路径精度；含 &mut 的 Vec 聚合/共享聚合等既有边界不变；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R16 未 clean/未独立复核**。
