# P0 GAP-03 主线 R14（2026-12-19）：字段级 / 部分 move（`l-mir` + `l-borrow`）

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R14/40**（台账 R14–R17 = P0 GAP-03 第一刀）。台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> 22 章 GAP-03 剩余项含「**字段级 move**」（21 章 §2384/§2399 亦列「字段级/部分 move」；13 章 L326「泛型 move/字段级 move 未做（GAP-06）」）。R14 落地**结构体字段级 move / 部分 move**：字段可独立移走、剩余字段仍按 RAII Drop、字段可重新初始化、move 检查路径感知；保持根级 move 既有规则。

## 1. 问题（R14 前）

- `crates/l-mir/src/lower.rs` 与 `crates/l-borrow/src/move_check.rs` 的 moved/dropped 集合只跟踪**局部根**（`HashSet<u32>`）：
  1. `let a = p.s`（`p: Pair { s: String, x: String }`）把整根 `p` 标成 moved → 作用域末 **跳过 `drop(p)`** → 剩余字段 `p.x` 的 `String` **泄漏**（MIR 实证：只有 `drop(_4)`，没有 `drop(_1.x)`）；
  2. `let a = p.s; let b = p.x` 第二个字段被误报 `E-USE-AFTER-MOVE`（根被标 moved）；
  3. `take(p.s)` 等按值传参/聚合搬移同样把整根 `p` 标 moved → 剩余字段泄漏 + 误报；
  4. 结构体含 Copy 字段时，`takei(p.n)`（`n: i64`）按「根类型 needs_drop」把整根 `p` 当 owned 实参 → 误把根标 moved（`p.s` 不再 Drop/后续使用误报）。
- 相关边界：显式 `drop(p.s)` 自 v1 起由 checker 拒绝（`E-DROP-REF`「drop(v) 的实参必须是直接局部变量（v1 不支持临时/字段）」）——R14 **保持该边界**（字段 move 走 `let`/按值调用/返回/聚合/尾部表达式）；`Index`/`Deref` 投影仍退化为根（保守，不新增部分移动语义）。

## 2. 语义（R14 落地）

**结构体字段级 move / 部分 move（含嵌套字段）**
- `let a = p.s`、`return p.s`、`take(p.s)`（用户函数按值实参）、`H(p.s)`/`[p.s]`（聚合）、`vec_push(v, p.s)`（实例 owned 元素）、块尾 `p.s`：**只移走 `p.s`**，不把 `p` 整根标 moved；
- 多个字段可独立移走：`let a = p.s; let b = p.x` → 允许（不再误报）；嵌套字段 `let x = o.i.a` → 允许；
- 作用域末：整根移走 → 不 Drop；**部分字段移走 → 只 Drop 剩余未移走字段（逆声明序；嵌套递归）**；未移走 → 整根 Drop（既有行为）；
- 字段重新初始化：`let mut p = ...; let a = p.s; p.s = string_new(); let b = p.s;` → 允许（目标字段子树清除 moved 状态；之后再移走新值正常；作用域末按剩余字段/整根 Drop）；
- `p.s = q.t`（同根不同字段赋值）：`q.t` 标 moved、`p.s` 重新获得所有权（lower 与 move_check 均按路径键比较，不再因同根而跳过）；
- 含 Copy 字段的按值调用/聚合：按**地点值类型**判 owned（`takei(p.n)` 的 `n: i64` 不搬根；`p.s` 仍正常 Drop）。

**move 检查（`l-borrow`）边界（全部 `E-*` 既有码，无新诊断码）**
- 同字段/整根重复移走或移走后使用：`let a = p.s; let b = p.s`、`let a = p.s; let q = p`、`let a = p.s; drop(a); let b = p.s` → `E-USE-AFTER-MOVE`；
- 部分 move 后整体 drop：`let a = p.s; drop(a); drop(p)` → `E-USE-AFTER-MOVE`（不是整根 double drop；消息仍以根名显示「`p` 已 move/drop，不能再用」）；
- 显式重复 drop 仍为 `E-DOUBLE-DROP`：`drop(s); drop(s)`、`let a = p.s; drop(a); drop(a)`；
- 显式 `drop(p.s)` 仍 `E-DROP-REF`（v1 边界）；非 Field 投影（下标/解引用）退化为根（保守）；
- 根级 move 规则不变：`let q = p`、`[s, s]`、`vec_push(v, s)` 等既有回归全部保留；条件分支里的部分 move 仍按 CFG 并集保守（与根级 move 一致的既有流不敏感限制；见 §5 边界）。

