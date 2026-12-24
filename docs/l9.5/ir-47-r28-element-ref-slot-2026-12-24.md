# 新发现 P0（IR 编号待 Lead/independent 登记，暂记 **IR-47 候选**）：元素/引用槽赋值与条件引用字段直接 `&mut`（B6-R28，2026-12-24 傍晚）

> **状态**：实现/测试完成；全量门/CI 见 §5；**IR-47 [P0] 已由 Lead 登记 OPEN（v35）；R28 修复待 independent P26/verify 复核（不自行关闭；P0 不 waiver）**；IR-46 已 CLOSED_BY_REVIEW（P25 `4147f146`；D182/v34）；GAP-03 仍 OPEN；GL-11c 仍 OPEN；**D178：C+4 冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED；暂不做 C+5）；R23–R28 不进 C+4**；**D179/D180：当前范围=语言设计清单+编辑器开发清单（Pure 系统暂缓；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变）；更新安装=先卸载再安装新版（GAP-35）**；L2。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`（+1 测试）；无诊断码/语法/其它 crates；测试 **1801→1802**；`borrow_soundness` 69→**70**；`checks` 406 不变。

## 1. 新缺陷（P0 unsound FN 族；R28 发现；R27 代码；rustc 1.100.1 拒）
**① 元素/引用槽赋值**（`sv.v[0] = &mut x` / `sc.a[0] = ...` / `sv.v[0] = r`）：
```man
let mut z = 3; let mut sv = SV(vec_new()); vec_push(sv.v, &mut z)
let mut x = 1
sv.v[0] = &mut x          // 替换槽旧值（z 借用结束）
let q = &mut *sv.v[0]
x = 5                     // R27 exit 0（FN；q 应映 x；rustc 拒）
z = 5                     // R27 拒（FP；旧 z 借用已结束；rustc 允）
```
- **R1** 直写 Vec 元素：写 x 放行（FN）、写旧 z 误报（FP）；
- **Q4b/R3b** 条件 Vec/数组元素（`if flag { sv.v[0]=&mut x } else { sv.v[0]=&mut y }`）：写 x / 写 else 值 y 放行（FN）；
- **R2b** 直写数组元素 `sc.a[0]=&mut x`：写 x 放行（FN）；
- **R5b/R6** 元素槽从引用局部移动 `sv.v[0]=r`（条件/直写）：写 x 放行（FN）。
根因：扫描对含 `Index` 的目标（`sv.v.ptr.*[i]`、`sc.a[i]`）在字段分支后直接 `continue` → 映射不更新；条件写无候选；运行期无“替换槽旧值”结束旧借用；`Use` 引用局部移动无重挂。

**② 条件引用字段直接 `&mut`**：`if flag { w.r = &mut x } else { w.r = &mut y }; q=&mut *w.r; y=5` → R27 exit 0（FN；rustc 拒）。根因：字段目标非必经分支 RHS 的 `match value` 缺 `Rvalue::Ref` 臂（`w.r = ref mut _1` 直接 Ref，不经临时）→ 候选空。

## 2. 修（`crates/l-borrow/src/check.rs`）
1. **元素/下标目标扫描**（语句循环顶部、字段目标之前）：`place.projections` 含 `Index` →
   - `key = key_from_projections`（常量 `[Field v, #0]` / 动态 `[Index]`）、`prefix = prefix_from_projections`；
   - RHS 基：`Rvalue::Ref`（引用链经 `ref_bases`/`ref_candidates` 解析）、`Rvalue::Use` 引用局部（直/候选）、字段源（`field_base`/`field_list`/`vec_candidates`）；
   - 旧基：`field_base`/`field_list`/`vec_candidates` 在 `(root,key)`（动态：`prefix` 下全部）；
   - **直写单源**（必经、非动态、单基）：更新 `field_base[(root,key)]`/`field_list`、清旧候选/ambiguity；
   - **条件/动态/多源**：清该 key（动态清 prefix 下）精确映射 + 旧基∪RHS 基累积到 `vec_candidates[(root,key)]`（动态 `(root,prefix)`）+ `vec_ambig` → 重借用走 R23/R14 多基。
2. **元素槽移动重挂**：`sv.v[0] = r`（`Rvalue::Use` 引用局部）→ post-pass 把源 holder 事实重挂到 `holder=root, holder_path=key`（`[Field v,#0]` / `[Field a,#0]`；`ancestors+=src`）。
3. **运行期槽替换**：元素目标赋值前杀 `holder==root && holder_path==key` 的旧事实（保留 RHS Use 重挂来的事实：`ancestors` 含 `src`）→ 旧值借用结束（R1b z 允）。
4. **字段目标 RHS `Rvalue::Ref` 臂**（非必经分支）：直接 `&mut x` 的基（引用链经 `ref_bases`/`ref_candidates`）加入候选 → `w.r` 条件赋值候选含旧/RHS 基 → q 多基。
**不改**：R25/R26 字段/聚合移动主逻辑；R27 ref 重赋候选；R23/R14 多基；R20 链；R21。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R27 | R28 |
|---|---|---|
| R1 直写 Vec 元素写新 x / 写旧 z | exit 0（FN）/ 拒（FP） | **拒** / **允** |
| Q4b 条件 Vec 元素写 x | exit 0（FN） | **拒**；仅 `*q`/q 死后写 x/y/z 允 |
| R2b 直写数组元素写 x | exit 0（FN） | **拒** |
| R3b 条件数组元素写 else y | exit 0（FN） | **拒** |
| R5b/R6 元素槽 `= r` 写 x | exit 0（FN） | **拒** |
| Q5b 条件引用字段写 else y | exit 0（FN） | **拒** |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-r28.json`；binary sha `F1A44A1D…`） |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） |
| R23–R27 回归 | 通过 | **通过**（borrow 69/69；for_borrow 4/4；全部套件绿） |

## 4. 测试
- 新增 `borrow_soundness` 测试 `element_ref_slot_and_ref_field_conditional`（**7 拒 + 3 允**）：直写 Vec 元素写 x 拒/旧 z 允；条件 Vec 元素写 x 拒、仅 `*q`/q 死后允；直写数组元素写 x 拒；条件数组 else y 拒；直写/条件元素 `= r` 写 x 拒；条件引用字段 else y 拒。
- `borrow_soundness` 69→**70**；总测试 1801→**1802**（1806 tests / 6 ignored / 1800 cargo-passed / +2 rerun）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 70/70；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`checks vec_` 38 全过；`clippy -p l-borrow --all-targets -- -D warnings` 通过。
- `evidence -Update` → 129/1806/6/1800/1802；`-CheckOnly` OK（B2 `borrow_soundness` 70、`checks` 406 同步）；`manifest.tests=1802`。
- **R27 更正（P25/D182）**：R27 测试实际 6 拒+5 允（非 9+4）；M1c 为保守 FP、q-live 重赋为保守拒（P25 指出 Rust 允，R27 报告“rustc 拒”不准确）；IR-46 已 CLOSED_BY_REVIEW（P25 `4147f146`；v34）。

## 5. 全量门/CI（回填）
- 全量门：**通过：`20:58:35–21:12:30`（834.9s ≈13.9min；exit 0；1802 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `95871809`（含 Lead/其他线更新；未触碰本线文件）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`（其余 crates/Cargo/check.ps1/ci.yml 零改动）；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R28 只跑 CI。
- CI：**`110b9d2b` CI run 51592276033 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**。无发布；P0 不 waiver；L2。
- **IR-47 [P0] 已由 Lead 登记 OPEN（v35：47 发现/CLOSED 30/OPEN 8；P0 4：IR-01/02/03/47；P2 4）；R28 修复待 independent P26/verify 复核（不自行关闭；P0 不 waiver）**。
- **IR-46**：CLOSED_BY_REVIEW（P25 `4147f146`；v34）；GAP-03 仍 OPEN。
- **C+4（D178）**：冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED）；暂不做 C+5；**R23–R28 不进 C+4**；C+3/C+2 未动；R20 HOLD；无发布；L2。
- **D179/D180**：当前范围=语言设计清单+编辑器开发清单（Pure 系统暂缓；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变）；更新安装=先卸载旧安装新版（禁止覆盖安装；GAP-35 待实现）。

## 6. 边界（诚实）
- 覆盖：常量下标元素槽（Vec/数组）直写/条件/动态/多源；元素槽引用局部移动；条件引用字段直接 `&mut`；`*q`/q 死后/旧值允；R1b 旧 z 允。
- 保守：条件元素旧值写也拒（候选含旧基）；动态下标目标候选走 `(root,prefix)`（较粗）；字段目标 RHS `Ref` 候选扁平挂前缀；嵌套字段元素（`o.i.v[0]`）、`*sv.v[0]` 复合目标、枚举/RHS 数组嵌套、3+ 分支、循环内元素赋值未穷举；R1 静态回退其它非直线块仍可能 FP。
- **GAP-03 仍 OPEN**（FnOnce、自定义迭代器、线程/锁/SMP 等）；GL-11c/GAP-07/25 仍 OPEN；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B6；无发布；P0 不 waiver；L2。
