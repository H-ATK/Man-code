# B9-R3（**IR-80 CLOSED_BY_REVIEW（D239）（D238）**：循环回边字段引用读+根 FN；`loop_uses_any` 保守收口；B9 第三轮）——2026-12-26

> **状态**：实现/测试完成；门/CI 回填 §6；**D237：B9-R2 收口 2/40（`7fa90759`/回填 `e958ce17`；门 827.5s/1863；CI `51961728155` success；borrow 131；S7/S7b/S7c R1 拒→R2 允；S7e/S7f R1 已允（报告更正）；S7d/S7g 拒；array X3/X4 FP→B9-R3+；无新 IR；P33b `36116c04`）；B9-R3 WIP**；**v49 79/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；closed 64；P0 41/38 闭**；**IR-78/IR-79 CLOSED_BY_REVIEW（D227/D230；不重开）**；**B9-R3 未 clean/未独立复核**（P33 R3–R10 待；按批）；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1863→1864**；`borrow_soundness` 131→**132**；`checks` 406 不变；诊断码 102。

## 1. ⚠ IR-80 CLOSED_BY_REVIEW（D239）（B9-R3 发现；**D238 登记 OPEN；B9-R3 保守收口；R4+ 根解析；未关闭；不自行关闭**）
**循环回边字段引用读+根 FN**：R22/R8/R12 的 `used_later` 只按程序顺序线性扫后续 stmt，漏掉**循环回边**——`for i in 0..3 { w.r.b + p.b }` 中 `w.r.b` 是 lhs，但下一轮还会再借 `w.r`（回边）；rustc 以 E0503 拒，旧 Man 剥离后允 = **FN**：
- **M4** `for i in 0..3 { s += w.r.b + p.b + i }`；**N4** `for ... { let x = w.r.b + p.b; ... }`；**N8** `for ... { if w.r.b>0 { s += w.r.b + p.b } ... }`；
- **P1** `for ... { s += f(w.r.b, p.b) + i }`（R8）；**P2** `for ... { let t = (w.r.b, p.b); ... }`（R12）；
- **P3** `let r = &mut *w.r; for ... { s += r.b + p.b + i }`（重借用局部在循环内使用，R29 祖先剥离）；**P4** `for ... { s += w.r.b + q.b + i }`（其它根 q）；
- 以上旧（B9-R2）Man 允（exit 0）而 rustc **E0503 拒**（经 B9-R3 修复后全部改拒）；**D238 已登记 IR-80 CLOSED_BY_REVIEW（D239）；待 P33 复核/关闭；B9-R3 不自行关闭**。
- **保持允（rustc 允；可达表自然判）**：M3 `for i in 0..w.r.b { s += p.b+i }`；N2 `while w.r.b>0 { let x=p.b; i+=x; break }`；N7 `while w.r.b>0 { s += w.r.b+p.b; break }`（break 无回边 → 无环）；N9 `for i in 0..w.r.b { ... } let y=p.b`；P5 `for i in 0..(w.r.b+p.b)`（range 在 preheader）；M1 `match w.r.b { 0=>p.b, _=>p.a }`。
- **保持拒（rustc 拒）**：N3 `for ... { let x=w.r.b; s+=x+p.b }`、N5 根在前、N6 后 `w.r.a`（E0503）。

