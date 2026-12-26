# B8-R6（R3/R5 边界收口——**FP 修复；不新增 P0/IR**）：重赋值旧借结束语义（局部引用重赋值 / 整聚合重赋值）——2026-12-26

> **状态**：实现/测试完成；门/CI 回填 §5；**B8 R1–R40 重启（用户 2026-12-25 23:0x；B7 归档 29/40；R24–R28 批待 P30）**；**v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6 为 R3/R5 边界收口（G1/G2 旧 FP 修复；不新增 P0/IR）；`07cd5366` 提交/门 855.9s/1837/CI `51880049358` success/回填；B8-R6 未 clean/未独立复核**；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R6 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1836→1837**；`borrow_soundness` 104→**105**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B8-R6；B8-R5 `7688170a` 代码；rustc 1.100.1 对照）
R3/R5 记录边界：**局部引用重赋值**（`r=&mut z2`）与**整聚合重赋值**（`w=WR(&mut z2)`）后旧借随旧值结束，Rust 允（G1/G2）；Man 旧保守多基/祖先规则误报（FP）：
```man
let mut r: &mut i64 = &mut z1
let q: &mut i64 = &mut *r
r = &mut z2             // G1：q 仍指向 z1；旧借随旧值结束 → Rust 允；旧 exit 1（FP）
*q = 7i64
```
- **G1** `r=&mut z1; q=&mut *r; r=&mut z2; *q=7` → 旧 exit 1（FP；旧 `&mut z2` 与 `&mut z2` 冲突）。
- **G2** `w=WR(&mut z1); q=&mut *w.r; w=WR(&mut z2); *q=7` → 旧 exit 1（FP；`无法写入 w`；Rust 允：q 仍指向 z1）。
- **K8** `WR2` 整聚合重赋值 + q；**G2o** 嵌套 `O(WR)` 整聚合重赋值；**T1** 元组重赋值；**G1d** `*r=7; *q=8` 两借均用 → Rust 均允，旧 FP。
- **保持（Rust 拒）**：G1b `r=&mut z2; z1=5; *q=7`；G2z `w=WR(&mut z2); z1=5; *q=7`；V1 Vec 整体重赋值 `v=vec_new()`；V2 Vec 字段重赋值 `s.v=vec_new()`；H4（R3）；R20 双引用链（`**r=5` while q）。
- 根因：① `&mut *r` 事实构建用 `ref_bases[r]`（**最终**基 z2）→ q 挂 z2 → 与 `r=&mut z2` 新事实假冲突；② `check_write_place` 祖先链回退对 `place.projections.is_empty()` 无条件生效（本意仅 Vec 容器写），整聚合 WR 重赋值被 `q`（ancestors=[w]）误拦。

## 2. 修（`crates/l-borrow/src/check.rs`）
1. `scan_deref_base`：顺序扫描维护每个引用局部当前基（`r=&mut z1`→z1；`r=&mut r0`→**r0 本身**保留中间层；`r2=&mut *r` 逐层解；非直线/分支→None 回退保守多候选）；`&mut *r`/`&*r` 语句记录程序点快照；事实构建引用链**首层**用快照（q 挂 z1，不挂最终 z2；G1/G1b/G1d；R20 双链保持拒）。
2. `check_write_place` 祖先冲突回退仅对 **Vec 容器写/整体替换**生效：`container_write = (place 空且局部类型含 Vec) || target_has_vec || (Index 前字段含 Vec)`；整聚合（非 Vec：WR/O/WR2/元组）重赋值不使 `q=&mut *w.r` 悬垂（旧 WR 被 drop；q 指向 z1）→ 允（G2/G2o/K8/T1）；Vec 整体/字段替换仍拒（V1/V2；drop 旧缓冲区 → E0506）。
**不改**：R1–R29/B8-R1..R5 既有语义；Vec 元素借用祖先规则（R2/R3/R4）；H4/H5（R3 字段重赋值）；R20 双链；非直线/分支重赋值仍保守多候选；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B8-R5 | B8-R6 | rustc |
|---|---|---|---|
| G1 `r=&mut z1; q=&mut *r; r=&mut z2; *q=7` | 拒（FP） | **允** | 允 |
| G1d `*r=7; *q=8`（两借均用） | 拒（FP） | **允** | 允 |
| G2 `w=WR(&mut z1); q=&mut *w.r; w=WR(&mut z2); *q=7` | 拒（FP） | **允** | 允 |
| G2o 嵌套 `O(WR)` 整重赋值；K8 `WR2`；T1 元组 | 拒（FP） | **允** | 允 |
| G1b `r=&mut z2; z1=5; *q=7` | 拒 | 拒（保持） | E0506 |
| G2z `w=WR(&mut z2); z1=5; *q=7` | 拒 | 拒（保持） | E0506 |
| V1 `v=vec_new()` while `q=&mut *vec_get(v,0)` | 拒 | 拒（保持） | E0506 |
| V2 `s.v=vec_new()` while 元素借用 | 拒 | 拒（保持） | E0506 |
| H4/H5（R3 字段重赋值）；R20 双引用链 | 拒/允/拒 | **拒/允/拒** | E0506/允/拒 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b8r6.json`；binary sha `5C5F1285…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `reassign_old_borrow_ended_allowed`（**4 允 + 4 拒**）：G1/G1d/G2/K8 允；G1b/G2z/V1/V2 拒（G2o/T1 由探针验证允；H4/H5/R20 既有测试）。
- `borrow_soundness` 104→**105**；总测试 1836→**1837**（1841/6/1835/1837）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 105/105；`method_receiver` 9/9；`nll_driver` 3/3；`closure_owned_capture` 7/7；`checks` 406/0/1；17 套件全绿（首版曾致 `b6r20_write_double_while_q`/method_receiver 回归：`r=&mut r0` 被误当取 r0 基 → 已修为保留中间层）；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 105/checks 406）。
- 探针：`%TEMP%\b8r6-probe`（G1/G1b/G1d/G2/G2o/K8/G2z/V1/V2/T1/H4/H5）；rustc 对照 `%TEMP%\b8r6-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `09:51:21–10:05:40`（855.9s ≈14.3min；exit 0；1837 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=1）；孤儿 0）**；开跑 HEAD `07cd5366`；门期间无提交（HEAD 恒定）；B8-R6 只跑 CI。
- CI：**`07cd5366` CI run `51880049358` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R6 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6 为 R3/R5 边界收口（不新增 P0/IR）**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **B8 R1–R40 重启**（用户 2026-12-25 23:0x；scheduled tasks 0；B7 归档 29/40；R24–R28 批待 P30）；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R6 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B8-R6 修 **G1/G2 旧 FP**（局部引用重赋值 + 整聚合重赋值旧借结束；Rust 允）；**非直线/分支重赋值**仍回退既有保守多候选（条件写 FP 保留）；LLVM/Vec 整体/字段替换仍拒（V1/V2）；含 Vec 的聚合整替换仍拒（ov1）；Vec 元素祖先规则（R2/R3/R4）保持；H4/H5/R20 保持。
- G1/G2 来自 R3 报告边界；R5 报告边界同收；R3/R4/R5 的 FN 修复保持；R28/R2 闭包边界、R1 数组元素路径精度、含 &mut 的 Vec 聚合/共享聚合等既有边界不变；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R6 未 clean/未独立复核**。
