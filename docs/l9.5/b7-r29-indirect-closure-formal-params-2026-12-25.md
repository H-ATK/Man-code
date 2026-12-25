# B7-R29（R27/IR-71 近似修正——**不新增 P0**；FP 修复 + R30 残留 → B8-R1 已修）：间接调用（fn 指针）/闭包调用的形参种类（2026-12-25）

> **状态**：实现/测试完成；门/CI 回填 §5；**IR-63/64/65/66/67 → CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）；v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）候选**；**R29 为 R27 Call 实参检查的近似修正（间接/闭包形参种类；FP 修复，不新增 IR）；`8275d8d7` 提交/门 906.3s/1831/CI `51799130362` success/回填；R29 未 clean/未独立复核**；**R30 残留 → B8-R1 已修（IR-73 候选；R1/P16 拒；T1 `sh2(a,*a)` FP 修允）**：R1 `fn g(a:&mut i64){ two(a,a) }`、P16 `fn apply_mut(f: fn(&mut i64,&mut i64), a:&mut i64){ f(a,a) }` 仍允（rustc E0499）——引用参数无 holder 事实 + `facts.is_empty()` 早退；见 §6。**D206 恢复**（B7 R29–R40；R24–R28 → P30）；D178 C+4 冻结/暂不做 C+5；R23–R28/B7-R1..R29 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1830→1831**；`borrow_soundness` 98→**99**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（R27 近似；R28 `16162997` 代码；rustc 1.100.1 对照）
R27 `Rvalue::Call` 实参检查只对直接 `Callee::Fn` 查形参种类；**fn 指针（`Callee::Indirect`）与闭包调用（`Callee::Closure`）** 的实参仍按事实 kind 计——`r: &mut T` 传给 `&T` 形参本应共享重借用（B5-R3），却被当 Mut 与另一 `&T` 实参冲突 → **FP（误报）**：
```man
let f: fn(&i64, &i64) -> i64 = sh
let mut z1: i64 = 3i64
let r: &mut i64 = &mut z1
let v = f(r, r)          // P1：旧拒（FP；rustc 允）——fn 指针 & 形参共享重借用两次
```
- **P1** fn 指针 `f(r,r)`（`fn(&i64,&i64)`；r:&mut）旧拒（FP；rustc 允）。
- **P3** 闭包 `g(r,r)`（`|a:&Pair,b:&Pair|`；r:&mut Pair）旧拒（FP；rustc 允）。
- **P9** `f: fn(&i64,i64)`；`f(r, z1)` 旧拒（FP；rustc 允）；**P13** 闭包 `g(r, z1)` 旧拒（FP）。
- **P15** `fn apply_sh(f: fn(&i64,&i64)->i64, r:&mut i64){ f(r,r) }` 旧拒（FP；rustc 允）。
- **保持/拒**：P2 `f(&mut z1,&mut z1)`（fn ptr &mut 形参）、P4 闭包 `g(&mut z1,&mut z1)`、P5 `f(&mut z1, z1)`、P11 `f(r,r)`（&mut 形参）、P14 闭包 `g(&mut z1, z1)`；P12 共享闭包 `g(r,r)` 允。
- **残留 FN（B8-R1 已修，IR-73 候选；以下为 R29 当时记录）**：R1 `fn g(a:&mut i64){ two(a,a) }`、P16 `fn apply_mut(f: fn(&mut i64,&mut i64), a:&mut i64){ f(a,a) }` 当时仍允（rustc E0499）；根因：引用参数（`a:&mut i64`）无 holder 事实，且 `facts.is_empty()` 早退使调用点检查未运行/无条目；R29 试修（直接引用参数条目 + 直接/读两阶段放行）触发 `take(a,*a)`（rustc 允）与多测试回归（arg_direct 长度、`*a` 读路径、facts 早退），未收口已回退；R30 处理。