## 2. 修（`crates/l-borrow/src/check.rs`）
- 新增 `loop_uses_any(f, types, bi, si, holders)`：可达表（BFS）找回边 `u→v`（`reach[v][u]`）；循环块 = `v` 可达且可达 `u`（含 `u`）；若当前 `(bi,si)` 在该循环内，且循环 stmts / 终结符（SwitchInt discriminant / Return value）使用 `holders` 任一局部 → `true`。
- R22 Binary / R8 Call / R12 Aggregate：剥离前 `holders = {h} ∪ {祖先 holders}`；`used_later |= loop_uses_any(...)` → 循环内持有者仍用 → 不剥离 → 拒（M4/N4/N8/P1/P2/P3/P4 改拒）；`for` range 在 preheader（不在循环块）→ P5 仍允；break 无回边（N2/N7）仍允；M3/N9/M1 保持允。
**不改**：IR-78/IR-79 结论（CLOSED_BY_REVIEW；不重开）；Z3/Z4 已允；array X3/X4 仍 FP（B9-R5+）；Vec X3/X4 非 FP；S7 嵌套重借用保持允（B9-R2）；R25–R29 字段引用读/数组/Vec/结构体/重借用；R22/R23/R21；R19/R20/R13–R18；`checks` 406；诊断码 102。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B9-R2 | B9-R3 | rustc |
|---|---|---|---|
| M4 `for ... { s += w.r.b+p.b+i }`；N4 `let x=w.r.b+p.b`；N8 嵌套 if；P1 `f(w.r.b,p.b)`；P2 `(w.r.b,p.b)`；P3 `r=&mut *w.r; for ... { r.b+p.b }`；P4 `w.r.b+q.b` | **允（FN）** | **拒** | E0503 |
| M3 `for i in 0..w.r.b { s+=p.b+i }`；N2 `while ... { let x=p.b; ...; break }`；N7 `while ... { s+=w.r.b+p.b; break }`；N9；P5 `for i in 0..(w.r.b+p.b)`；M1 `match w.r.b` | 允 | 保持允 | 允 |
| N3 `let x=w.r.b; s+=x+p.b`；N5 根在前；N6 后 `w.r.a` | 拒 | 拒（保持） | E0503 |
| array X3/X4；Vec X3/X4；S7 嵌套重借用 | — | 拒（array FP；Vec 非 FP）/ 允 | 允 / E0502·E0499 / 允 |
| R25–R29 回归 | — | 保持（`borrow_soundness` 132/132） | 允/拒一致 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b9r3.json`；sha `1FE70E0E…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `loop_body_field_ref_read_fp_closed`（**8 拒 + 6 允**）：拒 M4/N4/N8/P1/P2/P3/P4/N3；允 M3/N2/N7/N9/P5/M1。
- `borrow_soundness` 131→**132**；总测试 1863→**1864**（1868/6/1862/1864）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 132/132；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 132/checks 406）。
- 探针：`%TEMP%\b9r3-probe`（M1–M7、N1–N9、P1–P5）；rustc 对照 `%TEMP%\b9r3-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `22:54:59–23:09:26`（862.9s ≈14.4min；exit 0；1864 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=1）；孤儿 0）**；开跑 HEAD `b127669d`；门期间/门后他人 docs-only 提交（D238 IR-80 登记 `c68500cb`）未改代码；B9-R3 只跑 CI。
- CI：**`b127669d` CI run `51964280244` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B9-R3 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **D238：IR-80 CLOSED_BY_REVIEW（D239）（B9-R3 发现循环回边字段引用读+根 FN；M4/N4/N8/P1/P2/P3/P4 B9-R2 允→R3 拒；Rust E0503；`loop_uses_any` 保守收口；R4+ 根解析；未关闭）；v51 80/OPEN 7（P0 4：IR-01/02/03/80；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；closed 64；P0 42/38 闭**；**IR-78/IR-79 CLOSED_BY_REVIEW（D227/D230；不重开）**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D214）；IR-68..72 CLOSED_BY_REVIEW（P30 `1286739c`/verify `ed765d6a`；D220）；IR-73..77 CLOSED_BY_REVIEW（P31 `39d51f37`/verify `8af31022`；D221）**；**⚠ 新 P0 候选 IR-80（B9-R3 发现；循环回边 FN；B9-R3 保守收口；未登记/未关闭；报 Lead）**；**array X3/X4 仍 FP→B9-R5+**；**B8/P32 归档（R22–R29；R30–R31 未跑；P32 终稿 R22–R29；task-90/91 completed）**；**P33 = B9 R1–R10（B9-R1 已复核/verify；R2 复核；R2 verify 待；R3–R10 待；P33 终稿待；不预判 v50）**；B8 归档 29/40；B7 归档 29/40；**B9 3/40**；**D178** C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- **⚠ IR-80 CLOSED_BY_REVIEW（D239）（D238；B9-R3 发现；B9-R3 保守收口改拒；R4+ 根解析；待 P33 复核/关闭；不自行关闭）**：循环回边字段引用读+根 FN（M4/N4/N8/P1/P2/P3/P4）；旧允 → 拒；break 无回边场景（N2/N7）与 range preheader（P5）按可达表仍允（匹配 rustc）；循环检测保守（嵌套循环/跨分支按可达表）；**array X3/X4 仍 FP（B9-R4+ 未修）**；Vec X3/X4 非 FP；Z3/Z4 已允；S7 保持允；IR-78/IR-79 保持 CLOSED_BY_REVIEW；R25–R29 保持；R22/R23/R21 结构体保持；R19/R20/R13–R18/R8–R12 保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R3 未 clean/未独立复核**；**IR-80 未登记/未关闭**。
