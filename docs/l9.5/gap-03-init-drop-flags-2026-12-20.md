# GAP-03 主线新一批 R19/40（2026-12-20）：初始化 drop 标志——`let mut s: T`（无初值、owned）运行时 `<init-flag:s>` bool：`if` 条件/循环携带首次整体初始化、覆盖先按 flag 析构、作用域末按 flag 守卫析构、显式 drop 后清 false

> 台账：`docs/l9.5/mainline-40-rounds-2026-12-20.md` R19；用户 2026-12-20 08:14「继续。每轮结束后自动下一轮。直接开40轮」；D90 已批（全部功能不后置）；D91（质量不降提速：本轮 init/drop lowering 轮 → 全量门+完整 conformance；门中修复 AI 只读/待命）。
> 前置：R7（赋值旧值析构/`let mut x: T` 未初始化）、R8（may-init 分支/循环保守；循环携带首次初始化 `E-UNSUPPORTED`）、R9（字段级部分初始化 + 分支交集合并）、R12（数组元素级 move/drop）、R14（字段级 move/drop）、R18（Box 字段部分移动）、R17（for 借用）。
> 诊断码仍 **102**（无新码）；内建名仍 **32** 行（无新内建）。

## 1. 背景（R19 前）

- R8/R9 的初始化是**静态 must-init**：`if` 两分支交集、循环后恢复进入前状态；`let mut s: String`（无初值、owned）在条件/循环里首次整体赋值后：
  - `if c { s = string_from("aa") }` / `if true { ... }` → **允许**，但 `initialized` 合并为 false → 作用域末 `emit_remaining_drops` 走 `emit_init_field_drops`（无字段记录）→ **不 drop（泄漏）**；R19 前实测 `if true`/`if c` 的 `--run` 为 0（观测不到泄漏），`--emit-mir` 无任何 `drop`（c1/c8 探针）。
  - 循环内首次初始化（`for`/`while`/`loop`）→ `E-UNSUPPORTED`「不能在循环内首次初始化 owned 局部 `s`：循环携带初始化/析构状态未实现」（R8 明确拒绝，避免第 1 轮 drop 垃圾 / 后续轮不 drop 泄漏）。
  - 条件/循环初始化后显式 `drop(s)` → `E-UNINIT-USE`（`drop` 需静态确定已初始化）。
- 结果：GAP-03「循环携带初始化（drop 标志）」缺口；条件整体初始化还有**泄漏**。

## 2. R19 语义

- **drop 标志**：`let mut s: T`（无初值、`T` needs_drop、可变）→ 分配 bool 标志局部 `<init-flag:s>`（初值 `false`；在 `s` **之后**分配 → 既有局部编号不变）。
- **整体初始化**（整根赋值 `s = ...`，或字段齐升级为整根）→ `flag = true`、`may_init = true`。
- **作用域末 / return / 循环 break 等释放路径**（`release_scope`/`release_all_locals`）：带标志的根：
  - 整根已移走（静态 `moved` 含空路径）→ 保守跳过（与旧行为一致；见 §6 边界）；
  - `may_init=false` → 只做 R9 静态字段析构（`emit_init_field_drops`；字段级部分初始化保持原行为）；
  - `may_init=true` → `switch flag { 0 → 静态字段析构；1 → 按 moved 状态析构剩余字段（空 moved → 整根 Drop） }`；
  - 标志局部延后到根析构之后 `StorageDead`（守卫要读它）。
