# B8-R13（R27/R8 边界收口——**FP 修复；不新增 P0/IR**）：方法接收者两阶段保留期——复合实参里的共享读——2026-12-26

> **状态**：实现/测试完成；门/CI 回填 §5；**B8 R1–R40 重启（用户 2026-12-25 23:0x；B7 归档 29/40；R24–R28 批待 P30）**；**v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6–R9 为边界收口（FP 修复）；R10 为 R27/R1 边界收口（FN 修复）；R11 为 R8 边界收口（FP 修复）；R12 为 R8/R24 边界收口（FN+FP 修复）；R13 为 R27 边界收口（FP 修复；均不新增 P0/IR）；`c7e66662` 提交/门 910.1s/1844/CI `51901077315` success/回填；B8-R13 未 clean/未独立复核**；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R13 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1843→1844**；`borrow_soundness` 111→**112**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B8-R13；B8-R12 `4858e9d4` 代码；rustc 1.100.1 对照）
方法接收者 `&mut self` 是两阶段借用（保留→激活）：实参求值期间允许共享读接收者。旧实现把接收者临时事实在实参求值语句中当活跃 Mut 借用 → FP：
```man
let v: i64 = p.bump(p.b + 1i64)   // T1：实参表达式先读 p.b，再调用；接收者保留期允许共享读 → rustc 允；旧 exit 1（FP）
```
- **FP（旧 exit 1；rustc 允）**：T1 `p.bump(p.b + 1)`；T2 `p.bump(p.a + p.b)`；T3 `p.bump(p.b * 2)`；T5 `p.bump2(p.a+1, p.b+1)`（多实参复合）；T7 `s.a.bump(s.a.b + 1)`；T10（同 T1）。
- **已允（保持/确认）**：T4 `p.bump2(p.a, p.b)`（直接读实参）；T6；T9 `r.bump(r.b + 1)`；M1 `r.bump(r.b)`；M3 `s.a.bump(s.a.b)`；M4 `s.a.bump(s.b)`；M5 `p.bump(p.b)`；P1 形参接收者 `p.bump(p.b+1)`/`p.bump(p.b)`；T8/M2 待下方。
- **保持（Rust 拒）**：T8 `r.bump(p.b + 1)`（经引用局部接收者 + 原地点读）；M2 `r.bump(p.b)`；H1 `p.bump(helper(&mut p))`；H2 `p.bump(p.b + helper(&mut p))`；K4 `add_mut(&mut p.b)`；自由函数 `take(r, p.b)`（N4）。
- 根因：R10 把接收者临时事实保留到调用（正确），但实参求值语句的读检查仍把该事实当活跃 Mut 借用 → 复合实参里的 `p.b` 共享读冲突（`p.bump(p.b)` 直接读实参由 R10 per-arg 排除，故 T4/T6 已允）。

## 2. 修（`crates/l-borrow/src/check.rs`）
1. 预扫描（B8-R10 `arg_tmp_keep` 处）增加 `receiver_reserved: Vec<ReservedReceiver>`（别名 `((usize,usize),u32,(usize,usize))`）：方法调用（`Callee::Fn` 名 `inherent_` 开头）arg0 的接收者临时 → 记（接收者临时语句位置, 临时局部, 调用语句位置）。
2. 运行期读检查：语句位置在 `[接收者临时语句, 调用语句)` 窗口内时构造 `read_state`——剥离「holder 为窗口内接收者临时且 **ancestors 为空**（直接地点接收者 `p`/`s.a`）」的事实；`check_reads_in_rvalue` 用 `read_state`。独占写/新借/新事实创建仍用全 state → H1/H2（`&mut p` 嵌套实参）仍在创建点冲突；经引用局部接收者（ancestors 含 r）不豁免 → T8/M2 仍拒。
**不改**：R1–R29/B8-R1..R12 既有语义；R10 接收者保留到调用；R8/R9/R11/R12；R27 两阶段 pair 豁免；`&mut` 嵌套实参冲突；R28/R2 闭包；R6 重赋值；R3/R4/R5 容器；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B8-R12 | B8-R13 | rustc |
|---|---|---|---|
| T1 `p.bump(p.b + 1)`；T2 `p.a+p.b`；T3 `p.b*2`；T10 | 拒（FP） | **允** | 允 |
| T5 `p.bump2(p.a+1, p.b+1)`；T7 `s.a.bump(s.a.b+1)` | 拒（FP） | **允** | 允 |
| T8 `r.bump(p.b + 1)`；M2 `r.bump(p.b)` | 拒 | 拒（保持） | E0503 |
| H1 `p.bump(helper(&mut p))`；H2 `p.bump(p.b + helper(&mut p))` | 拒 | 拒（保持） | E0499 |
| T4/T6/T9/M1/M3/M4/M5/P1 | 允 | 允（确认） | 允 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b8r13.json`；binary sha `B05732B3…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `method_two_phase_compound_arg_read_allowed`（**4 允 + 4 拒**）：T1/T2/T5/T7 允；T8/M2/H1/H2 拒。
- `borrow_soundness` 111→**112**；总测试 1843→**1844**（1848/6/1842/1844）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 112/112；`method_receiver` 9/9；`nll_driver` 3/3；`closure_owned_capture` 7/7；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 112/checks 406）。
- 探针：`%TEMP%\b8r13-probe`（T1–T10、M1–M5、H1/H2、P1、W3–W5、N2/N4/N8/N9）；rustc 对照 `%TEMP%\b8r13-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `13:09:54–13:25:07`（910.1s ≈15.2min；exit 0；1844 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `c7e66662`；门期间无提交（HEAD 恒定）；B8-R13 只跑 CI。
- CI：**`c7e66662` CI run `51901077315` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R13 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6–R13 为边界收口（不新增 P0/IR）**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **B8 R1–R40 重启**（用户 2026-12-25 23:0x；scheduled tasks 0；B7 归档 29/40；R24–R28 批待 P30）；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R13 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B8-R13 只把**方法直接地点接收者**（`p`/`s.a`，事实 ancestors 为空）在**保留窗口**（接收者临时语句 ≤ 语句 < 调用语句）的**读检查**豁免；独占写/新借/新事实创建仍冲突（H1/H2）；经引用局部接收者（`r.bump(p.b+1)`/`r.bump(p.b)`）不豁免；`&mut` 嵌套实参仍拒；跨块按语句序近似；`p.bump(p.b)` 直接读实参由 R10 per-arg 保持；自由函数 `take(r, p.b)` 仍拒；R8/R9/R10/R11/R12 语义保持；R28/R2 闭包边界；R6 重赋值；R3/R4/R5 容器；R1 数组元素路径精度；含 &mut 的 Vec 聚合/共享聚合等既有边界不变；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R13 未 clean/未独立复核**。
