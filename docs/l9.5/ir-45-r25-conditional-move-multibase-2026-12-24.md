# 新发现 P0（R25 修复；IR 编号待 Lead/independent 登记，暂记 **IR-45 候选**）：条件分支多次移动/覆盖的 last-wins 映射 → 保守多源（B6-R25，2026-12-24 傍晚）

> **状态**：实现/测试完成；全量门/CI 见 §5；**新 P0 修复待 Lead/independent 登记与独立复核（不自行定号/不自行关闭；P0 不 waiver）**；GAP-03 仍 OPEN；GL-11c 仍 OPEN；**C+4 仍含旧缺陷（pinned `7539ff37`；不验收/不重打/不发布/非 release-ready）**；**R23/R24/R25 不进 C+4**；L2。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`（+1 测试）；无诊断码/语法/其它 crates；测试 **1798→1799**；`borrow_soundness` 66→**67**；`checks` 406 不变。

## 1. 新缺陷（P0 unsound FN 族；R25 发现；rustc 1.100.1 拒）
条件分支对同一目标**多次移动/覆盖**时，扫描按“最后一条赋值”精确映射 → 重借用只挂最后分支/最后值：
```man
// A：两分支字段 Vec 移动
if flag { sa.v = sb.v } else { sa.v = sc.v }   // sb 持 &mut b3；sc 持 &mut c3
let q: &mut i64 = &mut *sa.v[0]
b3 = 5      // flag=true 时 q 映到 b3；R24 代码 exit 0（FN；rustc 拒）
```
同族（R24 代码均 exit 0 放行；rustc 均拒）：
- **B**：两分支 Vec 局部移动 `if flag { v = w } else { v = u }`；`v=w` 分支值 `b3` 写放行；
- **G1**：单分支字段移动 `if flag { sa.v = sb.v }`（初始 `sa.v` 持 `&mut d3`）；旧值 `d3` 写放行（flag=false 时 q 映 d3）；
- **G2**：两分支数组字段移动 `if flag { sc.a = sd.a } else { sc.a = se.a }`；较早分支值 `y1` 写放行；
- **G4/G5**：单分支聚合局部移动 `if flag { s = SP2(&mut x,&mut y) }` / `if flag { s = t }`；旧值 `z` 写放行；
- **G3**：两分支聚合局部移动；较早分支值 `x` 写放行。
根因：非入口块一律按源码顺序处理赋值；`if` 两分支各自 `sa.v = ...` 后，后一条覆盖 `field_base` 映射（last-wins），运行期字段 kill 也按最后映射算 `new_roots`；q 只挂最后分支的基 → 写较早分支/旧值不冲突。

## 2. 修（`crates/l-borrow/src/check.rs`）
1. **必经块判定**：新增 `mandatory_blocks`（避开该块无法到达任何 Return → 每条路径都执行；如 if/else 汇聚 join，即使 preds>1）。`non_straight = bi != 0 && !mandatory_blocks.contains(&bi)`；**必经 join 仍按无条件覆盖**（清旧候选/精确映射），避免把已覆盖旧值误报（R24 回归 `r24_cond_then_r18_overwrite_old_a3_allowed`）。
2. **非必经块的三类移动改为“旧目标基 ∪ RHS 源基”候选**（记 `vec_candidates`，清精确 `field_base`/`field_list`，插 `vec_ambig`；**不**清已有候选 → 跨分支累积）：
   - **字段目标**（Vec/数组/引用字段/嵌套字段）：`if flag { sa.v=sb.v } else {...}`、`sc.a=sd.a`、`w.r=&mut x` 等；候选键 `(root, 字段前缀)`；
   - **Vec 局部**：`if flag { v=w } else { v=u }`（含 `v=vec_new()` 临时路径；fresh 分支加 `!non_straight` 以走候选路径）；候选键 `(target, [])`；
   - **聚合局部**：`s = SP2(...)`（Aggregate）与 `s = t`（Use 聚合）；按字段键 `(target, [Field name]+...)` 累积旧/RHS 基。
3. 重借用仍走 R23/R14 多基：映射缺失（`hb.is_none()`）→ 匹配候选前缀（最长）→ 整代理 + 逐候选基事实 → 写任一候选/旧值在 q 活跃时拒；`*q` 允（多事实 holder 歧义→probe 自身）；q 死后（NLL）允；无关值允。
**不改**：必经块 R18/R19/R16/R17 精确映射；R14 动态下标；R21 直线块；R23 vec_push 候选；R20 ref 链。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R24 | R25 |
|---|---|---|
| A 两分支字段：写 b3 / 写 c3 | exit 0（FN） | **拒** / **拒** |
| A 仅 `*q`；q 死后写 b3/c3；写无关 d3 | 允 | **允** |
| B 两分支 Vec 局部：写 b3 | exit 0（FN） | **拒**；仅 `*q`/q 死后写 b3,c3 **允** |
| G1 单分支字段：写旧 d3 | exit 0（FN） | **拒** |
| G2 两分支数组：写较早分支 y1 | exit 0（FN） | **拒** |
| G3 两分支聚合：写较早分支 x / 分支 g | exit 0（FN） | **拒** / **拒** |
| G4 单分支聚合：写旧 z；仅 `*q`+q 死后写 x/z | exit 0（FN） | **拒**；仅 `*q`+死后 **允** |
| G5 聚合源 `s=t` 单分支：写旧 z | exit 0（FN） | **拒** |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-r25final.json`；binary sha `81B96471…`） |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） |
| R24 回归（条件 push 后必经 R18 覆盖：旧 a3 允/新 b3 拒） | 通过 | **通过**（mandatory_blocks 修正） |