- **覆盖旧值**（`s = new`、循环内重复赋值）：带标志根 → 先按同一 flag 守卫析构旧值（`flag=true` → 剩余字段；`false` → 静态字段），再存新值并 `flag=true`。循环 `for i in 0..3 { s = ... }` 每轮先 drop 上一轮值，作用域末 drop 最后一轮值。
- **循环携带首次整体初始化**：`for`/`while`/`loop` 内首次 `s = ...` **允许**（`flag` 初值 false：第 1 轮无旧值不析构；后续轮按 flag 析构旧值；循环后 `may_init = before ∪ body`）。`for` 可 0 次、`break` 路径等由运行时 flag 精确处理。
- **`if` 条件初始化**：`if c { s = ... }`（含 `if true`）→ `may_init` 取并集 → 作用域末按 flag 守卫析构 → **不再泄漏**；两分支都初始化 → 静态 `initialized=true`（可读）+ flag 守卫析构。
- **`return` 路径**：分支内整体初始化后 `return` → 该路径释放时按 flag 守卫析构；落空路径状态由 `if` 合并恢复（不误伤）。
- **显式 `drop(s)`**：仍要求静态确定已初始化（may-init 显式 drop → `E-UNINIT-USE`）；静态确定已初始化的带标志根 drop 后 `flag=false`（循环内 `s = ...; drop(s)` 每轮先析构再清标志、下一轮重新赋值；作用域末不再重复析构）。
- **读**：不变——must-init；`if c { s = ... }` 后读、循环首次初始化后读仍 `E-UNINIT-USE`（作用域末自动按 flag 析构；要读请先在所有路径/循环外初始化）。
- **字段级循环携带首次初始化**：仍 `E-UNSUPPORTED`（flag 只覆盖整根）→ 文案「`h` 的字段/元素：循环携带**字段级**初始化未实现」，提示整体赋值已支持/循环外先整体初始化。
- **探针**（`man_r19_probe`）：n1 循环条件首次初始化、n2 循环无条件初始化、n16 while、n8 loop+break、n12 Vec 循环、n4 循环后覆盖、n15 循环内覆盖、n5/n7 `if` 运行时/两分支、n13 分支 return、n14 分支内显式 drop、n9 字段级部分初始化均 `--check` 0 / `--run` 0；n10 字段级循环携带 → 新 `E-UNSUPPORTED`；n3 循环后显式 drop、c6/c7 未初始化/条件初始化显式 drop → `E-UNINIT-USE`。
- **MIR 证据**（n1）：`let _1: String; let _2: bool;` `_2 = const false`；`_1 = _8`；`_2 = const true`；循环出口 `switch copy _2 { 0 → else, otherwise → then }`，`then: drop(_1)`；作用域末 `storage_dead(_1)` 后 `storage_dead(_2)`。

## 3. 实现（`crates/l-mir/src/lower.rs`）

- 新增 `Lowerer` 字段：`init_flags: Vec<Option<LocalId>>`（根 → 标志局部）、`may_init: Vec<bool>`（根是否可能整体初始化过；与 `initialized` 的 must-init 正交）；`new_local` 同步 push；`Lowerer::new` 初始化。
- `HirStmt::Let`：`init.is_none() && mutable && needs_drop` → 根之后 `new_local(bool)`、`mark_live`、`flag=false`、`init_flags[id]=Some(flag)`；`may_init[id]=false`。
- `mark_place_initialized`：整根赋值（含已整体初始化后重新赋值）→ `mark_root_init_flag`（`may_init=true` + `flag=true`）；字段齐经 `upgrade_init` 升为整根 → 同样置位。
- `emit_remaining_drops`：带标志根 → 整根 moved 跳过；`!may_init` → `emit_init_field_drops`；否则 `emit_flag_guarded_drop`（`switch flag`：then=`emit_remaining_drops_forced`（按 moved 剩余字段/整根 Drop）；else=`emit_init_field_drops`）。
- `drop_old_for_assign`：整根带标志 → 整根 moved 跳过；`may_init` → 同守卫析构旧值；否则静态字段。其余（字段/下标/`*r`/`*b` 目标）沿用 R7/R12/R14/R18。
- 显式 `HirCallee::Drop`：整根带标志且静态已初始化 → `Drop` 后 `flag=false`；may-init 仍 `E-UNINIT-USE`（`lower_place` 的未初始化读检查先命中；Drop 分支另留 may-init 专用提示）。
- `release_scope` / `release_all_locals`：主循环跳过 `is_drop_flag_local`；循环结束后再释放本作用域内仍 live 的标志（保证守卫读到的 flag 仍 live；**不改变既有局部编号** → 既有 MIR 编号断言测试无需改）。
- 循环携带检查（`HirStmt::Assign`）：整根 + 带标志 → 放行；否则（字段/元素）仍 `E-UNSUPPORTED`（新文案）。
- `may_init` 合并：`lower_if` 记录 `then_may`/`else_may`，落空分支**并集**（无落空分支取 `may_before`）；`lower_while`/`for_each`（切片）/`for_each_indexed`/`for-range`/`lower_loop`：循环后 `may_init = may_before ∪ may_after`（在读类保留 `initialized` 的进入前 must-init 恢复）；`else` 分支降级前把 `may_init` 复位到 `may_before`。
- `uninit_diag` help / 循环字段级错误文案更新。

