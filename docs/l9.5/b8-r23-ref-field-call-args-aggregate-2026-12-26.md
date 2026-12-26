# B8-R23（经 `&mut` 引用字段读在调用实参/聚合字段——**R22 残留 C1–C3 收口 / R8/R12 边界 FP 修复；不新增 P0/IR**）——2026-12-26

> **状态**：实现/测试完成；门/CI 回填 §5；**D219 恢复（用户 2026-12-26 17:03「全部开始干活」）；D221 P31 收口：IR-73..77 CLOSED_BY_REVIEW；v45 77/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 61；CWL 1；FIXED 4；PARTIAL 4；closed 62；P0 39/36 闭**；**P31 已收口（`39d51f37`/verify `8af31022`）；P32 = B8 R22–R31（R22 起；不预判 v46）**；**B7 归档 29/40**；**B8 R1–R22 已收口；R23 本轮收口 → 23/40=57.5%**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）；IR-68..72 CLOSED_BY_REVIEW（P30 `1286739c`/verify `ed765d6a`；D220）；IR-73..77 CLOSED_BY_REVIEW（P31 `39d51f37`/verify `8af31022`；D221）**；**R6–R9 为边界收口（FP 修复）；R10 为 R27/R1 边界收口（FN 修复）；R11 为 R8 边界收口（FP 修复）；R12 为 R8/R24 边界收口（FN+FP 修复）；R13–R15 为 R27 边界收口（FP 修复）；R16–R18 为 R13 边界收口（FP+FN/FP 修复）；R19–R20 为赋值求值序边界收口（FP 修复）；R21 为 `&mut` 引用字段方法接收者边界收口（lowering 修复 FP）；R22–R23 为 R11/R8/R12 字段引用读边界收口（FP 修复；均不新增 P0/IR）；`57fa1a0d` 提交/门 884.0s/1854/CI `51931952350` success/回填；**B8-R23 未 clean/未独立复核**（P32 = B8 R22–R31 另批；P32a 仅 R22 通过）**；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R23 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1853→1854**；`borrow_soundness` 121→**122**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B8-R23；B8-R22 `0b2b508c` 代码；rustc 1.100.1 对照）
经 `&mut` 引用字段读（`w.r.b`）后读根（`p.b`）在**调用实参**/`Tuple`/`Array` 字段中——Rust NLL：该实参/字段是 `w.r` 借用最后使用（w 之后不再用）→ 后续实参/字段读 p.b 允；旧 R8 实参 / R12 聚合只剥离 `*h` 引用局部形式 → 拒（R22 残留 C1–C3）：
```man
let z: i64 = f23(w.r.b, p.b)        // C1：旧拒（无法读取 p.b：它正被 &mut p 借用）；rustc 允
let t: (i64, i64) = (w.r.b, p.b)    // C2：旧拒；rustc 允
let a: [i64; 2] = [w.r.b, p.b]      // C3：旧拒；rustc 允
```
- **FP（旧拒；rustc 允）**：C1 `f(w.r.b, p.b)`；C2 `(w.r.b, p.b)`；C3 `[w.r.b, p.b]`；C6 `f(w.r.b, q.b)`（w.s 未用已死）；C7 `f(w.r.b, w.s.b)`；C10 `(w.r.b, w.s.b)`。
- **保持拒（rustc 拒）**：C8 `f(w.r.b,p.b); let y=w.s.b`（w 后续仍用；E0503）；C9 `f(p.b, w.r.b)`（根在前）；C11 `(p.b, w.r.b)`；C12 `[w.r.b,p.b]; let y=w.s.b`；M1 `w.r.bump(p.b)`（方法接收者两阶段 + 原地点读；E0503）；M2 `w.r.bump(w.r.b+1)` 仍允（R21/R22 语义）。
- 根因：R8（`arg_places`）与 R12 聚合字段只识别「引用局部 + 首投影 Deref」的 `*h`，未识别经结构体字段的 `&mut` 引用读（投影 `[Field r, Deref, ...]`，事实 `holder==w, holder_path==[Field r]`）。

