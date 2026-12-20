# GAP-03（P0）字段级混合路径扩展：常量下标数组元素的字段级运行时 drop 标志——`p.arr[0]`/`a[1]`/嵌套 `p.qs[0].s` 条件 move 不再泄漏（元素守卫）；覆盖 `p.arr[0] = new`/`a[1] = new`/`p.qs[0] = Q(..)` 按 flag 防双 free；`array_elem_flags.rs` 新 2；测试 1669→1671；H3 仍过

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R11（用户 2026-12-20 约 21:5x：清除旧批次待发送自动目标、重开 40 轮 B2 R1–R40、每轮结束自动下一轮）；起点 HEAD `6f9ac30`（B2-R10 收口）。
> 性质：**GAP-03（P0）字段级混合路径扩展（常量下标数组元素 `#i`）**（`crates/l-mir/src/lower.rs`；`l-borrow` 零改动——`<fflag>`/元素路径/`place_key` 均按 MIR 路径通用）→ 按 D91 本地 **precheck + 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码；复用 `E-USE-AFTER-MOVE`/`E-DROP-REF`/`E-UNSUPPORTED` 等）；内建名仍 **32 行**；**测试 1669 → 1671（+2：`array_elem_flags.rs` 新 2；bins 126→127）**。

## 1. 背景（R9/R10 边界 → R11）

- R9/R10 把 `<fflag:#根:名.路径>` 推广到 Struct/Tuple 字段与 Box `*` 路径；**数组元素**仍不候选：`if c { let x = p.arr[0] }`（c=false）→ 元素泄漏（`moved` 流不敏感并集 → 作用域末跳过该元素）；R9 边界登记「数组元素条件 move → c=false 元素泄漏、不双 free」。
- `move_key`/move_check `place_key` 对**常量下标**已用 `#i` 段（R12 元素级部分初始化/移动）；R9/R10 的 HIR 字段链只走 `Field`，Index 返回 None → 元素路径与 `moved` 键错位。
- 动态下标 `a[i]`：`move_key` 退化为整根（`moved` 记根）→ 移动后整数组跳过（**c=false 整数组泄漏、c=true 其余元素泄漏**；不双 free）；`if c { let x = a[0] }` 后读 `a[i]` 因动态路径退化根而 `E-USE-AFTER-MOVE`（保守）。

## 2. 设计（B2-R11）——常量下标元素路径 `#i` 纳入 R9/R10 机制

- **HIR 地点链**（`field_chain_path`）：`Field` 之外新增 `Index { base, index }`——仅 `index.kind == HirExprKind::Int { value, .. }`（常量下标）→ 段 `#<value>`；动态下标/切片/解引用仍 `None`（路径跳过，不整根排除）。`p.arr[0]` → `["arr","#0"]`；根数组 `a[1]` → `["#1"]`；嵌套 `p.qs[0].s` → `["qs","#0","s"]`；`p.arr[0].s`/`[[T;2];2]` 的 `a[0][1]` 同类链。
- **归一化**（`field_chain_mir_path`）：新增 `#i` 段——当前类型必须是 `Array{elem,len}` 且 `i < len` → 段 `#i`，类型转 `elem`；Box `*` 与 Struct/Tuple 仍照旧（`p.b.arr[0]` → `["b","*","arr","#0"]` 由同一循环自然得出）。
- **候选记录**：`note_field_cf` 在 `scan_place_p`/`scan_value` 的 `Index` 分支也调用（外层 Index 表达式 → 元素路径；内层 base 的 Field/Index 照旧记录）→ 数组元素条件使用（move/读/写）时，候选含元素 `["arr","#0"]` 与祖先 `["arr"]`（根数组只有 `["#0"]`）。资格/清置/守卫/`<fflag>` 名称（`p.arr.#0`）完全复用 R9/R10。
- **守卫析构**：`emit_guarded_children` 的 `Array` 分支（R9 已按 `#i` / `array_elem_place` 逆序）直接处理元素候选；`array_elem_place` 用常量下标临时（`const_index: Some(i)`）；move_check `place_key` 对 Index `const_index: Some(i)` → `#i`，`<fflag>` 路径段 `#0` 经 `.` 切分自然对上；`apply_flag_guards` 按 moved 前缀清除（`["arr","#0"]` 及其后代）；无 `Free`/Box 变化。
- **清/置**：`note_place_moved_field_flags`/`note_place_initialized_field_flags` 对 `move_key` 的 `#i` 路径做前缀比较：移动元素清该元素 flag（不动 `["arr"]`；移动整 `arr` 清 `["arr"]`+后代）；`p.arr[0] = new` 置 `["arr","#0"]`（及祖先 `["arr"]`）；整数组赋值全置 true。

