# B8-R24（Vec 元素里的 `&mut` 引用字段读后读根——**R23 边界 FP 修复；同时发现 R21 Vec 元素接收者 FN 候选 IR-78（未修，报 Lead）**）——2026-12-26

> **Lead correction（D226，2026-12-26 18:5x）**：**§4 W1/W2/B4 的“rustc 允”不成立**。verify `06c64e2c` 与 independent P32c 均实测 **Rust E0503 拒**；Man R21–R24 拒与 Rust 一致。**R25 不应把 W1/W2/B4 改允**（否则引入新 FN）；**D5 待 R25/独立测试**。R25 正确方向：**仅修 IR-78（X1–X7 改拒、X8 保持）**，并更正 R24 报告；若 R25 已改允 W1/W2/B4，须报候选/回退。IR-78 仍 OPEN（v46）；不预判 v47。


> **状态**：实现/测试完成；门/CI 回填 §5；**D219 恢复（用户 2026-12-26 17:03「全部开始干活」）；D221 P31 收口：IR-73..77 CLOSED_BY_REVIEW；v45 77/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 61；CWL 1；FIXED 4；PARTIAL 4；closed 62；P0 39/36 闭**；**P31 已收口（`39d51f37`/verify `8af31022`）；P32 = B8 R22–R31（R22 起；不预判 v46）；P32a 独立 R22 通过（verify `92ab3b70`）；R23/R24 待 P32**；**B7 归档 29/40**；**B8 R1–R23 已收口；R24 本轮收口 → 24/40=60%**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）；IR-68..72 CLOSED_BY_REVIEW（P30 `1286739c`/verify `ed765d6a`；D220）；IR-73..77 CLOSED_BY_REVIEW（P31 `39d51f37`/verify `8af31022`；D221）**；**IR-78 [P0] OPEN（R24 发现；R21–R24 Vec 元素 `&mut` 接收者自动重借用 FN；D224 登记；R25 预期修；P31 覆盖缺口记录；未修/未关闭）**；**R6–R9 边界收口（FP）；R10（FN）；R11（FP）；R12（FN+FP）；R13–R15（FP）；R16–R18（FP+FN/FP）；R19–R20（FP）；R21 lowering FP；R22–R23 字段引用读 FP；R24 Vec 元素字段引用读 FP + 新 P0 候选 IR-78**；**B8-R24 未 clean/未独立复核**（P32 另批）；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R24 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1854→1855**；`borrow_soundness` 122→**123**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B8-R24；B8-R23 `57fa1a0d` 代码；rustc 1.100.1 对照）
Vec 元素聚合含 `&mut` 引用字段（`v: Vec<W24>`；`W24 { r: &mut Pair, s: &mut Pair, k: i64 }`），经元素字段引用读（`v[0].r.b`）后读根（`p.b`/`q.b`）在**二元/调用实参/聚合字段**中——Rust NLL：`v[0]` 访问是 v 的最后使用（v 之后不再用）→ 元素内 &mut 借用按 NLL 结束 → 后续读根允；旧 `ref_field_strip_prefix` 只认结构体字段前缀 `[Field r]`（W 直接持有），Vec 元素投影 `[Field ptr, Deref, Index, Field r, Deref]` 与 R5 元素事实（`holder==v, holder_path==[]`）不命中 → 拒：
```man
let mut v: Vec<W24> = vec_new()
vec_push(v, W24(&mut p, &mut q, 7i64))
let x: i64 = v[0].r.b + p.b    // V1：旧拒（无法读取 p.b：它正被 &mut p 借用）；rustc 允
```
- **FP（旧拒；rustc 允）**：V1 `v[0].r.b + p.b`；V2 `v[0].r.b + q.b`；V6 `f(v[0].r.b, p.b)`；V7 `(v[0].r.b, p.b)`；V18 `v[0].s.b + q.b`；Y1 `v[0].k + p.b`（普通字段读同 v 最后使用）；Y2/Y3/Y5 同。
- **保持拒（rustc 拒）**：V4 `v[0].r.b+p.b; let y=v[0].s.b`（v 后续仍用；E0503）；V8 `p.b + v[0].r.b`（根在前）；V10 `f(v[0].r.b,p.b); v[0].s.b`；V12 `f(p.b, v[0].r.b)`；Y6 `v[0].k+p.b; v[0].k`；均保持拒。
- 根因：`ref_field_strip_prefix` 只匹配 `holder_path==prefix`（结构体字段）；Vec 元素事实 `holder_path==[]`、投影首 Deref 前为 `[Field "ptr"]`。