**MIR 实证（R14 后）**
- `let p = Pair(string_new(), string_new()); let a = p.s; drop(a);` → `_4 = _1.s; drop(_4); drop(_1.x)`（**不再整根跳过，也不再整根 Drop**）；
- 嵌套 `let x = o.i.a; drop(x);` → `drop(_6.z); drop(_6.i.b)`（逆声明序：先 `z` 再 `i`，`i` 内先 `b` 再 `a`；`a` 已移走）；无 `drop(_6)`；
- 字段重初始化 `let mut p...; let a = p.s; p.s = string_new(); let b = p.s; drop(a); drop(b);` → `_1.s = string_new(); _5 = _1.s; drop(_4); drop(_5); drop(_1.x)`；
- 两字段都移走 `let a = p.s; let b = p.x; drop(a); drop(b);` → `_4 = _1.s; _5 = _1.x; drop(_5); drop(_4)`，无 `drop(_1)`；
- 按值调用移走字段 `let n = take(r.s)` → 仅 `drop(_15.x)`；Copy 字段 `takei(m.n)` → `drop(_19)`（`m` 整根仍 Drop）。

## 3. 实现落点

**`crates/l-mir/src/lower.rs`**
- `moved: HashSet<u32>` → `HashSet<(u32, Vec<String>)>`（`MoveKey` = 根 + 字段路径；空路径=整根；非 Field 投影退化为根）。
- 新增：`move_key`、`mark_place_moved`（整根移走清子路径）、`mark_local_moved`、`unmark_place`（清目标子树）、`emit_remaining_drops`（整根/部分/未移）、`emit_field_drops`（结构体递归，逆声明序，仅对 needs_drop 字段发 Drop；`struct_def`/`field_offset`）。
- `release_all_locals`/`release_scope`：`!moved.contains(root)` → `emit_remaining_drops(i)`。
- 全部 move 标记点改路径感知：`mark_user_call_args_moved`、`mark_operand_moved`（聚合/容器）、块尾、`let` 初始化（`p.local != id`）、赋值（`unmark_place(target)` + 按 `move_key` 比较源/目标）、`return`、`vec_free`/`string_free`/`drop`/`ret_slot`/match 臂绑定（后几者为整根 `mark_local_moved`）。
- 显式 `drop(v)`：`mark_place_moved(&place)`（checker 仍限制直接局部变量）。

**`crates/l-borrow/src/move_check.rs`**
- `dropped: HashSet<u32>` → `HashSet<(u32, Vec<String>)>`（`MoveKey`）；新增 `place_key`、`paths_overlap`、`is_moved`、`check_moved`、`mark_place_moved`、`unmark_place`、`operand_place`、`owned_operand_place`（按**地点值类型**判 owned）；删除 `operand_root`/`owned_operand_root`。
- `StorageLive/Dead`：清根子树；`Drop`：祖先已 move → `E-DOUBLE-DROP`；仅子孙 move（部分后整体 drop）→ `E-USE-AFTER-MOVE`；否则标记路径；`Assign`：字段重初始化（目标字段曾 move 且无祖先 move）允许并清子树，`let`/赋值按源路径标 move（`p.s = q.t` 同根不同字段也正确），Copy/自赋值走普通读检查；`VecFree/StringFree` 路径感知。
- `Call`：owned 实参按**地点值类型**判（Copy 字段不搬根）；`Callee::Dyn` arg0 只读（R13 保留）；其余 owned 实参按路径检查/标记。
- `Aggregate`/`VecPush`/`VecSet`/`VecInsert`：owned 值按路径标记（`check_operand` 先行报 use-after-move）。
- `check_operand`/`check_place` 统一 `check_moved`；`StorageDead` 清根；`transfer` 并集用 `cloned()`（MoveKey 非 Copy）。

**未改**：`l-hir`/checker/codegen/`E-DROP-REF` 边界；无新诊断码（仍 100）/关键字/BI/EBNF（65 条）/样本。

## 4. 测试

- 新 `crates/lanc/tests/field_moves.rs` **3 项**：
  1. `partial_field_move_drops_remaining_fields`：`Pair` 单字段移走 + 嵌套 `Outer/Inner`（`o.i.a` 移走）；`--emit-mir` 断言 `drop(_1.x)`/`drop(_6.z)`/`drop(_6.i.b)` 存在、无 `drop(_1)`/`drop(_6)`/`drop(_6.i)`；`--run` 0；
  2. `independent_field_moves_reinit_and_copy_field_calls_run`：两字段独立移走、字段重初始化、按值调用移走字段、Copy 字段按值调用不搬根；MIR 断言（无 `drop(_1)`、有 `drop(_8.x)`/`drop(_15.x)`/`drop(_19)`）；`--run` 0；
  3. `field_move_boundaries_are_diagnostics`：同字段两次 / 部分后整体 move / 部分后整体 drop / 用已移字段 → `E-USE-AFTER-MOVE`；`drop(p.s)` → `E-DROP-REF`；`let a = p.s; drop(a); drop(a)` → `E-DOUBLE-DROP`；根级 `drop(s); drop(s)` → `E-DOUBLE-DROP`。