## 2. 修（`crates/l-borrow/src/check.rs`）
- 新增 `fn ref_field_strip_prefix(f, types, facts, state, p) -> Option<Vec<Segment>>`：引用局部首投影 Deref → `Some(vec![])`（旧行为，剥离 holder 全部事实）；否则取第一处 Deref 前的字段段 `prefix`，若存在事实 `holder==p.local && holder_path==prefix` → `Some(prefix)`；否则 `None`。
- R8 Call 逐实参：`arg_places` 存 `(h, Option<prefix>)`；当前实参 ai 求值前，对每个较早实参 ap（`Some((h, Some(prefix)))`）若 `w` 在**当前及后续实参/后续 stmt** 不再用（跳过 overflow_flag 不适用此处）→ 剥离 `holder_path==prefix` 事实；若当前及后续实参**不经 w**，同时剥离 `w` 的其它字段借用（C6/C7；w.s 未用已死）；后续经 w 保留（C10/C7）。
- R12 Aggregate 逐字段：同一 `ref_field_strip_prefix`；字段 i 为 w.r 借用最后使用 → 后续字段/后续 stmt 前剥离该 holder_path 事实 +（后续字段不经 w 时）w 其它字段事实。
**不改**：R8 引用局部 `*h` 旧行为；R12 聚合重挂/`agg_has_ref`（仅含引用聚合）；R22 Binary；R21 lowering；R19/R20 赋值；R16/R17/R18 方法两阶段；R13/R14 保留窗口；R15 trait impl；R1–R29/B8-R1..R22 既有语义；`checks` 406；诊断码 102。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B8-R22 | B8-R23 | rustc |
|---|---|---|---|
| C1 `f(w.r.b, p.b)`；C2 `(w.r.b, p.b)`；C3 `[w.r.b, p.b]` | 拒（FP） | **允** | 允 |
| C6 `f(w.r.b, q.b)`；C7 `f(w.r.b, w.s.b)`；C10 `(w.r.b, w.s.b)` | 拒（FP） | **允** | 允 |
| C8 `f(w.r.b,p.b); let y=w.s.b`；C9 `f(p.b, w.r.b)`；C11 `(p.b, w.r.b)`；C12 `[w.r.b,p.b]; let y=w.s.b` | 拒 | 拒（保持） | E0503 |
| M1 `w.r.bump(p.b)`；M2 `w.r.bump(w.r.b+1)` | 拒 / 允 | 拒 / 允（保持） | E0503 / 允 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b8r23.json`；sha `E31A2B5A…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `ref_field_read_in_call_and_aggregate_allowed`（**5 允 + 5 拒**）：C1/C2/C3/C10/C6 允；C8/C9/C11/C12/M1 拒。
- `borrow_soundness` 121→**122**；总测试 1853→**1854**（1858/6/1852/1854）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 122/122；`nll` 2/2；`l-mir` 53/0；`method_receiver` 9/9；`nll_driver` 3/3；`closure_owned_capture` 7/7；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 122/checks 406）。
- 探针：`%TEMP%\b8r23-probe`（C1–C12、M1–M2）；rustc 对照 `%TEMP%\b8r23-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `18:03:04–18:17:51`（884.0s ≈14.7min；exit 0；1854 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `57fa1a0d`；门期间/门后他人 docs-only 提交（D223/task-87/verify P32a `92ab3b70`）未改代码；B8-R23 只跑 CI。
- CI：**`57fa1a0d` CI run `51931952350` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R23 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。**P32a 独立 R22 通过（verify `92ab3b70`；R21→R22 仅 R21_S6 1 diff）；R23 未独立复核（P32 待 R23–R31 收口）。**
- **v45 77/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 61；CWL 1；FIXED 4；PARTIAL 4；closed 62；P0 39/36 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D214）；IR-68..72 CLOSED_BY_REVIEW（P30 `1286739c`/verify `ed765d6a`；D220）；IR-73..77 CLOSED_BY_REVIEW（P31 `39d51f37`/verify `8af31022`；D221）**；**R6–R23 为边界收口（不新增 P0/IR）**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **D219 恢复**；**P31 已收口；P32 = B8 R22–R31（R22 起；不预判 v46）；P32a 独立 R22 通过（verify `92ab3b70`）；R23 待 P32**；B7 归档 29/40；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R23 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B8-R23 只把「经字段 `&mut` 引用读（holder_path 命中）」扩展到 **R8 调用实参** 与 **R12 聚合字段**；`w` 在后续实参/字段/后续 stmt 仍用 → 保守不剥离（C8/C12）；根在前（C9/C11）仍拒；方法实参（M1）仍按两阶段/原地点拒；聚合字段的 `&mut` 聚合字段（`Pm(&mut..)`）仍不剥离；R22 Binary 保持；R12 重挂仅含引用聚合不变；跨分支保守；R13/R14 保留窗口、R15 trait impl、R16/R17/R18 方法两阶段、R19/R20 赋值/复合赋值、R21 lowering 保持；R8–R12 语义保持；R28/R2 闭包边界；R6 重赋值；R3/R4/R5 容器；R1 数组元素路径精度；含 &mut 的 Vec 聚合/共享聚合等既有边界不变；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R23 未 clean/未独立复核**。
