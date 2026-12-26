# B8-R12（R8/R24 边界收口——**FN+FP 修复；不新增 P0/IR**）：聚合字段从左到右 NLL + 重挂仅限含引用聚合——2026-12-26

> **状态**：实现/测试完成；门/CI 回填 §5；**B8 R1–R40 重启（用户 2026-12-25 23:0x；B7 归档 29/40；R24–R28 批待 P30）**；**v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6–R9 为边界收口（FP 修复）；R10 为 R27/R1 边界收口（FN 修复）；R11 为 R8 边界收口（FP 修复）；R12 为 R8/R24 边界收口（FN+FP 修复；均不新增 P0/IR）；`4858e9d4` 提交/门 907.5s/1843/CI `51898529134` success/回填；B8-R12 未 clean/未独立复核**；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R12 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1842→1843**；`borrow_soundness` 110→**111**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B8-R12；B8-R11 `fd7eb8a7` 代码；rustc 1.100.1 对照）
聚合（数组/元组/结构体）字段从左到右求值；普通数据聚合里的 `*q` 只是读穿引用，q 未被搬入聚合。B7-R24 重挂把**任何**含操作数聚合的源事实 holder 重挂到聚合目标（`[i64;2]` 也重挂）→ q 事实在聚合前按 NLL 释放（holder=目标、目标尚未定义/活跃）：
```man
let q: &mut i64 = &mut z1
let a: [i64; 2] = [z1, *q]     // D2：字段0 读 z1 时 q 仍活 → rustc E0503；旧 allow（FN）
```
- **FN（旧 allow；rustc 拒）**：D2 `[z1, *q]`；D6 `[*q, z1]; let b=*q`（q 后续仍用）；G1 `[*q,z1]; *q=9`；G3/G4/G5 同类（q 后续仍用）；F1 `[z1,z1]; *q=7`（q 活）；G6 顺序 stmt 已拒。
- **允许（确认；rustc 允）**：D1 `[*q, z1]`；D3 `(*q, z1)`；D4 `P2(*q, z1)`；D5 `[*q, *q]`；F3 `a = [*q, z1]`。
- **保持（Rust 拒）**：B6 `Pm(&mut a[0], a[0])`；B7 `(&mut a[0], a[0])`；B8 `Pm(&mut z1, z1)`；R1 `o=O(w); z1=5; *o.w.r=7`、R2 `[WR(&mut z1)]`、R3 `(WR(&mut z1),9)`（重挂仍拒）。
- 根因：① B7-R24 `rehome_here` 对**所有** Aggregate 生效（`[i64;2]` 也被重挂）；② Aggregate 字段检查用同一全量 state，未按字段次序剥离「字段 i 的 `*h` 为 h 最后使用」。

## 2. 修（`crates/l-borrow/src/check.rs`）
1. **重挂仅限含引用聚合**：`agg_has_ref = matches!(value, Rvalue::Aggregate { ty, .. } if ty_contains_ref(types, *ty, 0))`；`rehome_here` 的 Aggregate 分支加 `&& agg_has_ref`（`O(w)`/`[WR]`/`(WR,..)` 仍重挂；`[i64;2]`/`(i64,i64)`/`P2(i64,i64)` 不重挂 → q 事实留在 q，NLL 正确到字段/后续使用）。
2. **聚合字段从左到右 NLL**（`check_reads_in_rvalue` Aggregate 臂）：维护 `st`；字段 i 检查后若为读穿引用 `*h` 且 h 在后续字段/后续 stmt 不再使用 → 剥离 `holder==h` 事实再查后续字段；`&mut` 聚合字段（`Pm(&mut z1, z1)`）不剥离 → 仍拒；`[z1,*q]`（根在前）不剥离 → 拒。
**不改**：R1–R29/B8-R1..R11 既有语义；B7-R24 重挂对含引用聚合；B6/B7/B8；R8/R9/R10/R11 调用/二元；R28/R2 闭包；R6 重赋值；R3/R4/R5 容器；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B8-R11 | B8-R12 | rustc |
|---|---|---|---|
| D2 `[z1, *q]` | 允（FN） | **拒** | E0503 |
| D6 `[*q, z1]; let b=*q` | 允（FN） | **拒** | E0503 |
| G1/G3/G4/G5（`[*q,z1]` 后 q 仍用/写）；F1 `[z1,z1]; *q=7` | 允（FN）/拒 | **拒** | E0503 |
| D1 `[*q, z1]`；D3 `(*q, z1)`；D4 `P2(*q, z1)`；D5 `[*q,*q]`；F3 | 允 | **允**（确认） | 允 |
| B6/B7/B8 `Pm(&mut a[0], a[0])` 等 | 拒 | 拒（保持） | E0503 |
| R1/R2/R3 重挂（`O(w)`/`[WR]`/`(WR,..)`） | 拒 | 拒（保持） | E0506 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b8r12.json`；binary sha `D3E1233E…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `aggregate_field_order_nll_and_rehome`（**4 允 + 6 拒**）：D1/D3/D4/D5 允；D2/D6/F1/B8/R1/R2 拒。
- `borrow_soundness` 110→**111**；总测试 1842→**1843**（1847/6/1841/1843）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 111/111；`method_receiver` 9/9；`nll_driver` 3/3；`closure_owned_capture` 7/7；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 111/checks 406）。
- 探针：`%TEMP%\b8r12-probe`（D1–D6、F1/F3、G1–G7、B6–B8、R1–R3）；rustc 对照 `%TEMP%\b8r12-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `12:45:10–13:00:22`（907.5s ≈15.1min；exit 0；1843 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `4858e9d4`；门期间无提交（HEAD 恒定）；B8-R12 只跑 CI。
- CI：**`4858e9d4` CI run `51898529134` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R12 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6–R12 为边界收口（不新增 P0/IR）**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **B8 R1–R40 重启**（用户 2026-12-25 23:0x；scheduled tasks 0；B7 归档 29/40；R24–R28 批待 P30）；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R12 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B8-R12 修 **普通数据聚合不重挂 + 聚合字段从左到右 NLL**：D2/D6/G1/G3/G4/G5/F1 由旧 allow → 拒（rustc 拒）；D1/D3/D4/D5/F3 保持允；B6/B7/B8（`&mut` 聚合字段）保持拒；含引用聚合重挂（`O(w)`/`[WR]`/`(WR,..)`）保持拒；R8/R9/R10/R11 调用/二元语义保持；R28/R2 闭包边界；R6 重赋值；R3/R4/R5 容器；R1 数组元素路径精度；含 &mut 的 Vec 聚合/共享聚合等既有边界不变；聚合中 `&mut` 临时与读同根（B6–B8）仍拒；多字段/深嵌套聚合按字段线性近似；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R12 未 clean/未独立复核**。
