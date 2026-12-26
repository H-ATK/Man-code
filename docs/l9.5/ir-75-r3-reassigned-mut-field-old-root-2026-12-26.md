# B8-R3（新发现 P0 候选，暂记 **IR-75**，待 Lead 登记/P30 复核）：重赋值 `&mut` 引用字段后，旧根借用未随聚合存活（`w.r=&mut z2; z1=5; *w.r=7`）——2026-12-26

> **状态**：实现/测试完成；门/CI 回填 §5；**B8 R1–R40 重启（用户 2026-12-25 23:0x；B7 归档 29/40；R24–R28 批待 P30）**；**v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）候选**；**IR-75 候选（B8-R3；`ef06a329` 提交/门 794.0s/1834/CI `51869639375` success/回填；待 Lead 登记与 P30 复核；不自行定号/不自行关闭；P0 不 waiver）**；**B8-R3 未 clean/未独立复核**；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R3 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1833→1834**；`borrow_soundness` 101→**102**；`checks` 406 不变；诊断码 102。

## 1. 缺陷（B8-R3；B8-R2 `b190f221` 代码；rustc 1.100.1 拒 E0506/E0499）
```man
let mut w: WR = WR(&mut z1)
w.r = &mut z2             // 重赋值 &mut 引用字段（旧根 z1 借用不结束）
z1 = 5i64                 // F1：w 仍使用（随后 *w.r=7）→ rustc E0506；旧 exit 0（FN）
*w.r = 7i64
```
- **F1** `w=WR(&mut z1); w.r=&mut z2; z1=5; *w.r=7` → 旧 exit 0（FN；E0506）。
- **J1（m2）** `w.r=&mut z2; z1=5; let x=*w.r; return x` → 旧 exit 0（FN；E0506）。
- **J2（m4）** `w.r=&mut z2; z1=5; let y=&mut *w.r; *y=7` → 旧 exit 0（FN；E0506）。
- **J4** 嵌套 `o=O(WR(&mut z1)); o.w.r=&mut z2; z1=5; *o.w.r=7` → 旧 exit 0（FN；E0506）。
- **J7** `w.r=&mut z2; *w.r=7; z1=5; *w.r=8`（w 最后使用前写旧根）→ 旧 exit 0（FN；E0506）。
- **J8** 二次重赋值 `w.r=&mut z2; w.r=&mut z3; z2=6; *w.r=7`（旧根 z2）→ 旧 exit 0（FN；E0506）。
- 根因：字段重赋值 `w.r = &mut z2` 在运行期杀 `holder==w`、字段前缀 `[r]` 的旧事实（root z1）；旧根 z1 的借用被当作随字段覆盖结束；Rust 语义为：**覆盖 `&mut` 引用字段不结束旧根借用，旧根随聚合 w 存活到其最后一次使用**（f1b/f1c/H2/H3 在 w 最后使用后写根允；H5 仅 `*q` 不涉旧根允）。
- **对照**：局部引用重赋值 `r=&mut z2` 旧借用**结束**（m1 允）；整聚合重赋值 `w=WR(&mut z2)` 旧借用结束（g2 允）；聚合/Vec 字段整值替换 `sa.v=sb.v` 旧值被 drop（R12 combo 允）——这些不属本座。
- **保持/允许（Rust 允；不得误报）**：H1 `w.r=&mut z2; z1=5`（w 未再用）；H2 `w.r=&mut z2; *w.r=7; z1=5`；H3 `w.r=&mut z2; z2=5; z1=5`；H5 `q=&mut *w.r; w.r=&mut z2; *q=7`；J5 嵌套写新后写旧；J3 `z1=5` 在重赋值前（旧事实既有拒）；J6 同根重赋值（既有拒）。

