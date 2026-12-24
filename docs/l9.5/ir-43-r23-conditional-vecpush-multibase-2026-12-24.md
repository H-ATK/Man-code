# IR-43（P0）：条件/循环多候选 `vec_push` + 重借用——保守多基映射（B6-R23，2026-12-24 傍晚）

> **状态**：实现/测试完成；全量门/CI 见 §5；**IR-43 修复待 independent 复核（不自行关闭；P0 不 waiver）**；C+4 仍含 IR-43（不验收/不重打/不发布）；R23 不进 C+4；GAP-03 仍 OPEN；GL-11c 仍 OPEN；C+4 仍含 IR-43（pinned `7539ff37`；**R23 不进 C+4、不重打、不发布**）；L2。**范围**：`crates/l-borrow/src/check.rs`（`vec_candidates` 候选基记录/传播 + 复用 R14 `dyn_whole`/`dyn_elem_bases` 多基）+ `crates/lanc/tests/borrow_soundness.rs`（+1 测试 `conditional_multi_candidate_vec_push_rejects_aliases`）；无诊断码/语法/其它 crates；测试 **1796→1797**；`borrow_soundness` 64→**65**；`checks` 406 不变。

## 1. 缺陷（IR-43 / P0；`3f0c90e2` 审计 + P22 `2223913e` 确认）
条件分支多候选 `vec_push` + 重借用：
```man
if flag { vec_push(sv.v, &mut a3) } else { vec_push(sv.v, &mut b3) }
let q: &mut i64 = &mut *sv.v[0]
a3 = 5  或  b3 = 5  或 两者
```
R22 代码：**exit 0（接受）** → 写 `a3`/`b3` 在 q 活跃时被放行（unsound FN）；rustc 1.100.1 拒（E0506/E0499 同型）。
根因：非直线块（条件/循环）`vec_push` 只记 `vec_ambig`、不登记 `field_base`；条件两条候选基 → `holder_base[sv]` 歧义（None）→ `q` 重借用映射缺失 → 事实 root 回退聚合 `sv` → 写候选基 a3/b3 与 q 事实（root sv）不同根 → 不冲突。

## 2. 修（`crates/l-borrow/src/check.rs`）
1. **候选基记录**：新增 `vec_candidates: HashMap<(vec 根, vec 前缀), Vec<RefBase>>`；非直线块 `vec_push`（`vec_ambig` 分支）把 RHS 引用基（去重）记入候选；经 `field_base`/`vec_next`/`vec_ambig` 相同传播点复制/清理（字段覆盖清、R18 字段到字段、`v=w`/`s.v=w`、聚合字段/局部赋值、`VecNew` 重置、目标赋值清旧）。
2. **多基事实（复用 R14）**：`Rvalue::Ref` 经 Vec 元素重借用（`&mut *sv.v[0]`）映射缺失（`hb.is_none()`）时，若 `vec_candidates` 有匹配前缀（`key`/`prefix` 以 `(h, vk)` 开头，取最长）→ `dyn_elem_bases = 候选基`、`dyn_whole = Some(vk)` → 生成 **整 Vec 代理事实**（root=sv, path=[Field v]，覆盖 `sv.v` 整体访问/push）+ **逐候选基事实**（root=a3 / root=b3）→ 写任一候选基在 q 活跃时冲突；`*q` 读写仍允许（多事实 → holder 歧义 → 走 probe 自身，同 R14 语义）。
3. `VecCandEntry`/`VecCandSnapshot` 类型别名（clippy `type_complexity` 清零）。
**不改**：R14 动态下标数组多基、R21 直线块、R20 ref 链、R16–R19 移动/重挂逻辑。

