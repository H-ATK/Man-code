# B7-R27（新发现 P0 候选，暂记 **IR-71 候选**，待 Lead 登记/P30 复核）：同一调用的多个实参别名未检（`two(&mut z1, &mut z1)` 等）（2026-12-25）

> **状态**：实现/测试完成；门/CI 回填 §5；**IR-63/64/65/66/67 → CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）；v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-68（R24）/IR-69（R25）/IR-70（R26）候选**；**IR-71 候选（B7-R27）：`3ac30fc1` 提交/门 974.5s/1829/CI `51788558705` success/回填；待 Lead 登记与 P30 复核（不自行定号/不自行关闭；P0 不 waiver；v43 67/OPEN 7；closed 52；FIXED 4/PARTIAL 4；P0 29/26 闭）**；**R27 未 clean/未独立复核**；R28 待；**D206 恢复**（B7 R27–R40；R24–R28 → P30）；D178 C+4 冻结/暂不做 C+5；R23–R28/B7-R1..R27 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1828→1829**；`borrow_soundness` 96→**97**；`checks` 406 不变；诊断码 102。

## 1. 缺陷（B7-R27；R26 `f2c2bc48` 代码；rustc 1.100.1 拒）
```man
fn two(a: &mut i64, b: &mut i64) i64 { *a = 1i64; *b = 2i64; return 0 }
let mut z1: i64 = 3i64
let r: i64 = two(&mut z1, &mut z1)        // G1：同一根两次 &mut → rustc E0499；旧 exit 0（FN）
```
- **G1** `two(&mut z1, &mut z1)` → 旧 exit 0（FN；E0499）；**G3** `two(&mut *r, &mut *r)` → 旧 exit 0（FN）；**G5** `take(&mut z1, z1)`（&mut + 读同根）→ 旧 exit 0（FN；E0503）；**G6** `three(&mut z1,&mut z1,&mut z1)` → 旧 exit 0（FN）；**G7** `field(&mut w, &mut w)` → 旧 exit 0（FN）；**G8** `two(&mut *r, &mut z1)` → 旧 exit 0（FN）。
- 根因：实参 `&mut z1` 的引用临时事实在各自语句末按 tmp 作用域移出 `state`（L3934），调用点 `check_reads_in_rvalue` 的 `Call` 分支只看 `state` → 看不到两个实参的借用；`conflict` 只在事实创建时（各自独立 stmt）检查，同调用多实参别名不命中。
- **保持**：G2 `two(&mut z1, r)` 拒（既有）；G9 `two(w.r,w.r)` 拒（copy-out 既有）；`field(&mut w,&mut w)` 等。
- **允许（Rust 允；不得误报）**：G4 `two(&mut z1,&mut z2)`；`sh(&z1,&z1)`（两次共享）；`read2(r,1i64,r)` / `C::sum(r,r)`（**`&mut` 实参传 `&` 形参是共享重借用**，B5-R3；method_receiver `mut_ref_arg_reborrows_as_shared`）；`p.bump(p.b)`（**两阶段接收者**；nll_driver #3）；H4 `two(&mut s.a,&mut s.b)`（不同字段）。
- **边界（既有/记录）**：H6 `two(&mut a[0],&mut a[1])` 拒（Man 数组元素借用既有保守规则：J1/J4 同样拒；非 R27 新 FP）；H9 `take(&mut a[0], a[0])` 仍允（数组元素非引用实参路径与事实 Index 段不匹配；既有数组下标路径精度限制）；间接/闭包调用（`Callee::Indirect/Closure`）不做形参种类细化（仅直接 `Fn`）；UFCS 关联函数 `Pair::bump(&mut p, p.b)` 名称亦 `inherent_*`，会按两阶段放行（与 Rust 的 UFCS E0503 有偏差，记录）。