## 2. 修（`crates/l-borrow/src/check.rs`）
- `ref_field_strip_prefix` 增 **Vec 元素**情形：首 Deref 前 prefix 为 `[Field "ptr"]` 且 local 类型为 `Vec(_)`、存在事实 `holder==local && holder_path==[]` → 返回 `Some(vec![])`（与 `*h` 同：剥 holder 全部事实）；R22 Binary 改为直接调用该 helper（原内联逻辑等价迁移）；R8 Call/R12 Aggregate 共用同一 helper（R23 已接）。
- 行为：V1/V2/V6/V7/V18/Y1 允（旧 FP 修复）；V4/V8/V10/V12/Y6 拒（保持）；V3/V9/V17/R-12/示例 19 保持。
**不改**：R21 lowering；R22 结构体字段逻辑；R23 R8/R12 结构体字段逻辑；R19/R20；R13–R18；`checks` 406；诊断码 102。

## 3. ⚠ IR-78 [P0] OPEN（R24 发现；**D224 登记为 OPEN；未在本轮修复/未关闭；R25 预期修**）
**Vec 元素 `&mut` 引用字段方法接收者自动重借用（R21 lowering）事实根记录错误 → FN**：R21 对 `w.r.bump(..)` 结构体字段接收者正确解析到根 p（`w.r.bump(p.b)` M1 仍拒）；但对 **Vec 元素**接收者 `v[0].r.bump(..)`，自动重借用 `_t = &mut *v[0].r` 的事实记录为 `root=v, path=[Field ptr, Deref, Index, Field r, Deref]`（而非元素引用根 p）→ 实参读原根 `p.b`/`q.b` 时 roots 不同不冲突 → 漏检（rustc 拒）：
| 用例 | Man（R24） | rustc 1.100.1 |
|---|---|---|
| X1 `v[0].r.bump(p.b)` | **允（FN）** | E0503 |
| X2 `v[0].r.bump(q.b)` | **允（FN）** | E0503（v 经 `v[0]` 使用使 v.s 借 q 活） |
| X3 `v[0].r.bump(v[0].r.b+1)` | **允（FN）** | E0502（v 已被可变借） |
| X4 `v[0].r.add_mut(&mut *v[0].s)` | **允（FN）** | E0499 |
| X5 `v[0].r.add_mut(&mut p)` | **允（FN）** | E0499 |
| X6 `v[0].r.add_mut(&mut q)` | **允（FN）** | E0499 |
| X7 `v[0].r.bump(p.a)` | **允（FN）** | E0503 |
| X8 `v[0].r.bump(p.b); let y=v[0].s.b` | 拒（一致） | E0503 |
- 根因：R21 lowering 自动重借用事实未对 Vec 元素字段引用解析到元素引用根 p/q（R5 元素事实 `holder==v, holder_path==[]` 未参与解析）；R21 前 `copy v[0].r` 会拒（FP），R21 自动重借用后变成 allow（FN）。
- 影响/处理：**R21 已随 P31 复核通过**（P31 未覆盖 Vec 元素接收者；P31 覆盖缺口记录）；**D224 已登记 IR-78 [P0] OPEN；R25 预期修**；**R24 不自行关闭、不改变 P31/v45/v46**；修复方向（供后续）：R21 自动重借用事实解析走 Vec 元素字段→根 p/q（并按 R5 元素事实映射 r→p、s→q），同时保留 v 被可变借/根读冲突（X2–X6）；或对未解析的 Vec 元素接收者保守拒绝（消 FN、留 FP）。
- 复现：`%TEMP%\b8r24-probe\X1..X8`（rustc 对照 `%TEMP%\b8r24-rust\full_x*.rs`）；探针/截图不入库。