## 3. 行为（探针 + 测试；两路 `--run` exit 0；MIR 形状已核）
| 形态 | 结果 |
|---|---|
| `p.arr[0]` 条件 move（`P { arr: [String;2], n: i64 }`）c=false/true | run 0；MIR：`switch _8`/`_9` 元素/祖先守卫 → `drop(_2.arr[_15 x 24])`（元素 0）/`drop(_2.arr[_16 x 24])`（元素 1 静态）；`= const false` 清 flag |
| 根数组 `a[1]` 条件 move（`[String;3]`） | run 0；MIR：`drop(_2[_15 x 24])` 元素守卫 |
| 互斥：`if c { a[0] } else { a[1] }` | run 0；两元素 flag 各自守卫 |
| 嵌套：`w.qs[0].s`（`W { qs: [Q;2], k: String }`） | run 0；MIR：`drop(_2.qs[_20 x 32])`（整元素 Q 候选）/`drop(_2.qs[_21 x 32].s)`（字段候选） |
| 第二元素 `p.arr[1]` 条件 move（元素 0 未移走） | run 0；元素 0 照常析构；MIR 元素守卫 |
| 整数组字段/根条件 move：`let x: [String;2] = p.arr` / `= a` | run 0；MIR：`switch _8` → `drop(_2.arr[..])` 整数组（候选祖先）或 `drop(_9[..])`（x）；无内层候选 → 整棵 Drop |
| 条件 move `a[0]` 后读兄弟元素 `a[1]` | **允许**（R12 元素级路径；`["#0"]` 与 `["#1"]` 不相交）；run 0 |
| 覆盖 `p.arr[0] = new` / `a[1] = new` / 嵌套 `w.qs[0] = Q(..)` | run 0；旧元素/旧 Q 按 flag 守卫（c=true 跳过、c=false 析构）+ 置 true；无双 free |
| 条件 move 后读同元素 `p.arr[0]` | `E-USE-AFTER-MOVE` |
| 整数组移出后读元素 `a[1]` | `E-USE-AFTER-MOVE` |
| 条件 move `a[0]` 后动态下标读 `a[i]` | `E-USE-AFTER-MOVE`（动态路径退化根；保守） |
| 动态下标 move：`if c { let x = a[i] }`（i 非字面量） | 旧保守路径：check/run 0、不双 free、**不装元素 flag**（c=false 整数组/其余元素泄漏）——边界 |
| 直线常量下标 move（`let x = a[0]` 非条件） | 不变（R12 静态元素路径；既有 `array_init` 2 测试全过） |

## 4. 测试（`crates/lanc/tests/array_elem_flags.rs` 新 2；测试 1669→1671；bins 127）
- **`const_index_conditional_element_move_uses_drop_flags`**：`field`（p.arr[0]）、`root`（a[1]）、`two`（a[0]/a[1] 互斥）、`nested`（w.qs[0].s）、`second`（p.arr[1]）、`whole_field`（整 p.arr）、`whole_root`（整 a）、`sibling`（条件 move a[0] 后读 a[1]）；两路 `--run` exit 0；MIR 断言：`.arr[` ≥2、`.qs[` ≥1、`switch copy _` ≥12、`= const false` ≥4。
- **`const_index_conditional_move_overwrite_and_boundaries`**：`overwrite_field`（`p.arr[0] = new`）、`overwrite_root`（`a[1] = new`）、`nested_assign`（`w.qs[0] = Q(..)`）两路 run 0；负例 3：条件 move 后读同元素/整数组移出后读元素/条件 move 后动态下标读 → `E-USE-AFTER-MOVE`；边界：动态下标 move `a[i]` 两路 run 0（旧保守路径、不双 free）。
- **回归**：`array_init` 2、`box_field_move` 4、`box_heap` 5、`init_flow` 8、`field_moves` 3、`checks` 383/1 ignored、`move_borrow`、`nll` 2、`enum_drop` 3、`partial_init` 2、`tuple_syntax` 3、`tuple_struct` 2、`real_bench` 5、`closure_owned_capture` 3、`ref_container_borrow` 2、`for_borrow` 2、`hashmap` 5、`target32_*`、`user_addr_limit_32` 3、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107 全过；`l-frontend`/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 全过。
- `evidence-counts -Update`：bins **127**、tests **1675**、ignored 6、cargo-passed **1669**、门预期 **1671** = manifest ✓。

## 5. 性能/H3（B2-R11 后）
`scripts\stress-h3.ps1 -Scale 1.0`（2026-12-21 03:2x）：10k-fn 2.02s/174.8MB；10k-fields 0.24s/4.7MB；**100k-lines 1.92s/251.6MB**（预算 10s/2048MB）；200-deep 0.24s exit1；many-blocks-4k 0.71s/57.7MB；test 5.18s；**H3 STRESS PASSED**（硬预算下）；R11 只增常量下标元素路径归一化（`#i` 段）；H3 无数组用例；100k 行 1.96→1.92s（噪声内）；readall 40k 无数组不受影响（R7 边界 ~14.9s）。