## 2. 修（`crates/l-borrow/src/check.rs`）
1. `check()` → `check_fn(f, &mir.fns, types, diags)` → `check_reads_in_rvalue(f, fns, types, ...)`（带 `fns` 以查被调函数形参类型）。
2. `Rvalue::Call` 实参检查（在既有 operands 检查前）：
   - 每个实参：引用事实（holder==local 且 state 活跃或 tmp 持有点的全局事实）→ 借用条目；非引用局部/地点 → 根+`key_from_projections` 路径，按 `Shared` 读条目并记 `arg_reads`。
   - **形参种类**（直接 `Callee::Fn`）：`&mut` 形参 → Mut；`&` 形参 → Shared；若实参事实为 Mut 而形参为 Shared → 按 **Shared** 计（`&mut`→`&` 共享重借用，B5-R3）。
   - 两两 `crate::explain`/`conflicts`：冲突报「同一调用的实参冲突：…」。
   - **两阶段接收者**：`inherent_*` 方法且 arg0 与后续**非引用读实参**（`arg_reads[j]`）不判冲突（`p.bump(p.b)`）；自由函数 `take(&mut p, p.b)` 仍拒。
**不改**：R1–R26 既有语义；G2/G9 既有拒；共享重借用/两阶段既有允许；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R26 | B7-R27 | rustc |
|---|---|---|---|
| G1 `two(&mut z1,&mut z1)` | 允（FN） | **拒**（同一调用实参冲突） | E0499 |
| G3 `two(&mut *r,&mut *r)` | 允（FN） | **拒** | E0499 |
| G5 `take(&mut z1, z1)` | 允（FN） | **拒**（`&mut z1` 与 `&z1`） | E0503 |
| G6 三实参同根；G7 `field(&mut w,&mut w)`；G8 `two(&mut *r,&mut z1)` | 允（FN） | **拒** | E0499 |
| G2 `two(&mut z1, r)`；G9 `two(w.r,w.r)` | 拒 | 拒（保持） | E0499/复制拒 |
| G4 不同根；`sh(&z1,&z1)`；`read2(r,1,r)`；`C::sum(r,r)`；`p.bump(p.b)`；H4 不同字段 | 允 | **允** | 允 |
| H6 `two(&mut a[0],&mut a[1])` | 拒 | 拒（既有保守；非新 FP） | 允（Man 数组元素借用保守） |
| H9 `take(&mut a[0], a[0])` | 允 | 允（既有数组路径精度边界） | E0503（记录） |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b7r27.json`；binary sha `80C8DDD8…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `call_argument_mut_alias_rejected`（**4 拒 + 4 允**）：G1/G3/G5/G7 拒；G4/`read2(r,1,r)+C::sum(r,r)`/`p.bump(p.b)`/H4 允。
- `borrow_soundness` 96→**97**；总测试 1828→**1829**（1833/6/1827/1829）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 97/97；`method_receiver` 9/9（B5-R3 共享重借用）；`nll_driver` 3/3（两阶段 `p.bump(p.b)`）；`checks` 406/0/1；16 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 97/checks 406）。
- 探针：`%TEMP%\b7r27-probe`（F1–F8、G1–G9、H2–H11、J1–J5）。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `20:40:11–20:56:30`（974.5s ≈16.2min；exit 0；1829 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=1）；孤儿 0）**；开跑 HEAD `7a6c7436`；窗内无提交（HEAD 恒定）；B7-R27 只跑 CI。
- CI：**`3ac30fc1` CI run `51788558705` = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；**R27 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`；D121–D138 发布冻结）；无发布；P0 不 waiver；L2。
- **IR-63/64/65/66/67 → CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）；v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27；`3ac30fc1` 门 974.5s/1829/CI `51788558705` success/回填；待 Lead 登记/P30）候选**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **D206 恢复**；**D214** P29 落库；**D178** C+4 冻结/暂不做 C+5；R23–R28/B7-R1..R27 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- R27 补**直接函数/方法调用的实参别名**：同根多 &mut、mut+读、方法接收者两阶段、&mut→& 共享重借用；间接/闭包调用与 UFCS 关联函数两阶段为已知近似（记录）；数组元素路径精度既有边界（H6 保守拒/H9 允）；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2；**R27 未独立复核**。
