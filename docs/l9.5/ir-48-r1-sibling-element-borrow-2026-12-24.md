# B7-R1（新发现 P0 候选，IR 编号待 Lead/independent 登记，暂记 **IR-48 候选**）：元素借用保活整个聚合——兄弟元素根写拒（2026-12-24 深夜）

> **状态**：实现/测试完成；全量门/CI 见 §5（回填）；**新 P0（IR-48 候选）修复待 Lead/independent 登记与独立复核（不自行定号/不自行关闭；P0 不 waiver）**；**IR-47 已 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；GAP-03/GL-11c 仍 OPEN；**D178**：C+4 冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED；暂不做 C+5）；**R23–R28/B7-R1 不进 C+4**；**D179/D180**：范围=语言设计清单+编辑器开发清单（Pure 系统暂缓/慢速保留；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变；更新安装=先卸载再安装；GAP-35 OPEN）；L2。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；无诊断码/语法/其它 crates；测试 **1802→1803**；`borrow_soundness` 70→**71**；`checks` 406 不变。

## 1. 新缺陷（P0 unsound FN；B7-R1 边界探测；R28 `110b9d2b` 代码；rustc 1.100.1 拒）
```man
struct SV { v: Vec<&mut i64> }
let mut z1 = 3; let mut z2 = 4
let mut sv = SV(vec_new())
vec_push(sv.v, &mut z1); vec_push(sv.v, &mut z2)
let q = &mut *sv.v[1]
z1 = 5          // R28 exit 0（FN；q 借用聚合使 sv 活跃 → z1 贷款仍活；rustc 拒）
*q = 6
```
- **K3** 字段 Vec：q 在 `[1]`，写 `[0]` 的根 `z1` → 旧允（FN；rustc 拒）；
- **K4** q 在 `[0]`，写 `[1]` 的根 `z2` → 旧允（FN）；
- **K5** 共享 `q=&*sv.v[1]`（q 活跃）写 `z1` → 旧允（FN）；
- **B7/C2** 两 push + `sv.v[1]=&mut x` + q（elem1）写 `z1` → 旧允（FN）；
- **数组/嵌套字段/多字段结构体同族**：`sa=[&mut z1,&mut z2]; q=&mut *sa.a[0]; z2=5`；`wo=WO(WR(&mut z1),&mut z2); q=&mut *wo.i.r; z2=5`；`w=PM(&mut x,&mut y); q=&mut *w.a; y=5` → 旧允（FN）；
- 旧测试 **10 个 allow 用例**（`b6r2_multi_field_split_other_write`、`b6r5_array_split_write_other`、`b6r5_vec_split_write_other`、`b6r6_nested_split_write_k`、`b6r6_outer_array_split_write_other`、`b6r7_array_i0_write_b`、`b6r7_array_i1_write_a`、`b6r7_vec_i0_write_b`、`b6r7_vec_i1_write_a`、`b6r8_field_vec_split_write_other`）把「q 借一个元素时写兄弟元素根」记为 allow——**与 rustc 不符（sibling 根写应拒）**；本修复把其改 rej。
根因：① q 事实 `ancestors` 含聚合持有者（`sv`/`sa`/`wo`/`w`），但 NLL 释放只按 MIR `live` 判持有者 → 聚合无后续使用时被提前杀，同聚合其它元素贷款随之释放；② `vec_push` 事实 `holder_path` 为空，R28 运行期槽替换只杀 `holder_path==key` → 旧槽事实残存/不精确（`sv.v[0]=&mut x` 后旧 z 事实靠 sv 死亡才结束；带 q 时误报 z）。

