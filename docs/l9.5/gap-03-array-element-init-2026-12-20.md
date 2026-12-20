# GAP-03 主线新一批 R12/40（2026-12-20）：数组元素级部分初始化 + 常量下标元素级 move/drop（GL-04a；修旧 `arr[0]` 元素 move 后整根 Drop 双 free P0）

> 台账：`docs/l9.5/mainline-40-rounds-2026-12-20.md` R12；用户 2026-12-20 08:14「继续。每轮结束后自动下一轮。直接开40轮」；D90 已批（全部功能不后置）；D91（质量不降提速：本轮 P0/借用/codegen → 全量门+完整 conformance；门中修复 AI 只读/待命）。
> 前置：R9（结构体字段级部分初始化 + 条件 return + match arm 作用域；`docs/l9.5/gap-03-partial-init-2026-12-20.md`）；R7（赋值/替换旧值析构 + `E-UNINIT-USE`）；R1（owned enum match move）。
> 诊断码仍 **102**（`E-*` 99 + `W-*` 3；R12 无新码）。

## 1. 背景与旧行为（R11 后、R12 前实测）

- R9 的字段级部分初始化为「结构体字段」；R9 边界列着「数组/元组字段级不跟踪」。旧行为：
  - `let mut arr: [String; 2]; arr[0] = string_from("aa"); arr[1] = ...`：两条赋值**静默不计入初始化**（`mark_place_initialized` 对非 Field 投影 no-op）→ 之后读 `arr[0]`/`arr[1]` 均 `E-UNINIT-USE`（`（旧实测）`）；`arr[0]` 重赋值不 drop 旧元素；作用域末根未初始化 → **不 Drop**（泄漏；整根与元素都不析构）。`struct HA { arr: [String; 2], k: i64 }` 的 `h.arr[0]` 同样被拒（`h` 根未初始化）。
  - **旧 P0 双 free（R12 实测）**：`let mut arr: [String; 2] = [a, b]; let s = arr[0]; arr[1] = string_from("ccc")` → 旧 `--run` **exit 116**。原因：`move_key` 对 Index 退化为根 → `let s = arr[0]` 把**整根**标 moved；`arr[1] = new` 的 `drop_old_for_assign` 把 root 视为 moved 跳过、`unmark_place` 又把整根 moved 清掉 → 作用域末整根 Drop 连 `arr[0]` 一起 free → 与 `s` 双 free。旧 `let s = arr[0]; let t = arr[1]` 也 `E-USE-AFTER-MOVE`（`arr` 已 move/drop）。
  - **旧复合赋值静默读垃圾**：`let mut arr: [i64; 2]; arr[0] += 1i64` → 旧 `--check` 0、`--run` 0（读出未初始化垃圾并写回）；`let mut h: H2; h.s = ...; h.k += 1` 同理（R12 一并补守卫）。
- 元组：源语法当前不支持（`(A, B)` 类型 / `t.0` → `E-PARSE-TOKEN`；`TyData::Tuple` 仅布局层）→ 本轮只做数组；R9/R12 边界仍写「元组源语法不支持」。

## 2. 设计/实现

- **`Projection::Index` 增 `const_index: Option<u64>`**（`l-mir/src/mir.rs`；降级期常量下标；codegen/verify/print 仍用 `index` 局部；构造点仅在 `lower.rs`，动态下标/循环临时/切片为 `None`）。
- **`move_key` 路径键扩展**（`lower.rs` + `move_check.rs` 的 `place_key`）：`Field` → 字段名；`Index { const_index: Some(i) }` → `#i` 段；动态下标/`Deref` → 根（保守）。
  - 常量下标：`arr[0]`、`h.arr[0]`、`arr[0][1]` 元素级初始化标记/移出/整根 drop 跳过；`is_initialized` 前缀覆盖（`#0` 初始化后 `arr[0]` 可读/可借用；`arr[1]` 仍拒）。
  - 动态下标（循环变量/局部）：写未整体初始化根不计入初始化（保守）；读 → `E-UNINIT-USE`；`let s = arr[i]` 移出按整根保守（后续整根使用拒绝、循环尾跳过 drop → 可能泄漏但**不双 free**）。