- 定向（2026-12-19 14:xx）：`field_moves` **3/3**；`l-borrow` **6/6**（既有借用/移动回归）。
- precheck（2026-12-19 13:49–13:53，192.2s）：`l-frontend` **66 passed**（含 `grammar_contract` 4/4、`contract` 6/6）；`l-hir` + `l-borrow` 回归全过（含 `l-borrow` 6/6）；`checks` 363 passed + 1 ignored + 15 个 const/layout/dyn/field 系（`field_moves` **3**、`dyn_storage` 3、`const_fn` 4、`layout_generic_len` 3、`layout_in_len` 3、`layout_builtins` 3、`const_assert` 3、`const_enum` 3、`const_static` 6、`const_nested_read` 3、`const_len_expr` 3、`const_array_len` 3、`const_eval_ops` 3、`const_eval_float_cast` 3）= **407 passed / 0 failed / 1 ignored**；`clippy -p l-frontend -p l-hir -p l-mir -p l-borrow -p lanc --all-targets -- -D warnings` → **0**；合计 **616 passed / 1 ignored**（40 result 行）。
- **官方本地全量门**（2026-12-19 13:54–14:04；main `99c4cf3`（Lead 驱动库文档）+ R14 改动；默认 target、串行、无并发全量门）：**exit 0 / 1413 passed / 0 failed / 6 ignored / 108 result 行 / 518.4s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 + H1 fuzz 1；**门后孤儿 0**（无 `a.out`/`lanc`/`qemu` 残留；temp `a.out` 0）。
  - **并发/窗口如实记录**：门启动时 main 为 `99c4cf3`（Lead 驱动库文档）；门运行中修复 AI 281 提交 `08c5659`（`tests/dap.rs` +299 行、新端到端 `dap_dyn_storage_and_vec_methods`、**仅测试**；无生产代码；`dap 49→50`，+1；repair-281 证据 + 待修清单；核对删除 277 条目）、Lead 提交 `ac7a3a5`/`ff9fa60`/`7ae0bde`/`4003381`（驱动库/UI 规划文档，**仅文档**）；门内晚编译的 `dap` 为 **50**（编入 281 的 +1）→ R14 提交 `8555a55` 在其上，**代码/测试树与门树一致**；**1413 = 1409（R13 门）+ `field_moves` 3 + 281 `dap` +1**。
- **CI**：R11 `50446948545` success；R12 `50448743495` success；R13 `50450364170` **success**；276 `50444146625` success；277 `50445599110` success；278 `50447105407` success；279 `50448592567`/`50448348753` success；280 `50450107999` **success**；281 `50451341216` **success**；R14 推送后触发（HEAD 为本轮状态提交；写稿时 pending；R15 核对回填）。
- **孤儿清理/提交**：**门后孤儿 0**（清理前后候选：仅 DSH 自身进程；未杀任何测试进程；temp `a.out` 0）；提交 **`8555a55`**（feature/docs：`lower.rs` + `move_check.rs` + 新 `field_moves.rs` + P-30 + 13/17/22/三环镜像 + 手册 §7.3；9 文件 +581/−123；在 Lead `4003381` 之上；含 281 测试提交 `08c5659` 的树）；状态提交（本证据/台账/21/交接/HANDOFF/manifest + hash 回填）见 `git log`。

## 5. 边界（如实）与 GAP-03 现状

- **条件分支里的部分 move 与根级 move 一样是流不敏感的**：`if c { let a = p.s; drop(a) }` 之后 lower 的 `moved` 已含 `[s]`（不区分路径），作用域末只 Drop 剩余字段；若 `c` 为假，`p.s` 在该路径**仍会泄漏**（与既有 `if c { let a = s }` 的根级泄漏同类，属 v1 move 分析限制，后续轮做流敏感 moved/drop 分析时一并处理）。R14 **不扩大**该限制：仅把「无条件部分 move」从「整根泄漏 + 误报」修成「精确剩余 Drop + 允许」。
- 显式 `drop(p.s)` 仍不支持（`E-DROP-REF`；checker 侧边界）；字段级 drop 可通过移走字段后 `drop(a)` 表达。
- 非 Field 投影（`v[i]`/`*p`）仍退化为根（既有行为）；`Vec` 元素级 move 全建模、`Vec` 的索引移出未做。
- 泛型 move（GL-04b 用户泛型）未做；`Drop` trait / 析构自定义未做。
- **GAP-03 仍 🟡**：R14 只关闭「字段级 move」一项；剩余：线程/`SpinLock`/`Mutex`/`Once`/SMP/litmus/happens-before 借用/可睡 Mutex/优先级/锁序/非 x86 ISR（台账 R15–R17 继续）。
- **Gate-L 未过、无发布**；诊断码 100；P0 = GAP-03/07/25。

## 6. 下一步（R15）

- **R15**：P0 GAP-03 第二刀（按台账 R14–R17；先核 23 章 §4.4/§4.5/§4.6 与现有 `E-ISR-*`/`CriticalSection`/`Shared` 实现，选可验证缺口：可睡 `Mutex`/优先级/锁序、happens-before 借用、`Vec` 元素级 move 流敏感、非 x86 ISR、或 `SpinLock`/`Once` 设计稿 + 最小实现；不猜未定案 API，泛型缺失项先出设计/OQ 登记）。
- 证据/台账：本文件、`docs/l9.5/mainline-40-rounds-2026-12-19.md`、21 §264；`HANDOFF.md`、`status/manifest.json`、`KNOWN_PITFALLS.md` P-30。