## 2. 修（`crates/l-borrow/src/check.rs`）
1. 字段重赋值（`place` 全字段投影且 `place_ty_of == &mut 引用`）在杀旧事实前，记录被覆盖的 Mut 根 `stale_field_roots: (owner=def, old_root, pos=(bi,si))`（按 `holder_path` 前缀或空匹配；仅 `&mut` 引用字段——聚合/Vec 字段整值替换不记）。
2. 运行期循环后：对每条记录求 `owner` 最后一次使用 `last`；窗口 `(pos, last]` 内 `old_root` 出现在任一 stmt 的 uses/defs → 拒（`重赋值 w 的 &mut 字段后，旧根 z1 在聚合仍被使用期间被写/读`）；`last==pos`（w 未再用）时放行（H1/H3）。
**不改**：R1–R29/B8-R1/R2 既有语义；旧事实仍按原逻辑杀（避免干扰 `*w.r` 解析）；引用局部重赋值多基（R27）与整聚合重赋值语义不变；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B8-R2 | B8-R3 | rustc |
|---|---|---|---|
| F1 `w.r=&mut z2; z1=5; *w.r=7` | 允（FN） | **拒** | E0506 |
| J1 `w.r=&mut z2; z1=5; let x=*w.r` | 允（FN） | **拒** | E0506 |
| J2 `w.r=&mut z2; z1=5; let y=&mut *w.r` | 允（FN） | **拒** | E0506 |
| J4 嵌套 `o.w.r=&mut z2; z1=5; *o.w.r=7` | 允（FN） | **拒** | E0506 |
| J7 `w.r=&mut z2; *w.r=7; z1=5; *w.r=8` | 允（FN） | **拒** | E0506 |
| J8 `w.r=&mut z2; w.r=&mut z3; z2=6; *w.r=7` | 允（FN） | **拒** | E0506 |
| H1/H2/H3（w 最后使用后写旧根） | 允 | **允** | 允 |
| H5 `q=&mut *w.r; w.r=&mut z2; *q=7` | 允 | **允** | 允 |
| J5 嵌套写新后写旧；J3 重赋值前写根；J6 同根 | 允/拒/拒 | **允/拒/拒** | 允/E0506/E0499 |
| m1 局部 `r=&mut z2` 重赋值；g2 整聚合重赋值 | 允/拒（FP） | 允/**拒（FP，未修）** | 允/允 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b8r3.json`；binary sha `207724D7…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `reassigned_mut_field_old_root_borrow_rejected`（**4 拒 + 4 允**）：F1/J1/J4/J7 拒；H1/H2/H3/H5 允（J2/J8 由探针验证拒；J3/J6 既有）。
- `borrow_soundness` 101→**102**；总测试 1833→**1834**（1838/6/1832/1834）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 102/102；`method_receiver` 9/9；`nll_driver` 3/3；`closure_owned_capture` 7/7；`checks` 406/0/1；17 套件全绿（R12 combo `same_fn_vec_borrow_then_field_vec_move` 首版 FP 已由「仅 &mut 引用字段」限制修正）；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 102/checks 406）。
- 探针：`%TEMP%\b8r3-probe`（D1–D14、E1–E8、F1–F8、G1–G7、H1–H5、J1–J8）；rustc 对照 `%TEMP%\b8r3-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `08:16:56–08:30:13`（794.0s ≈13.2min；exit 0；1834 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `ef06a329`；门期间无提交（HEAD 恒定）；B8-R3 只跑 CI。
- CI：**`ef06a329` CI run `51869639375` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R3 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）候选**；**IR-75 候选（B8-R3）待 Lead 登记/P30**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **B8 R1–R40 重启**（用户 2026-12-25 23:0x；scheduled tasks 0；B7 归档 29/40；R24–R28 批待 P30）；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R3 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B8-R3 只追 **`&mut` 引用字段重赋值** 的旧根（F1/J1/J2/J4/J7/J8）；聚合/Vec 字段整值替换（`sa.v=sb.v`/`s.a=WR(..)`）旧根结束（Rust 亦结束）；局部引用重赋值（m1）与整聚合重赋值（g2）仍是 Man 保守多基近似——**G1/G2 旧 FP 未修**（可作 R4 候选：局部/整聚合重赋值后旧借结束语义）；窗口按 owner 最后一次使用线性近似（分支/循环保守）；J6 同根由既有拒；`*w.r` 解析仍按新事实（不因旧根保留而误报）；数组元素路径精度、闭包捕获边界（R28/R2）、含 &mut 的 Vec 聚合/共享聚合仍为既有边界。
- GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R3 未 clean/未独立复核**。