## 4. 测试
- 新增 `borrow_soundness` 测试 `conditional_multiple_moves_conservative_multibase`（**9 拒 + 5 允**）：A 写 b3/c3 拒、仅 `*q`/q 死后允；G1 旧 d3 拒；B 写 b3 拒、q 死后允；G2 数组 y1 拒；G4 旧 z 拒、q 死后允；G3 两分支 x 拒；G5 聚合源旧 z 拒。
- `borrow_soundness` 66→**67**；总测试 1798→**1799**（1803 tests / 6 ignored / 1797 cargo-passed / +2 rerun）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 67/67；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`checks vec_` 38 全过；`clippy -p l-borrow --all-targets -- -D warnings` 通过。
- `evidence -Update` → 129/1803/6/1797/1799；`-CheckOnly` OK（B2 `borrow_soundness` 67、`checks` 406 同步）；`manifest.tests=1799`。

## 5. 全量门/CI（回填）
- 全量门：**通过：`18:59:55–19:14:04`（848.2s ≈14.1min；exit 0；1799 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `320c6342`（含 Lead/其他线更新；未触碰本线文件）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`（其余 crates/Cargo/check.ps1/ci.yml 零改动）；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R25 只跑 CI。
- CI：**`57e69437` CI run 51573236079 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**。无发布；P0 不 waiver；L2。
- **新 P0**：R25 修复待 Lead/independent 登记（IR 编号）与独立复核；**不自行定号/不自行关闭**；P0 不 waiver。
- **C+4**：pinned `7539ff37` 仍含 IR-43 + 本 P0（旧代码）→ 不可验收/不重打/不发布/非 release-ready；**R23/R24/R25 不进 C+4**；C+3/C+2 未动；R20 HOLD；无发布；L2。

## 6. 边界（诚实）
- 覆盖：条件分支（1–2 分支）的字段 Vec/数组/引用字段/嵌套字段、Vec 局部、聚合局部（Aggregate/Use 聚合）移动；单分支旧值保守拒（旧值仍可能被 q 借用）。
- 保守 FP（安全方向）：两分支**都覆盖**旧值的场景下旧值写也被拒（无路径敏感；rustc 可允许）；必经 join 仍精确。
- 未穷举：条件分支 + 嵌套聚合字段移动（`o.i = Inner(...)`）/ Vec 内嵌聚合字段/带早返回分支的 join（join 可能被判非必经 → 保守）/ 3+ 分支组合/循环内多次移动（保守）；R1 静态回退其它非直线块仍可能 FP；`straight_blocks` lowering 块序约定不变。
- **GAP-03 仍 OPEN**（FnOnce、自定义迭代器、线程/锁/SMP 等）；GL-11c/GAP-07/25 仍 OPEN；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B6；无发布；P0 不 waiver；L2。