## 2. 修（`crates/l-borrow/src/check.rs`，`Rvalue::Call` 实参检查）
- 被调地点类型解析形参种类（`TyData::Fn { params, .. }` / `Closure { params, .. }`；`&mut`→Mut、`&`→Shared）：
  - `Callee::Indirect { ptr }`：`ptr` 地点类型；
  - `Callee::Closure { code }`：`code` 地点类型；**args[0] 是 env 指针** → 形参偏移 1（`formal_offset=1`）。
- `&mut` 实参→`&` 形参按 Shared（共享重借用）；`&mut` 形参保持 Mut；两两 `explain/conflicts` 不变。
**不改**：R1–R28 既有语义；直接 `Fn` 形参解析（R27）；两阶段接收者（`inherent_*`）；R12 等；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R28 | B7-R29 | rustc |
|---|---|---|---|
| P1 fn ptr `f(r,r)`（`fn(&i64,&i64)`） | 拒（FP） | **允** | 允 |
| P3 闭包 `g(r,r)`（`|&Pair,&Pair|`） | 拒（FP） | **允** | 允 |
| P9 fn ptr `f(r, z1)`（`fn(&i64,i64)`） | 拒（FP） | **允** | 允 |
| P13 闭包 `g(r, z1)`（`|&i64,i64|`） | 拒（FP） | **允** | 允 |
| P15 `apply_sh` 内 `f(r,r)`（fn ptr 形参） | 拒（FP） | **允** | 允 |
| P2/P4 fn ptr/闭包 &mut 同根 | 拒 | 拒（保持） | E0499 |
| P5/P14 fn ptr/闭包 &mut + 读同根 | 拒 | 拒（保持） | E0503 |
| P11 fn ptr &mut 形参 `f(r,r)`（r:&mut） | 拒 | 拒（保持） | E0499 |
| P12 共享闭包 `g(r,r)` | 允 | **允** | 允 |
| R1 `two(a,a)`（a:&mut 参数） | 允（残留 FN） | 允（残留 FN；**B8-R1 拒**） | E0499 |
| P16 `apply_mut` 内 `f(a,a)` | 允（残留 FN） | 允（残留 FN；**B8-R1 拒**） | E0499 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b7r29.json`；binary sha `71F2EB83…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `indirect_call_formal_reborrow_and_alias`（**4 拒 + 4 允**）：P2/P4/P5/P14 拒；P1/P3/P9/P15 允。
- `borrow_soundness` 98→**99**；总测试 1830→**1831**（1835/6/1829/1831）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 99/99；`method_receiver` 9/9；`nll_driver` 3/3；`closure_owned_capture` 7/7；`checks` 406/0/1；16 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 99/checks 406）。
- 探针：`%TEMP%\b7r29-probe`（P1–P16、R1–R10、T1–T4）。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `22:07:36–22:22:46`（906.3s ≈15.1min；exit 0；1831 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `5e81e9d2`；窗内无提交（HEAD 恒定）；B7-R29 只跑 CI。
- CI：**`8275d8d7` CI run `51799130362` = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；**R29 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`；D121–D138 发布冻结）；无发布；P0 不 waiver；L2。
- **IR-63/64/65/66/67 → CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）；v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27；R29 修正其间接/闭包近似）/IR-72（R28）候选**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **D206 恢复**；**D214** P29 落库；**D178** C+4 冻结/暂不做 C+5；R23–R28/B7-R1..R29 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- R29 只修 **R27 间接/闭包调用的形参种类 FP**（P1/P3/P9/P13/P15 允；P2/P4/P5/P11/P14 保持拒；P12 允）；不新增 P0；**IR-71 保持候选（Lead/P29 登记与复核；不自行关闭）**。
- **R30 残留 → B8-R1 已修（IR-73 候选）**：R1/P16 引用参数多实参别名（`two(a,a)`；`f(a,a)`）**已拒**（E0499）；T1 `sh2(a,*a)` FP **已修允**；`facts.is_empty()` 快路径放宽到含 Ref/Fn/Closure 局部/参数；详见 `ir-73-r1-ref-param-call-alias-2026-12-25.md`/P-224。
- 捕获含 &mut 聚合（`w:WR`）根写未追（R28 记录）；闭包逃逸窗口近似；数组元素路径精度既有边界；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2；**R29 未独立复核**。