## 6. precheck、门、提交（回填）
- 测试数：1669 → **1671**（+2）；诊断码 **102**；内建名 **32 行**。
- precheck（2026-12-21 03:18:49–03:23:25，≈275.8s；开跑 HEAD `6f9ac30`（B2-R10 收口；修复 AI 窗口 423–462 已收尾；D91 门中只读/待命）+R11）：musl 0、crates 0、lanc 定向 0、**clippy 0**、fmt 0、evidence-counts 0 → **67 行 / 986 passed / 0 failed / 1 ignored**（`array_elem_flags` 2、`array_init` 2、`box_field_move` 4、`box_heap` 5、`init_flow` 8、`field_moves` 3、`checks` 383/1 ignored、`move_borrow`、`nll` 2、`enum_drop` 3、`partial_init` 2、`tuple_syntax` 3、`tuple_struct` 2、`real_bench` 5、`closure_owned_capture` 3、`ref_container_borrow` 2、`for_borrow` 2、`hashmap` 5、`target32_heap` 2、`target32_layout` 3、`user_addr_limit_32` 3、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107、`l-frontend`/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 等；未含 conformance 15）。
- **官方门尝试 1 通过（2026-12-21 03:23:25–03:33:52，≈627.0s；开跑 HEAD `6f9ac30`（B2-R10 收口；树含 R11 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1671 passed / 0 failed / 6 ignored / 144 行 / 627.0s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；**`array_elem_flags` 2、`array_init` 2、`box_field_move` 4、`init_flow` 8、`checks` 383/1 ignored、`conformance` 15（完整）、`tuple_syntax` 3、`tuple_struct` 2、`real_bench` 5、`nll` 2、`cli` 64、`dap` 107、`fmt` 7、`test_cmd` 26 等；`evidence counts` 步骤门内执行 → `EVIDENCE COUNTS OK`**。**P-51**：窗内无提交（`6f9ac30..HEAD` 空；修复 AI 窗口 423–462 已收尾待命）→ 无需 P-51 复跑（门即稳定树）→ **最终 1671 = 门 1671 + 0**（R10 1669 + `array_elem_flags` +2）。**D91 实测**：precheck 1 次 + 门 1 次；无门重试/无并发 flake；门 627.0s；一次通过；conformance 完整。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R11 改动在门快照工作树内）；见上。
- 最终：**1671 = 门 1671 + 0**；**提交**：**`1f7f56f`**（`l-mir/src/lower.rs`、`lanc/tests/array_elem_flags.rs` 新 2、`evidence-counts.json`、R11 证据、P-90、21 §323、22 GAP-03、17 GL-04a、三环 + 状态提交）；CI：R10 `6f9ac30` ci+release success（`0479ed1` 无 runs）；**R11 `1f7f56f` 推送后 pending（B2-R12 回填）**；**门后孤儿 0**。

## 7. 边界（如实）与后续
- **动态下标 `a[i]` 元素级 flag 未做**（R11 只收常量下标）：`move_key`/`place_key` 对动态 Index 退化整根 → move 记整根、作用域末跳过整数组（c=false 整数组泄漏；c=true 其余元素泄漏；不双 free）；条件常量 move 后动态下标读 → `E-USE-AFTER-MOVE`（保守）；动态下标元素移出/部分 move 仍是 GAP-03 余项。
- **不做元素 flag**：`&`/`&mut`/裸指针借用路径（归一化 None）；未初始化声明根（R19 根 flag）字段/元素条件 move 仍旧路径（c=false 可能泄漏）；根有整根条件消费 + 元素使用（整根候选要求无投影；交 R4/边界）；循环携带/混合分支后继续使用 → `E-USE-AFTER-MOVE`（循环携带条件元素 move 未单独测）；`drop(a[0])` 仍 `E-DROP-REF`；`drop(a)` 与元素 move 混用仍 `E-USE-AFTER-MOVE`。
- **未单独测**：数组嵌套数组 `a[0][1]`、数组在元组/Box 内（`t.0[0]`、`p.b.arr[0]`；归一化/守卫按 `*`/`#i` 多段设计支持）、`Box<[T;N]>`、切片 `a[0..2]`（非元素 move；Slice 不候选）、`for` 遍历下条件元素 move。
- **验证口径**：泄漏修复以 **MIR 元素守卫形状（`drop(_2.arr[_[..]]`/`drop(_2.qs[_[..]].s)`）+ 路径分析 + 两路 run（覆盖防双 free）** 为证据；**未做运行期分配计数** → 不宣称运行期零泄漏实测。
- 仍缺（D90 全部 1.0 必做）：GAP-03 动态下标元素移出/FnMut/FnOnce/`*r` 引用 T/自定义迭代器/字段级未初始化根混合/OQ-U-07/08/09/线程锁 SMP；GAP-07 `validate`/EFAULT/页表/CR3/32 位 hosted-内核堆/`cap_revoke_all(domain)`/TOCTOU/DMA；GAP-25 H3 连续夜间/Linux 宿主原生全量/多机 RSS/parser 形式等价/liveness worklist（readall 40k 14.9s）；GAP-19/GL-04f 余项（`if let`/`while let`/`let ... else`/`for (a,b)`/元组·结构体模式 match/单元素元组/模式糖/`fmt` 折行）；GL-11c 余项；GL-11a/b/d/f–k；GL-08/09/10；手册/dogfood/契约；COMMON-01。
- **GAP-03 仍 🟡（字段/Box/常量下标元素已做；动态下标、未初始化根、FnMut 等余项仍在）；GAP-07/25/30 仍 🟡；GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试 **1671**。