## 4. 测试

- `crates/lanc/tests/init_flow.rs`：
  - 第 5 节（while/for/loop 内首次初始化 + 循环后读）：R8 时 `E-UNSUPPORTED`；R19 起初始化允许、**循环后读仍 `E-UNINIT-USE`** → 期望改 `E-UNINIT-USE` /「读取未初始化的局部 `s`」；文件头 R19 说明与边界更新。
  - 新增 `conditional_and_loop_carried_init_use_runtime_drop_flags`：正例 10 个 `run_ok`（for 条件首次初始化、for 无条件+循环后覆盖、while 条件、loop+break、`if c` 运行时、if/else 两分支都初始化后读、分支内 return、分支内显式 drop、循环内覆盖已初始化值、Vec 循环）+ **MIR 证据**（`_2 = const false` / `_2 = const true` / `switch copy _2` / `drop(_1)`；`--emit-mir` 不打印局部名，按小型程序编号断言）+ 负例（字段级循环携带 `E-UNSUPPORTED` 新文案；循环后显式 drop `E-UNINIT-USE`）。**3 项全过**（16.14s）。
- `crates/lanc/tests/partial_init.rs`：文件头边界更新（R19 整根循环携带已支持；字段级仍 E-UNSUPPORTED）；**2 项全过**（26.89s；因标志在根之后分配 + 延后释放，既有 `drop(_1.s)` 等 MIR 编号断言保持）。
- 定向回归：`checks` 383/1 ignored、`replace_drop` 2、`field_moves` 3、`replace_swap` 2、`array_init` 2、`move_borrow` 2、`move_out_of_ref` 2、`for_borrow` 2、`foreach_ownership` 3、`box_field_move` 2、`box_heap` 5、`closure_owned_capture` 3、`ref_container_borrow` 2、`enum_drop` 3、`user_ptr` 3、`user_addr_limit_32` 3、`hashmap` 4、`audit_cap` 2、`cap_lifecycle` 3、`init_flow` 3、`partial_init` 2 全过。

## 5. 回归、precheck、门、P-51、提交（回填）