- **`upgrade_init`/`ty_at_field_path`/`child_segments`**：结构体按字段、数组按 `#0..#len-1` 合并；子集全齐 → 父路径（`h.arr`）或整根；嵌套数组/结构体字段同规则；`if` 合并沿用 R9 通用集合交集（两分支同元素 → 保留；都全齐 → 整根）。
- **读守卫**：`lower_expr` 数组下标 `arr[i]` 的 `uninit_read_ok` 放到**加完 Index 投影之后**（常量下标按元素判断；`let x = arr[0]`/`return arr[0]`/操作数路径一致）；借用地点的 `uninit_read_ok`（`&arr[0]`）沿用通用逻辑，现按元素路径给「（元素 `arr[0]` 未初始化）」；整根 `&arr`/`let g = arr`/传参/for 遍历/动态读仍按根（未整体初始化 → 拒绝）。
- **析构**：`emit_init_drops_at`/`emit_field_drops` 支持数组元素（逆序；只 drop 已初始化/未移走元素；元素 place 用 `array_elem_place` 新建 `usize` 常量下标临时 + `Index{const_index}`）；`emit_init_field_drops` 整根被移走（`moved` 含空路径）→ 不再滴元素（保守防双 free）；`emit_remaining_drops` 部分 move 后按 `#i` 跳过已移走元素、drop 其余（修旧双 free）。
- **`AssignOp`**：读旧值前 `is_initialized` 检查；未初始化（局部/字段/元素）→ `E-UNINIT-USE`（旧 `arr[0] += 1`/`h.k += 1` 静默读垃圾 → 现拒绝）。
- **诊断**：`uninit_field_note` 渲染 `#i` → `[i]`：`（元素 `arr[0]` 未初始化）` / `（元素 `arr[1]` 未初始化）`（嵌套 `h.arr[1]` → `元素 `arr[1]``）；纯字段保持 `（字段 `x` 未初始化）`。
- 诊断码仍 **102**；18/l2 无新增。

## 3. 测试（`crates/lanc/tests/array_init.rs`，2 项；定向 2/2，28.74s）

`array_elements_partial_init_and_element_moves`（20 正例，`--run` 0 + MIR/IR drop 计数）：
1. 两元素都赋值 → 升级整根：整根 drop 1（无元素级）；IR 1。
2. 只 `arr[0]` → 只 drop `arr[0]`（元素级 1；`drop(_1[...]`）；不 drop 未初始化 `arr[1]`、不整根；IR 1。
3. Copy 数组部分初始化 + 读：无 drop；运行期值正确。
4. 部分初始化重赋值同一元素：旧 `arr[0]` + 新 `arr[0]` 各元素级（2）；IR 2。
5. 全初始化后重赋值 `arr[0]`：旧元素 drop 在写入前（位置断言）+ 作用域整根 drop（1 元素 + 1 整根）；IR 2。
6. 部分初始化后整根赋值 `arr = [..]`：先 drop 旧已初始化元素（1 元素）+ 新整根 drop（1）；IR 2。
7. `h.arr[0]`/`h.arr[1]`/`h.k` 全齐 → 整根 drop 1；IR 1。
8. 嵌套仅 `h.arr[0]`：只 drop `h.arr[0]`（元素级；路径含 `.arr[`）；IR 1。
9. `h.arr` 全齐但 `h.k` 未初始化：drop `h.arr` 整字段（非元素级、非整根）；IR 1。
10. 二维 `[[String;2];2]` 全齐 → 整根 1；IR 1。
11. 二维仅 `arr[1][0]` → 只 drop 该元素（drop 行含两层下标）；IR 1。
12. 元素 move + 另一元素读（旧 `E-USE-AFTER-MOVE`）→ 允许；只 drop 未移走 `arr[1]`（元素）+ `s`（局部）；IR 2。
13. **旧双 free 回归**：`let s = arr[0]; arr[1] = "ccc"` 旧 `--run` 116 → 现 0；旧 `arr[1]` + 新 `arr[1]` 元素级 2 + `s`；IR 3。
14. 元素 move 后整根赋值：旧未移走 `arr[1]` 元素级 1 + `s` + 新整根 = 3；IR 3。
15. 两元素都 move：无元素级 drop；只 drop `s`、`t`（2）；IR 2。
16. `if` 两分支都初始化 `arr[0]` → 合并后读 `arr[0]` 合法；只 drop 元素 `arr[0]` 1；IR 1。
17. `if` 两分支都初始化全部元素 → 合并升级整根；整根 move 给 `g` 合法（`arr` 不再 drop；只 drop `g` 整根）；IR 1。
18. 部分初始化 `arr[0]=1; arr[0]+=2` → 3；无 drop。
19. 部分初始化经 `return arr[0]` 移出（helper）：运行期 0；`take_first` MIR 存在。
20. Copy 元素 move 读（`let x = arr[0]`）+ 读 `arr[1]`：无 drop、无 move 追踪。