## 2. 修（`crates/l-borrow/src/check.rs`）
1. **祖先链保活**（NLL 三处 retain：块入口 `live_in`、语句后 `live_after`、终结符后 `live_out`）：`anc_live` = 自身**活跃的命名持有者**事实的 `ancestors` 集合（`holder_is_tmp` 与未活跃持有者不计、pending 不计）；保留条件 `holder_live_or_pending(...) || anc_live.contains(&h)`。仅当带该祖先的事实活跃时保活；事实释放后恢复普通 NLL（q 死后再写兄弟根仍允）。
2. **元素槽替换按旧基 root 杀旧事实**：扫描期元素目标分支记录 `slot_old_roots[(bi,si)]`（该槽旧基 root 集合）；运行期元素目标赋值时杀 `holder==def && (holder_path==key || old_roots.contains(root))`（保留 `ancestors` 含 RHS 源的事实）→ 旧 z 事实在 `sv.v[0]=&mut x` 时结束（R28 R1b 旧 z 允保持；带 q 也不误报）。
3. **回归更正**：上述 10 个 sibling-allow 用例改 `rej`（`b6r2/5/6/7/8` 相关测试；测试名保留历史；R2/R5/R8 文档注记 B7-R1 更正）；新增 `element_borrow_keeps_aggregate_siblings`（5 拒+2 允）。
**不改**：R28 元素映射/候选语义；R25/R26 移动；R27 ref 重赋；R23/R14 多基；R20 链；R21；`*q`/纯读/ q 死后写/旧槽替换仍允。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R28 | B7-R1 |
|---|---|---|
| K3 字段 Vec q[1] 写 z1 / K4 q[0] 写 z2 / K5 共享 q 写 z1 | exit 0（FN） | **拒** |
| B7/C2 元素替换后 q(elem1) 写 z1 | exit 0（FN） | **拒** |
| 数组/嵌套/多字段兄弟根写（5 族） | exit 0（FN） | **拒** |
| 旧 10 个 sibling-allow 测试 | allow | **rej（rustc 拒；更正）** |
| R28 R1b 旧 z 直写 | 允 | **允**（槽替换杀旧事实） |
| 读兄弟元素 `*sv.v[1]`（q 在 [0]） | 允 | **允**（与 rustc 一致） |
| q 死后写兄弟根（`*q=6; z1=5; z2=5`） | 允 | **允** |
| 仅 push 后读 `*sv.v[0]` 再写 z1（无 q；sv 无后续使用） | 允 | **允**（rustc 允：NLL） |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b7r1.json`；binary sha `6C7C23B0…`） |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） |
| R23–R28 回归 | 通过 | **通过**（borrow 71/71；for_borrow 4/4；全部套件绿） |

## 4. 测试
- 新增 `element_borrow_keeps_aggregate_siblings`（**5 拒 + 2 允**）：字段 Vec q[1] 写 z1、q[0] 写 z2、共享 q 写 z1；数组字段 q[0] 写 z2；嵌套字段 q 写 z2 → 拒；读兄弟元素允；q 死后写兄弟根允。
- 10 个旧 sibling-allow 用例改 rej（`b6r2_multi_field_split_other_write`、`b6r5_array_split_write_other`、`b6r5_vec_split_write_other`、`b6r6_nested_split_write_k`、`b6r6_outer_array_split_write_other`、`b6r7_array_i0_write_b`、`b6r7_array_i1_write_a`、`b6r7_vec_i0_write_b`、`b6r7_vec_i1_write_a`、`b6r8_field_vec_split_write_other`）；R2/R5/R8 文档注记。
- `borrow_soundness` 70→**71**；总测试 1802→**1803**（1807 tests / 6 ignored / 1801 cargo-passed / +2 rerun）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 71/71；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`checks vec_` 38 全过；`clippy -p l-borrow --all-targets -- -D warnings` 通过。
- `evidence -Update` → 129/1807/6/1801/1803；`-CheckOnly` OK（B2 71、`checks` 406 同步）；`manifest.tests=1803`。

## 5. 全量门/CI（回填）
- 全量门：**尝试1 失败（工作区 `cargo clippy --all-targets -- -D warnings`：`borrow_soundness.rs` 里 `index_expr_const_propagation_keeps_element_loan` 的 `acc` 闭包在 sibling-allow 用例全部改 rej 后未使用 → `-D unused-variables`；已移除该闭包）**；**尝试2 通过：`22:09:36–22:23:46`（850.2s ≈14.2min；exit 0；1803 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `ca632b11`（含 Lead/其他线更新）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；B7-R1 只跑 CI。
- CI：**`9fd186bf` CI run 51604123743 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；无发布；P0 不 waiver；L2。
- **IR-48 候选待 Lead/independent 登记与独立复核（未登记前不自行定号/不自行关闭；P0 不 waiver）**；**IR-47 已 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；P0 不 waiver。
- **IR-47**：CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）；**IR-46 CLOSED（P25/D182）**；IR-43/44/45 CLOSED（D177/v32）。
- **C+4（D178）**：冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED）；暂不做 C+5；**R23–R28/B7-R1 不进 C+4**；C+3/C+2 未动；R20 HOLD；无发布；L2。
- **D179/D180**：范围=语言设计清单+编辑器开发清单（Pure 系统暂缓/慢速保留；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变）；更新安装=先卸载再安装（GAP-35 OPEN）。

## 6. 边界（诚实）
- 覆盖：字段 Vec/数组字段/嵌套字段/多字段结构体的兄弟元素根写（q 活跃时）拒；共享重借用；旧槽替换杀旧事实；q 死后/纯读/旧槽替换仍允。
- 行为变更：R2/R5/R6/R7/R8 的 10 个 sibling-allow 用例由 allow 改 rej（rustc 拒；原 allow 属过宽 FN）——已保留测试名并加注；需 Lead/independent 复核确认口径（若认为旧 allow 是刻意保守策略，应登记决策而不是回退）。
- 保守/未覆盖：`*sv.v[i]` 复合目标、动态下标兄弟写、循环内借元素写兄弟、枚举载荷内元素、切片/映射容器、q 经函数调用逃逸（外部调用不建模）等未穷举；祖先链保活依赖 `ancestors` 记录完整性（当前字段/元素/引用链重借用已记）。
- **GAP-03 仍 OPEN**（FnOnce、自定义迭代器、线程/锁/SMP 等）；GL-11c/GAP-07/25 仍 OPEN；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2。
