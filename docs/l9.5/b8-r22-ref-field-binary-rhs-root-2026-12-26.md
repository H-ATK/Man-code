# B8-R22（经 `&mut` 引用字段读后读根——**R21 残留 S6 收口 / R11 边界 FP 修复；不新增 P0/IR**）——2026-12-26

> **状态**：实现/测试完成；门/CI 回填 §5；**D219 恢复（用户 2026-12-26 17:03「全部开始干活」）；D220 P30 收口：IR-68..72 CLOSED_BY_REVIEW；D221 P31 收口：IR-73..77 CLOSED_BY_REVIEW；v45 77/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 61；CWL 1；FIXED 4；PARTIAL 4；closed 62；P0 39/36 闭**；**P31 已收口（B8 R1–R21；`39d51f37`/`8af31022`）；P32 = B8 R22–R31（R22 起；不预判 v46）**；**B7 归档 29/40**；**B8 R1–R21 已收口；R22 本轮收口 → 22/40=55%**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）；IR-68..72 CLOSED_BY_REVIEW（P30 `1286739c`/verify `ed765d6a`；D220）；IR-73..77 CLOSED_BY_REVIEW（P31 `39d51f37`/verify `8af31022`；D221）**；**R6–R9 为边界收口（FP 修复）；R10 为 R27/R1 边界收口（FN 修复）；R11 为 R8 边界收口（FP 修复）；R12 为 R8/R24 边界收口（FN+FP 修复）；R13–R15 为 R27 边界收口（FP 修复）；R16–R18 为 R13 边界收口（FP+FN/FP 修复）；R19–R20 为赋值求值序边界收口（FP 修复）；R21 为 `&mut` 引用字段方法接收者边界收口（lowering 修复 FP）；R22 为 R21 残留 S6 收口 / R11 边界收口（FP 修复；均不新增 P0/IR）**；**B8-R22 未 clean/未独立复核**；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R22 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1852→1853**；`borrow_soundness` 120→**121**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B8-R22；B8-R21 `0215873d` 代码；rustc 1.100.1 对照）
二元 lhs 经**结构体 `&mut` 引用字段**读（`w.r.b`；`w: W22{r:&mut Pair, s:&mut Pair}`），rhs 读该字段借用的根（`p.b`）——Rust NLL：lhs 是 `w.r` 借用的最后使用（`w` 之后不再用）→ 求值 rhs 时 `w.r` 借 `p` 已结束 → 允；旧 R11 只剥离 `*h` 形式 → 拒（R21 残留 S6）：
```man
let w: W22 = W22(&mut p, &mut q)
let x: i64 = w.r.b + p.b   // S6：旧拒（无法读取 p.b：它正被 &mut p 借用）；rustc 允
```
- **FP（旧拒；rustc 允）**：S6 `w.r.b + p.b`；S6d `w.r.b + q.b`（`w.s` 借用 q 未被使用 → NLL 已死）；S6e `w.r.b + w.r.b`；S6b `w.r.b + w.s.b`；S7 `w.r.a + w.r.b`；S8 `w.r.a + w.s.b`。
- **保持拒（rustc 拒）**：S6g `w.r.b + p.b; let y=w.s.b`（w 后续仍用 → E0503）；S6h `w.r.b + p.b; let y=w.r.a`；R1 `p.b + w.r.b`（根在前）；R2 `w.r.b + q.b; let y=w.s.b`（q.b 读时 w.s 仍活）。
- **已知残留（Rust 允、本实现仍拒；候选 R23+，未在本轮通过）**：C1 `f(w.r.b, p.b)`（调用实参）；C2 `(w.r.b, p.b)`（Tuple）；C3 `[w.r.b, p.b]`（Array）——R8/R12 只处理 `*h` 形式；C4 `z = w.r.b + p.b`、C5 `vec_push(v, w.r.b); p.b` 已允。
- 根因：`w` 的字段借用事实 `holder==w`、`holder_path=[Field r]`（root p）/`[Field s]`（root q）；R11 只认 lhs 操作数 local 是 `Ref` 且首投影 `Deref`（`*h`），不认经字段 `&mut` 引用的读（投影 `[Field r, Deref, ...]`）。

## 2. 修（`crates/l-borrow/src/check.rs`，R11 `Rvalue::Binary/BinaryUnchecked`）
- lhs 首投影 Deref 且 local 为引用局部：保持旧行为（剥离该 holder 全部事实）。
- 否则找 lhs 投影中第一处 `Deref` 的下标 `d`；若 `d ≥ 1`，取 `prefix = projections[..d]` 的 `Segment` 段（如 `[Field r]`）；若 `state` 存在事实 `holder == lhs.local && holder_path == prefix` → 视为「经字段引用读」，进入下面剥离：
  - 计算 `used_later`：rhs 用 `w`，或后续 stmt 用 `w`（跳过 `OverflowFlag`）→ 保守不剥离。
  - `!used_later` 时求值 rhs 前剥离：① `holder_path == prefix` 的事实（该字段借用，root p）；② 若 rhs **不经 w** 读（`w` 不在 rhs 使用集），同时剥离 `w` 的其它字段事实（未再使用的字段借用按 NLL 已死——`w.r.b + q.b` S6d；rustc 允）；rhs 经 w（`w.s.b`/`w.r.a`）则保留其它字段事实（S6b/S7）。