`uninitialized_or_moved_array_elements_are_rejected`（15 负例 + 1 正例回归）：
1. 读未初始化元素 → `E-UNINIT-USE` +「（元素 `arr[1]` 未初始化）」；
2. 借用未初始化元素 `&arr[0]` → `E-UNINIT-USE` +「不能借用未初始化的局部 `arr`（元素 `arr[0]` 未初始化）」；
3. 移出未初始化元素 `let s = arr[0]` → `E-UNINIT-USE` + 元素后缀；
4. 部分初始化整根借用（传 `&[String; 2]` 形参）→ `E-UNINIT-USE`「不能借用未初始化的局部 `arr`」；
5. 部分初始化整根 move `let g = arr` → `E-UNINIT-USE`「读取未初始化的局部 `arr`」；
6. 部分初始化整根传参 → `E-UNINIT-USE`；
7. 单分支初始化 → 读 `arr[0]` `E-UNINIT-USE` + 元素后缀；
8. 两分支不同元素（then #0 / else #1）→ 读 `arr[0]` 拒绝；
9. 嵌套 `h.arr[1]` 未初始化 → 元素后缀；
10. 动态下标写未整体初始化根（保守不计入）→ 读 `arr[0]` 拒绝；
11. 未初始化元素复合赋值 `arr[0] += 1`（旧静默读垃圾）→ `E-UNINIT-USE`；
12. 未初始化字段复合赋值 `h.k += 1`（R12 补守卫）→ `E-UNINIT-USE`；
13. 部分初始化 for 遍历 → `E-UNINIT-USE`；
14. 元素 move 后读该元素 → `E-USE-AFTER-MOVE`；
15. 元素 move 后 `drop(arr)` → `E-USE-AFTER-MOVE`；
16. 正例回归：`h.arr[0]`/`h.k`/`arr[0] += 2` → `--run` 0。

回归：R7/R8/R9/R10 定向（`partial_init` 2、`replace_drop` 2? 等）与 precheck/门见 §4。

## 4. 回归、precheck、门、P-51、提交（回填）

- **precheck 1（2026-12-20 15:10:49–15:16:48，≈359s；开跑 HEAD `0ebfbd7`（D91 质量不降提速 docs；其前 433 收口 `6907e68`）；D91 门中修复 AI 只读/待命）**：musl 0、crates 0、`--bin lanc` 68、lanc 0、clippy 0、fmt 0 → **66 行 / 930 passed / 0 failed / 1 ignored**（`checks` 383/1 ignored、`cli` 64、`test_cmd` 26、`array_init` 2、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5）。
- **官方门尝试 1 通过（2026-12-20 15:16:48–15:29:17，≈749.4s；开跑 HEAD `0ebfbd7`（D91 docs；含修复 AI 433 收口；树含 R12 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交；434/435 草稿未提交为 untracked）**：**exit 0 / 1633 passed / 0 failed / 6 ignored / 133 result 行 / 749.4s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`checks` 383/1 ignored、`cli` 64、`bin` 68、`dap` 107、`lsp` 8、`fmt` 7、`test_cmd` 26、`conformance` 15（完整：QEMU 五档 15 次 + 随机种子 4 + positive 108/negative 118）、`array_init` 2、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5。**P-51**：窗内无提交（修复 AI D91 门中暂停；434/435 仅未提交草稿）→ 无需 P-51 复跑（门即稳定树；R12 改动全在门快照工作树内）→ **最终 1633 = 门 1633 + 0**。**D91 实测**：precheck 1 次 + 门 1 次；本轮无门重试/无并发 flake（对比 R11 4 次门重试 ~70min）。
- **P-51**：窗内无提交 → 无 P-51 复跑（门即稳定树；R12 改动在门快照工作树内；修复 AI 434/435 门后草稿未提交）；见上。
- 测试总数：**门 1633** → **最终 1633**（= 门 1633 + 0）；诊断码 **102**。
- **CI**：R11 `6f29d15` ci success、`73a93da` ci success + release success；`0ebfbd7`（D91 docs）ci success；修复 AI 434/435 门后草稿未提交（观察）；**R12 推送后 pending（R13 回填）**。
- **提交**：**`ecb0805`**（11 文件 +1125/−86：`mir.rs`/`lower.rs`/`move_check.rs`、`array_init.rs`、证据、10/17/22/三环/21 §302/P-69）+ 状态提交（HANDOFF/交接/manifest/台账/hash/CI 回填）；**门后孤儿 0**。

## 5. 边界（如实）

- 数组元素级仅**常量下标**；动态下标（循环变量/局部）写未整体初始化根保守不计入初始化、move 按整根；`arr[i]` 动态读/写在根整体初始化后照旧工作。
- 元组源语法不支持（`(A,B)`/`t.0` 解析报错）→ 未做元组字段级；`Tuple` 仅布局层保留。
- `drop(arr[0])` 仍受 `drop(v)` 只接受直接局部（`E-DROP-REF`）——本轮未扩 drop 内建；元素析构由作用域/重赋值/整根赋值触发。
- 部分初始化数组的整根操作（`&arr`/`let g = arr`/传参/for/动态下标读）→ 拒绝（必须整体初始化）；`h.arr` 全齐而其他字段未初始时可整字段 drop（正确）。
- 动态下标移出 owned 元素（`let s = arr[i]`）按整根保守（之后整根使用被拒；剩余元素不 drop → 可能泄漏、不双 free）。
- 不实现：FnMut/FnOnce、`Box` 字段部分移动、`for` 借用、循环携带初始化/drop 标志、线程/锁/SMP/litmus、OQ-U-07/08/09（D90：全部 1.0 必做）；raw 指针 GAP-04。
- **GAP-03 仍 🟡**；**Gate-L 未过、无发布**；诊断码 **102**；测试数以官方门为准。
