# B8-R25（IR-78 [P0] 保守收口——Vec 元素 `&mut` 引用字段接收者 + 实参；含 R24 报告 W1/W2/B4/D5 更正）——2026-12-26

> **状态**：实现/测试完成；门/CI 回填 §5；**D226 更正：W1/W2/B4/D5 真实读（`let x = p.b`）rustc 报 E0503 拒；R24 报告 §4“rustc 允”不成立（`let _ = p.b` 探针不构成读）；Man 拒一致、非 FP；R25 不改允**；**v46 78/OPEN 8（P0 4：IR-01/02/03/78；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 61；CWL 1；FIXED 4；PARTIAL 4；closed 62；P0 40/36 闭**；**IR-78 [P0] OPEN（D224 登记；R25 保守收口完成；`bfcb0c29` 提交/门 1059.0s/1856/CI `51937899340` success/回填；待 Lead/P32c 复核/关闭；不自行关闭）**；**P31 已收口（`39d51f37`/verify `8af31022`）；P32 = B8 R22–R31（R22/R23/R24 已复核/verify；R25 待 P32；不预判 v47）**；**B7 归档 29/40**；**B8 R1–R24 已收口；R25 本轮收口 → 25/40=62.5%**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）；IR-68..72 CLOSED_BY_REVIEW（P30 `1286739c`/verify `ed765d6a`；D220）；IR-73..77 CLOSED_BY_REVIEW（P31 `39d51f37`/verify `8af31022`；D221）**；**B8-R25 未 clean/未独立复核**（P32c 待 R25；另批）；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R25 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-mir/src/lower.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1855→1856**；`borrow_soundness` 123→**124**；`checks` 406 不变；诊断码 102。

## 1. 背景/IR-78（B8-R25；B8-R24 `61d953a9` 代码；D224/D226）
**IR-78 [P0] OPEN**（R24 发现；D224 登记）：R21 lowering 对 **Vec 元素**里的 `&mut` 引用字段方法接收者（`v[0].r.bump(..)`；投影含 Vec 内部 `Field "ptr"`）自动重借用只把事实挂在容器 `v`（root=v，路径 `[ptr,Deref,Index,r,Deref]`），未解析到元素引用根 p/q → 有实参时实参读/借原根漏检（rustc E0503/E0502/E0499）：X1 `v[0].r.bump(p.b)`、X2 `...q.b`、X3 `...v[0].r.b+1`、X4 `v[0].r.add_mut(&mut *v[0].s)`、X5 `...&mut p`、X6 `...&mut q`、X7 `...p.a`；X8（+ 后续 `v[0].s.b`）已拒；嵌套 `vv[0][0]` 同类。R21 前 `copy v[0].r` 会拒（FP），R21 引入 FN；P31 未覆盖 Vec 元素接收者（覆盖缺口记录）。