## 3. 行为（实测；新测试 + 探针）
| 项 | 场景 | R22 | R23 |
|---|---|---|---|
| C1 | 条件多候选（else：&mut b3）写 `b3` | exit 0（FN） | **拒**（`无法写入 b3：被 &mut b3`） |
| C2 | 条件多候选（then：&mut a3）写 `a3` | exit 0（FN） | **拒**（`无法写入 a3：被 &mut a3`） |
| C3 | 条件多候选同时写 `a3`/`b3` | exit 0（FN） | **拒**（`无法写入 a3`；顺序确定） |
| L1 | 循环单候选写 `a3` | 拒 | **拒**（创建/冲突；方向安全；rustc 亦拒） |
| 条件单候选 | 仅 push `a3` → 写 `a3` / 写无关 `b3` | — | 拒 / **允** |
| `*q=6` | 条件多候选仅写 `*q` | 允 | **允**（`if_multi_ok` 与 rustc 一致） |
| q 死后 | `*q` 后写 `a3`/`b3`（NLL） | — | **允** |
| 无关 `c3` | q 活跃写 `c3` | — | **允** |
| R-12 对照 | 11 用例（`scripts/verify-r12-ir42-repro.ps1`） | 11/11 | **11/11**（`r12-r23b.json`） |
| 示例 19 | R16–R19 行为 | 输出正确 | 输出正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） |

- rustc 1.100.1 对照（`%TEMP%\rs23`）：`if_multi_ok` 允；`if_multi_write_b` 拒；`loop_push_only`/`loop_push_b_write` 拒；与 R23 一致。
- 回归：`borrow_soundness` **65/65**；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`checks vec_` 38 全过；`clippy -p l-borrow --all-targets -- -D warnings` 通过。

## 4. 测试
- `borrow_soundness` 64→**65**（+1 测试 `conditional_multi_candidate_vec_push_rejects_aliases`：C1/C2/C3 拒、L1 拒、条件单候选写 a3 拒、条件单候选写 b3 允、`*q` 允、q 死后候选基允、无关 c3 允）；总测试 1796→**1797**（1801 tests / 6 ignored / 1795 cargo-passed / +2 rerun=1797）；`checks` 406 不变；bins 129；诊断码 102。
- `evidence -Update` → 129/1801/6/1795/1797；`-CheckOnly` OK（B2 `borrow_soundness` 65、`checks` 406 同步）；`manifest.tests=1797`。

## 5. 全量门/CI（回填）
- 全量门：**通过：`17:37:36–17:52:49`（912.5s ≈15.2min；exit 0；1797 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `452668fd`（含 Lead/其他线更新；未触碰本线文件）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`（其余 crates/Cargo/check.ps1/ci.yml 零改动）；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R23 只跑 CI。
- CI：**`304ff0ab` CI run 51559858554 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**。R23 不进 C+4；C+4 仍含 IR-43（非 release-ready；不重打/不发布）；无发布；P0 不 waiver；L2。
- **C+4**：pinned `7539ff37` 含 R22 代码 → **含 IR-43**；按 D176 **不可验收/不重打/不发布/非 release-ready**；**R23 不进 C+4**（后续是否 C+5 由 Lead/用户决定）；C+3/C+2 未动/冻结；发布冻结；无 Release/dev-latest。
- **IR-44**：CLOSED_BY_REVIEW（P22b `23045dbe`；Lead 修复）；非本线。

## 6. 边界（诚实）
- 覆盖：条件分支多候选（2 个候选基）+ 重借用；循环单候选（保守拒）；条件单候选；`*q`/q 死后/无关基/R-12 对照/示例 19。
- 未穷举：3+ 候选/嵌套字段 Vec（`o.i.v`）条件 push/条件 push 后 R18 字段到字段组合/动态下标混合；R1 静态 `holder_base` 回退在其它非直线块仍可能 FP；`straight_blocks` lowering 块序约定不变。
- 保守语义：循环/条件内 `vec_push` 仍可能保守拒绝（多候选时写任一候选基拒；这比 Rust 精确 NLL 更保守但方向安全）；`*q` 在循环单候选下可能因 loop push 本身冲突被拒（rustc 亦拒 loop push）。
- **IR-43 修复待 independent 复核**（本线不自行关闭）；**GAP-03 仍 OPEN**（FnOnce、自定义迭代器、线程/锁/SMP、更多嵌套/组合等）；GL-11c/GAP-07/25 仍 OPEN；候选树不含 B6；不宣称 Gate-L/1.0 完成；无发布；P0 不 waiver；L2。
