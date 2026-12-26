# B8-R18（R16 边界收口——**FP 修复；不新增 P0/IR**）：接收者根上的共享重借用用于字段接收者实参——2026-12-26

> **状态**：实现/测试完成；门/CI 回填 §5；**B8 R1–R40 重启（用户 2026-12-25 23:0x；B7 归档 29/40；R24–R28 批待 P30）**；**v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6–R9 为边界收口（FP 修复）；R10 为 R27/R1 边界收口（FN 修复）；R11 为 R8 边界收口（FP 修复）；R12 为 R8/R24 边界收口（FN+FP 修复）；R13–R15 为 R27 边界收口（FP 修复）；R16–R18 为 R13 边界收口（FP+FN/FP 修复；均不新增 P0/IR）；`69f65ac1` 提交/门 894.9s/1849/CI `51913282460` success/回填；B8-R18 未 clean/未独立复核**；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R18 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1848→1849**；`borrow_soundness` 116→**117**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B8-R18；B8-R17 `a2ac0398` 代码；rustc 1.100.1 对照）
经 `&mut` 参数/引用的字段接收者（`s.a`）两阶段保留期间，从该根共享重借用出的引用 `r:&SA=&*s` 用于实参读（`r.b`/`r.a.b`）→ rustc 允；旧 R10 中间引用检查把 `&*s` 共享事实当「中间引用 s 被借」→ FP：
```man
fn g(s: &mut S18) i64 { let r: &S18 = &*s; let v: i64 = s.a.bump(r.b + 1i64); return v }   // H1：旧 exit 1（FP；rustc 允）
```
- **FP（旧 exit 1；rustc 允）**：H1 `fn g(s:&mut SA){ let r:&SA=&*s; s.a.bump(r.b+1) }`；H2 `s.a.bump(r.a.b+1)`；H7 `s.a.bump(r.b + s.a.b)`（`无法借用 s：中间引用 s 正被 &s 借用`）。
- **允许（确认；rustc 允）**：H3 局部 `let r=&s; s.a.bump(r.b+1)`；H4 局部 `r.a.b+1`。
- **保持拒（rustc 拒）**：H5 `let r:&SA=&*s; s.a.bump(r.b+1); let x=r.a.b`（r 调用后仍用；E0502）；H6 局部同；`let r=&mut s; r.a.bump(s.b+1)`（R16 原地点读）；`let r=&mut s; r.bump(s.b+1)`（R16 整接收者原地点读）。
- 根因：① 接收者临时 `_t = ref mut s.*.a`（ancestors [s]）创建时，现有共享事实 r（root s / ancestors [s]）触发 R10 中间引用拒绝；② 实参求值语句读 `r.*.b`/`r.*.a.b`：读局部 r 不在接收者事实 ancestors [s] 内（R16 的 `read_locals ⊆ ancestors` 不成立），warm 冲突残留。

## 2. 修（`crates/l-borrow/src/check.rs`）
1. 新增 `fn holder_used_after_call(f, types, nll, h, call_pos) -> bool`：持有者 h 在 call 之后有线性使用或位于 `nll.live_after[call]`（循环回边/分支）。
2. 中间引用拒绝的 `find` 谓词加排除：接收者保留创建（`tp == (bi,si)`）时，现有事实为**共享/soft** 且其持有者 `!holder_used_after_call(..., cp)` → 不按「中间引用被借」拒；r 调用后仍用（H5）→ 仍拒；`&mut` 现有事实（R16 原地点）不豁免。
3. `read_state` 的「经祖先访问」扩展：读局部 u 满足 `u ∈ ancestors` **或**存在事实 `holder==u` 且其 ancestors 与接收者 ancestors 相交（从祖先共享重借用出的引用：`r:&SA=&*s`，r 事实 ancestors 含 s）→ 算经祖先；`read_locals` 全经祖先才豁免接收者临时事实（H1/H2/H7）。
**不改**：R1–R29/B8-R1..R17 既有语义；R16 原地点读祖先根拒绝；R17 不相交 `&mut` 豁免；R13/R14 保留窗口/保留创建；R15 trait impl；R10/R27；R28/R2 闭包；R6 重赋值；R3/R4/R5 容器；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B8-R17 | B8-R18 | rustc |
|---|---|---|---|
| H1 `fn g(s:&mut S18){ let r:&S18=&*s; s.a.bump(r.b+1) }` | 拒（FP） | **允** | 允 |
| H2 `s.a.bump(r.a.b+1)`；H7 `s.a.bump(r.b + s.a.b)` | 拒（FP） | **允** | 允 |
| H3/H4 局部 `let r=&s; s.a.bump(r.b+1)`/`r.a.b+1` | 允 | 允（确认） | 允 |
| H5 `...; let x=r.a.b`；H6 局部同 | 拒 | 拒（保持） | E0502 |
| R16 原地点读 `r=&mut s; r.a.bump(s.b+1)`；整接收者 `r.bump(p.b+1)` | 拒 | 拒（保持） | E0503 |
| R17 N1 `s.a.add_mut(&mut s.b)`；N2/N3/N9/N6；R16 F_*；R13/R14/R15 | 允/拒 | 保持 | — |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b8r18.json`；sha `39CCF1B8…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `param_shared_reborrow_in_field_receiver_args_allowed`（**4 允 + 4 拒**）：H1/H2/H7/H3 允；H5/H6/R16 原地点读/整接收者原地点读 拒。
- `borrow_soundness` 116→**117**；总测试 1848→**1849**（1853/6/1847/1849）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 117/117；`method_receiver` 9/9；`nll_driver` 3/3；`closure_owned_capture` 7/7；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 117/checks 406）。
- 探针：`%TEMP%\b8r18-probe`（H1–H7）；rustc 对照 `%TEMP%\b8r18-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `15:06:52–15:21:51`（894.9s ≈14.9min；exit 0；1849 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `69f65ac1`；门期间无提交（HEAD 恒定）；B8-R18 只跑 CI。
- CI：**`69f65ac1` CI run `51913282460` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R18 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6–R18 为边界收口（不新增 P0/IR）**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **B8 R1–R40 重启**（用户 2026-12-25 23:0x；scheduled tasks 0；B7 归档 29/40；R24–R28 批待 P30）；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R18 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B8-R18 只豁免「接收者保留创建」时**共享/soft 现有事实**（其持有者调用后不活跃）与「从祖先共享重借用出的引用」的读（`let r:&SA=&*s; s.a.bump(r.b+1)`/`r.a.b+1`/`r.b+s.a.b`）；r 调用后仍用（H5/H6）仍拒；`&mut` 现有事实（R16 原地点）不豁免；U 局部 `r=&s` 已有路径保持；H3/H4 允；R17 不相交 `&mut`、R16 原地点读祖先根、R13/R14 保留窗口、R15 trait impl 保持；R8–R12 语义保持；R28/R2 闭包边界；R6 重赋值；R3/R4/R5 容器；R1 数组元素路径精度；含 &mut 的 Vec 聚合/共享聚合等既有边界不变；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R18 未 clean/未独立复核**。