## 4. 残留/更正（D226：W1/W2/B4/D5 **非 FP**；`let _ = p.b` 探针误差）
**D226 更正（2026-12-26 18:5x；P32c + verify `06c64e2c`）**：W1 `while w.r.b>0 && i<1 { let x=p.b; i+=1 }`、W2 `...; let y=w.r.a`、B4 `while w.r.b>0 { let x=q.b }`、D5 的**真实读** rustc 报 **E0503 拒**（`cannot use p.b because it was mutably borrowed`）；R24 原探针 `let _ = p.b` 不构成读 → 误得“rustc 允”。Man 拒与 rustc 一致，**不是 FP**；**R25 不改允**（改允会引入新 FN）；写体 B5/W1b 仍拒、根在前 W3 仍拒、循环后先读根再 `w.r.a` W9 仍拒、z2 仍拒（一致）。残留 FP 候选：Vec 元素接收者带实参保守拒（Z3/Z4；R25 代价，见 R25 报告）。

## 5. 行为（FP 修复实测；rustc 1.100.1 对照）
| 用例 | B8-R23 | B8-R24 | rustc |
|---|---|---|---|
| V1 `v[0].r.b + p.b`；V2 `+ q.b`；V6 `f(v[0].r.b,p.b)`；V7 `(v[0].r.b,p.b)`；V18 `v[0].s.b+q.b`；Y1 `v[0].k+p.b` | 拒（FP） | **允** | 允 |
| V4 `...; v[0].s.b`；V8 `p.b+v[0].r.b`；V10；V12；Y6 | 拒 | 拒（保持） | E0503 |
| V3 `v[0].r.b+v[0].s.b`；V9 `v[0].r.b+v[0].r.a`；V17 `v[0].r.b+v[1].r.b` | 允 | 允（确认） | 允 |
| X1–X7 Vec 接收者（见 §3） | 允（FN） | 允（**FN 候选 IR-78**） | 拒 |
| W1/W2/B4/D5 循环体读根 | 拒 | 拒（**D226 更正：rustc E0503 拒；非 FP**） | E0503 拒 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b8r24.json`；sha `4483DFBD…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 6. 测试
- 新增 `vec_elem_ref_field_read_allowed`（**6 允 + 5 拒**）：V1/V2/V6/V7/V18/Y1 允；V4/V8/V10/V12/Y6 拒；IR-78 候选不在测试中断言为允（避免固化 FN）；W1/W2/B4/D5 经 D226 更正为 Rust 拒（非 FP），R25 不改。
- `borrow_soundness` 122→**123**；总测试 1854→**1855**（1859/6/1853/1855）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 123/123；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 123/checks 406）。
- 探针：`%TEMP%\b8r24-probe`（V1–V18、Y1–Y6、X1–X8、K6*、W*、B*、D*、M1）；rustc 对照 `%TEMP%\b8r24-rust`。

## 7. 全量门/CI（回填）
- 全量门：**通过：尝试1 `18:32:44–18:49:03`（975.6s ≈16.3min；exit 0；1855 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `61d953a9`；门期间/门后他人 docs-only 提交（D224 IR-78 登记 `123c5e11`）未改代码；B8-R24 只跑 CI。
- CI：**`61d953a9` CI run `51935210961` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R24 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **D224：IR-78 [P0] OPEN（R24 发现；R21–R24 Vec 元素接收者 FN；R25 预期修；P31 覆盖缺口记录）；v46 78/OPEN 8（P0 4：IR-01/02/03/78；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 61；CWL 1；FIXED 4；PARTIAL 4；closed 62；P0 40/36 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D214）；IR-68..72 CLOSED_BY_REVIEW（P30 `1286739c`/verify `ed765d6a`；D220）；IR-73..77 CLOSED_BY_REVIEW（P31 `39d51f37`/verify `8af31022`；D221）**；**P31 已收口；P32 = B8 R22–R31（R22 起；P32a R22 verify 通过 `92ab3b70`；P32b R23 复核通过 `07effaad`；R24 待；不预判 v47）**；B7 归档 29/40；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R24 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 8. 边界（诚实）
- B8-R24 只把「Vec 元素字段引用读」纳入 `ref_field_strip_prefix`（二元/调用实参/聚合字段；含普通字段读 Y1）；w/v 后续仍用保守不剥离（V4/V10/Y6）；根在前仍拒（V8/V12）；跨分支保守；R21 Vec 接收者 FN 候选 **IR-78 未修**（§3，报 Lead/P32）；W1/W2/B4/D5 **D226 更正为 Rust E0503 拒、非 FP（不改允）**（§4）；R21 结构体字段接收者（M1 拒/M2 允）保持；R22/R23 结构体字段保持；R19/R20/R13–R18/R8–R12 保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R24 未 clean/未独立复核**。
