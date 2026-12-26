# B8-R17（R16 边界收口——**FP 修复；不新增 P0/IR**）：经 `&mut` 参数/引用的字段接收者 + 不相交 `&mut` 实参——2026-12-26

> **状态**：实现/测试完成；门/CI 回填 §5；**B8 R1–R40 重启（用户 2026-12-25 23:0x；B7 归档 29/40；R24–R28 批待 P30）**；**v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6–R9 为边界收口（FP 修复）；R10 为 R27/R1 边界收口（FN 修复）；R11 为 R8 边界收口（FP 修复）；R12 为 R8/R24 边界收口（FN+FP 修复）；R13–R15 为 R27 边界收口（FP 修复）；R16–R17 为 R13 边界收口（FP+FN/FP 修复；均不新增 P0/IR）；`a2ac0398` 提交/门 924.4s/1848/CI `51910827189` success/回填；B8-R17 未 clean/未独立复核**；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R17 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1847→1848**；`borrow_soundness` 115→**116**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B8-R17；B8-R16 `9c7d8bcf` 代码；rustc 1.100.1 对照）
方法接收者是经 `&mut` 参数/引用的字段（`s.a` / `r.a`），实参是对**不相交字段**的 `&mut`（`s.b` / `r.b`）→ rustc 允许（接收者保留期 + 不相交）；旧 R10 中间引用检查把保留的 `&mut s.a` 当「中间引用 s 被借」→ FP：
```man
fn g(s: &mut S17) i64 { let v: i64 = s.a.add_mut(&mut s.b); return v }   // N1：旧 exit 1（FP；rustc 允）
```
- **FP（旧 exit 1；rustc 允）**：N1 `fn g(s:&mut SA){ s.a.add_mut(&mut s.b) }`（`无法借用 s：中间引用 s 正被 &mut s.a 借用`）。
- **允许（确认；rustc 允）**：N4 嵌套 `o.a.a.bump(o.b+1)`；N5 reborrow `rr.a.bump(rr.a.b+1)`；N7 `r.a.bump(r.b.a+1)`；N8 `r.a.add_mut(&mut r.b)`（经 r 的不相交）；N10 局部 `s.a.add_mut(&mut s.b)`。
- **保持拒（rustc 拒）**：N2 `s.a.add_mut(&mut s.a)`（同字段）；N3 `s.add_all(&mut s.b)`（整接收者 + 字段 mut）；N6 `rr.a.bump(s.b.a+1)`（经原地点读祖先根）；N9 `r.a.add_mut(&mut s.b)`（原地点 mut 根）；N11 `r.a.add_mut(&mut s.a)`。
- 根因：新事实 `&mut s.b`（root s / path [b] / ancestors [s]）与保留的接收者临时事实 `&mut s.a`（root s / path [a] / ancestors [s] / holder tmp）在 R10 中间引用检查（`new.ancestors.first()==s`；`state` 有 `root==s && holder!=s`）被误判「中间引用 s 正被 s.a 借」；实际两路径 disjoint，rustc 允许。

## 2. 修（`crates/l-borrow/src/check.rs`）
- 新增 `fn paths_disjoint(a: &[Segment], b: &[Segment]) -> bool`（互不为前缀；`[a]` 与 `[b]` disjoint；`[]` 与 `[b]` 相交）。
- 中间引用拒绝的 `find` 谓词加排除：若现有事实 holder 为当前语句保留窗口内的**方法接收者临时**（`receiver_reserved`：`tp ≤ (bi,si) < cp`）且 `paths_disjoint(&new.path, &facts[aid].path)` → 不按中间引用拒；后续通用冲突检查仍按路径判定（disjoint 放行；相交拒绝）。
**不改**：R1–R29/B8-R1..R16 既有语义；R16 原地点读祖先根拒绝；R13 保留窗口；R14 保留创建；R15 trait impl；R10/R27；R28/R2 闭包；R6 重赋值；R3/R4/R5 容器；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B8-R16 | B8-R17 | rustc |
|---|---|---|---|
| N1 `fn g(s:&mut SA){ s.a.add_mut(&mut s.b) }` | 拒（FP） | **允** | 允 |
| N8 `let r=&mut s; r.a.add_mut(&mut r.b)`；N10 局部 `s.a.add_mut(&mut s.b)` | 允 | 允（确认） | 允 |
| N4 嵌套 `o.a.a.bump(o.b+1)`；N5 reborrow；N7 `r.a.bump(r.b.a+1)` | 允 | 允（确认） | 允 |
| N2 `s.a.add_mut(&mut s.a)`；N3 `s.add_all(&mut s.b)` | 拒 | 拒（保持） | E0499 |
| N6 `rr.a.bump(s.b.a+1)`；N9 `r.a.add_mut(&mut s.b)`；N11 `r.a.add_mut(&mut s.a)` | 拒 | 拒（保持） | E0503/E0499 |
| R16 F_* 全部；R13/R14/R15；R-12 对照 11 用例 | 允/拒 | 保持；**11/11**（`r12-b8r17.json`；sha `0DD802F0…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `method_field_receiver_disjoint_mut_arg_allowed`（**4 允 + 4 拒**）：N1/N8/N4/N7 允；N2/N3/N9/N6 拒。
- `borrow_soundness` 115→**116**；总测试 1847→**1848**（1852/6/1846/1848）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 116/116；`method_receiver` 9/9；`nll_driver` 3/3；`closure_owned_capture` 7/7；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 116/checks 406）。
- 探针：`%TEMP%\b8r17-probe`（N1–N11）；rustc 对照 `%TEMP%\b8r17-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `14:43:08–14:58:37`（924.4s ≈15.4min；exit 0；1848 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `a2ac0398`；门期间无提交（HEAD 恒定）；B8-R17 只跑 CI。
- CI：**`a2ac0398` CI run `51910827189` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R17 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6–R17 为边界收口（不新增 P0/IR）**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **B8 R1–R40 重启**（用户 2026-12-25 23:0x；scheduled tasks 0；B7 归档 29/40；R24–R28 批待 P30）；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R17 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B8-R17 只在**保留窗口内**对**接收者临时事实**且**路径互不相交**的新事实豁免中间引用拒绝（`s.a.add_mut(&mut s.b)`/`r.a.add_mut(&mut r.b)`）；同字段（N2/N11）仍拒；整接收者 + 字段 mut（N3，路径 [] 与 [b] 相交）仍拒；经原地点读写（N6/N9）仍按 R16 拒；局部 `s.a.add_mut(&mut s.b)` 本就允许（N10）；`paths_disjoint` 仅前缀比较（`Segment` 等价含动态下标）→ 动态下标保守；跨分支保守；R16 读豁免、R13/R14 保留窗口、R15 trait impl 保持；R8–R12 语义保持；R28/R2 闭包边界；R6 重赋值；R3/R4/R5 容器；R1 数组元素路径精度；含 &mut 的 Vec 聚合/共享聚合等既有边界不变；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R17 未 clean/未独立复核**。