- **precheck 2（2026-12-20 19:00:29–19:07:26，≈417s；开跑 HEAD `bce18ac`（R18 收口；无新代码；修复 AI 窗口 423–462 已收尾待命；D91 门中只读/待命）**：musl 0、crates 0、`--bin lanc` 68、lanc 0、clippy 0、fmt 0 → **72 行 / 945 passed / 0 failed / 1 ignored**（`checks` 383/1 ignored、`conformance` 15、`init_flow` 3、`partial_init` 2、`replace_drop` 2、`field_moves` 3、`replace_swap` 2、`array_init` 2、`for_borrow` 2、`foreach_ownership` 3、`box_field_move` 2、`box_heap` 5、`user_ptr` 3、`user_addr_limit_32` 3、`hashmap` 4、`audit_cap` 2、`cap_lifecycle` 3、`cli` 64、`test_cmd` 26 等）。**precheck 1（18:54:00–19:00:12）测试全过（945/0/1）但 clippy=101**：`clippy::manual_contains`——`is_drop_flag_local` 里 `self.init_flags.iter().any(|f| *f == Some(id))` → `self.init_flags.contains(&Some(id))`；`cargo clippy -p l-mir --all-targets -- -D warnings` 复跑过 → precheck 2 全过。
- **官方门尝试 1 通过（2026-12-20 19:07:26–19:25:00，≈1053.7s；开跑 HEAD `bce18ac`（R18 收口；无新代码；树含 R19 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1645 passed / 0 failed / 6 ignored / 138 result 行 / 1053.7s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`checks` 383/1 ignored、`cli` 64、`bin` 68、`dap` 107、`lsp` 8、`fmt` 7、`test_cmd` 26、`conformance` 15（完整：QEMU 五档 15 次 + 随机种子 4 + positive 108/negative 118）、**`init_flow` 3**、**`partial_init` 2**、`replace_drop` 2、`field_moves` 3、`replace_swap` 2、`array_init` 2、`for_borrow` 2、`foreach_ownership` 3、`box_field_move` 2、`box_heap` 5、`user_ptr` 3、`user_addr_limit_32` 3、`hashmap` 4、`audit_cap` 2、`cap_lifecycle` 3 等。**P-51**：窗内无提交（修复 AI 窗口 423–462 已收尾待命）→ 无需 P-51 复跑（门即稳定树；R19 改动全在门快照工作树内）→ **最终 1645 = 门 1645 + 0**（R18 1644 + `init_flow.rs` 新增 1 项）。**D91 实测**：precheck 2 次（第 1 次仅 clippy）+ 门 1 次；本轮无门重试/无并发 flake；门耗时 1053.7s（较 R17 683s / R18 824s 偏长，机器负载波动；一次通过）。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R19 改动在门快照工作树内）；见上。
- 测试总数：**门 1645** → **最终 1645**（= 门 1645 + 0；R18 1644 + `init_flow.rs` 新增 1 项）；诊断码 **102**。
- **CI**：R18 `bce18ac` ci success + release success；修复 AI 窗口 423–462 已收尾（项目 320/320、goal 40/40；无新代码）；**R19 `a2bd79e` ci success + release success**。
- **提交**：**`cac903d`**（10 文件 +626/−40：`lower.rs`、`init_flow.rs`、`partial_init.rs`、证据、10/17/22/三环/21 §309/P-76）+ 状态提交（HANDOFF/交接/manifest/台账/hash/CI 回填）；**门后孤儿 0**。

## 6. 边界（如实）与后续

- **读**仍按 must-init：条件/循环首次初始化后直接读 `s` 仍 `E-UNINIT-USE`（作用域末自动按 flag 析构；要读请循环外/两分支都先初始化）。
- **显式 `drop(s)`** 仍要求静态确定已初始化（may-init 显式 drop → `E-UNINIT-USE`）；作用域末自动守卫析构。
- **字段级条件/循环首次初始化**不在 R19：字段级循环携带首次初始化仍 `E-UNSUPPORTED`；条件字段级初始化（`if c { h.s = ... }`）在作用域末只析构静态确定字段 → 另一路径可能泄漏（R9 边界，未设字段级运行时标志）。
- **混合路径**：同一局部在某路径被移出/显式 drop、另一路径仅整体初始化 → 作用域末静态 `moved` 含整根，保守跳过守卫 drop（另一路径可能泄漏；避免混用；见 P-76）。
- 标志只覆盖整根 owned 局部（`let mut s: T` 无初值、可变）；`let s: T`（不可变无初值，无法赋值）不分配标志；Copy 局部无标志（may-init 读仍拒绝）。
- 仍缺（D90：全部 1.0 必做）：字段级运行时 drop 标志、FnMut/FnOnce、动态下标元素移出/部分 move、`*r` 引用 T/更广自别名、自定义迭代器/`while let`、经 `&mut` 引用写非 Copy 结构体字段；GAP-07（页表/CR3/`validate`/EFAULT/TOCTOU/DMA/`cap_revoke_all(domain)`、32 位 `String`/`Vec`/`HashMap`/含胖字段聚合）；GAP-25 余项；GL-11c 剩余；GL-04b、GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-03 仍 🟡**；**Gate-L 未过、无发布**；诊断码 **102**；测试数以官方门为准；文档：22 GAP-03、17、三环、10、P-76、台账。