**不改**：R1–R29/B8-R1..R21 既有语义；`check.rs` 之外无改动；`checks` 406；诊断码 102；R13/R14 保留窗口；R15 trait impl；R16/R17/R18 方法两阶段；R19/R20 赋值/复合赋值；R21 方法接收者自动重借用；R28/R2 闭包；R6 重赋值；R3/R4/R5 容器。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B8-R21 | B8-R22 | rustc |
|---|---|---|---|
| S6 `w.r.b + p.b`；S6d `w.r.b + q.b`；S6e `w.r.b + w.r.b`；S6b `w.r.b + w.s.b` | 拒（FP） | **允** | 允 |
| S7 `w.r.a + w.r.b`；S8 `w.r.a + w.s.b` | 拒（FP） | **允** | 允 |
| S6g `...; let y=w.s.b`；S6h `...; let y=w.r.a` | 拒 | 拒（保持） | E0503 |
| R1 `p.b + w.r.b`；R2 `w.r.b+q.b; let y=w.s.b` | 拒 | 拒（保持） | E0503 |
| C1 `f(w.r.b,p.b)`；C2 `(w.r.b,p.b)`；C3 `[w.r.b,p.b]` | 拒 | 拒（**残留 FP**；候选 R23+） | 允 |
| C4 `z = w.r.b + p.b`；C5 `vec_push(v,w.r.b); p.b` | 允 | 允（确认） | 允 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b8r22.json`；sha `BC397F03…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `ref_field_binary_rhs_root_allowed`（**4 允 + 4 拒**）：S6/S6d/S6e/S6b 允；S6g/S6h/R1/R2 拒。
- `borrow_soundness` 120→**121**；总测试 1852→**1853**（1857/6/1851/1853）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 121/121；`nll` 2/2；`l-mir` 53/0；`method_receiver` 9/9；`nll_driver` 3/3；`closure_owned_capture` 7/7；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 121/checks 406）。
- 探针：`%TEMP%\b8r22-probe`（S6/S6b/S6d/S6e/S6g/S6h/S7/S8、R1/R2、C1–C5）；rustc 对照 `%TEMP%\b8r22-rust`。

## 5. 全量门/CI（回填）
- 全量门：**尝试1 FAILED `17:18:16–17:32:26`（845.2s；`cargo test` 失败：`-p lanc --test cli` 3 项 doctor 测试 D10 `lanc lsp` 5 秒内未回 initialize：`doctor_concurrent_runs_use_isolated_temp_dirs`、`doctor_concurrent_runs_ignore_legacy_shared_probe_churn`、`lanc_doctor_json_contract_and_text_consistency`；当时 8 个 `lanc` 进程/多 AI 并发，`cargo test -p lanc --test cli` 单跑 65/65 绿；非 R22 回归（R22 仅 check.rs）；P-18 族并发 flake；其余步骤 TOTAL 34/34、QEMU 8/8 通过）。**
- 全量门：**尝试2 通过 `17:33:14–17:51:24`（1086.1s ≈18.1min；exit 0；1853 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `0b2b508c`；门期间/门后他人 docs-only 提交（P31 收口 39d51f37/8af31022/ccd230c3）未改代码；B8-R22 只跑 CI。
- CI：**`0b2b508c` CI run `51927171521` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R22 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v45 77/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 61；CWL 1；FIXED 4；PARTIAL 4；closed 62；P0 39/36 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D214）；IR-68..72 CLOSED_BY_REVIEW（P30 `1286739c`/verify `ed765d6a`；D220）；IR-73..77 CLOSED_BY_REVIEW（P31 `39d51f37`/verify `8af31022`；D221）**；**R6–R22 为边界收口（不新增 P0/IR；R22 残留 C1–C3 候选 R23+）**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **D219 恢复**（用户 2026-12-26 17:03「全部开始干活」）；**P31 已收口（v45；`39d51f37`/`8af31022`；D221）；P32 = B8 R22–R31（R22 起；不预判 v46）**；B7 归档 29/40；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R22 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B8-R22 只在 **Binary lhs 经结构体字段引用读**、holder_path 命中、`w` 在 rhs/后续不再用 时剥离（该字段事实 + rhs 不经 w 时其它字段事实）；w 后续仍用（S6g/S6h）、根在前（R1）、其它字段仍活（R2）仍拒；C1–C3（调用实参/聚合字段）仍拒（候选 R23+）；lhs 为 `*h` 引用局部保持 R11 旧行为；R12 聚合仍只处理 `*h`；R21 方法接收者自动重借用保持；R19/R20 赋值/复合赋值保持；R13/R14 保留窗口、R15 trait impl、R16/R17/R18 方法两阶段保持；R8–R12 语义保持；R28/R2 闭包边界；R6 重赋值；R3/R4/R5 容器；R1 数组元素路径精度；含 &mut 的 Vec 聚合/共享聚合等既有边界不变；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R22 未 clean/未独立复核**。