## 2. 修（`crates/l-mir/src/lower.rs` R21 自动重借用条件——**保守收口，消 FN**）
- 接收者投影含 `Field "ptr"`（Vec 元素）且方法**有实参**（`!args.is_empty()`）→ **不自动重借用**，回落 `copy v[0].r` → `check_mut_ref_copy_out` 拒绝（「不能把 `&mut` 引用（`v.ptr.*[…].r`）按值复制出来」）。
- 零实参 `v[0].r.bump0()` 仍自动重借用允许（无实参无根冲突）；结构体字段接收者 `w.r.bump(..)` 不受影响（R21 保持）；`&` 字段/非接收者不变。
**不改**：check.rs；W1/W2/B4/D5 仍拒（**D226：rustc 亦 E0503 拒；非 FP；不改允**）；R22/R23/R24 check.rs 逻辑；R21 结构体接收者；R19/R20；R13–R18；`checks` 406；诊断码 102。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B8-R24 | B8-R25 | rustc |
|---|---|---|---|
| X1 `v[0].r.bump(p.b)`；X2 `...q.b`；X3 `...v[0].r.b+1`；X4 `...add_mut(&mut *v[0].s)`；X5 `...&mut p`；X6 `...&mut q`；X7 `...p.a` | **允（FN）** | **拒** | E0503/E0502/E0499 |
| X8 `...; let y=v[0].s.b`；Z11 嵌套 `vv[0][0]...` | 拒 | 拒（保持） | E0503 |
| Z1 `v[0].r.bump0()`；Z2 `bump0(); p.b`；Z7 `bump0(); v[0].s.b`；Z8 `bump0(); p.b=5`；Z9 `bump0()+p.b`；Z10 `bump0()+q.b`；Z12 嵌套零实参 | 允 | 允（保持） | 允 |
| Z3 `v[0].r.bump(1)`；Z4 `v[0].r.bump(z1)`；嵌套 vv 带实参 | 允 | **拒（保守 FP；代价）** | 允 |
| Z5 结构体 `w.r.bump(1)`；Z6 `w.r.bump(p.b)` | 允 / 拒 | 允 / 拒（保持） | 允 / E0503 |
| W1/W2/B4/D5 循环体真实读 | 拒 | 拒（**D226：rustc 亦 E0503 拒；非 FP**） | E0503 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b8r25.json`；sha `58449A09…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. R24 报告更正（D226）
- **W1/W2/B4/D5 不是 FP**：真实读（`let x = p.b`）rustc **E0503 拒**；R24 报告 §4 写的“rustc 允”源于探针 `let _ = p.b`（`let _` 不构成读）；Man 拒与 rustc 一致；**R25 不改允**（改允会引入新 FN）；D5 同（`let x = p.b` 形式 rustc E0503）。本报告与 R24 报告/P-247/21 §482/台账/17/三环同步更正。
- IR-78 仍 **OPEN**（D224 登记；R25 为保守收口，待 Lead/P32 复核决定关闭/转 CLOSED_BY_REVIEW 或保留）；R25 不自行关闭。

## 5. 测试
- 新增 `vec_elem_receiver_ir78_conservative`（**7 允 + 12 拒**）：Z1/Z2/Z7/Z8/Z9/Z10/Z5 允；X1–X8/Z11/Z3/Z4/Z6 拒。
- `borrow_soundness` 123→**124**；总测试 1855→**1856**（1860/6/1854/1856）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 124/124；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 124/checks 406）。
- 探针：`%TEMP%\b8r25-probe`（X1–X8、Z1–Z12）；rustc 对照 `%TEMP%\b8r25-rust`。

## 6. 全量门/CI（回填）
- 全量门：**通过：尝试1 `18:58:13–19:15:55`（1059.0s ≈17.7min；exit 0；1856 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `bfcb0c29`；门期间无新提交（HEAD 保持 `bfcb0c29`）；B8-R25 只跑 CI。
- CI：**`bfcb0c29` CI run `51937899340` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R25 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v46 78/OPEN 8（P0 4：IR-01/02/03/78；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 61；CWL 1；FIXED 4；PARTIAL 4；closed 62；P0 40/36 闭**；**IR-78 [P0] OPEN（D224；R25 保守收口完成；待 Lead/P32c 复核/关闭；不自行关闭）**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D214）；IR-68..72 CLOSED_BY_REVIEW（P30 `1286739c`/verify `ed765d6a`；D220）；IR-73..77 CLOSED_BY_REVIEW（P31 `39d51f37`/verify `8af31022`；D221）**；**P31 已收口；P32 = B8 R22–R31（R22/R23/R24 已复核/verify；R25 待 P32；不预判 v47）**；B7 归档 29/40；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R25 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 7. 边界（诚实）
- B8-R25 以**保守拒**消 IR-78 FN：Vec 元素 `&mut` 引用字段接收者**有实参**一律不自动重借用 → 拒；零实参仍允许；结构体字段接收者不变。**代价（已知 FP；候选后续真正根解析）**：`v[0].r.bump(1)`（Z3）、`v[0].r.bump(z1)`（Z4）等有实参但不涉元素根的合法调用由旧 FP 变拒（旧 R24 允、rustc 允）；后续方向：自动重借用解析到元素引用根 p/q（r→p、s→q）并按 v 被借/根读判冲突，或实参只含标量/无关局部时允许。**W1/W2/B4/D5 非 FP（D226：rustc E0503 拒；Man 拒一致；不改允）**；R21 结构体字段接收者（M1 拒/M2 允）保持；R22/R23/R24 字段引用读保持；R19/R20/R13–R18/R8–R12 保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R25 未 clean/未独立复核**；**IR-78 未关闭**。
