# GL-11c / GAP-30 主线 R26（2026-12-19）：`Box<T>` 收尾——非 Copy/带析构元素 + `box_take` + 字段自动解引用

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R26/40**（GL-11c 收尾）。R25 落了 `Box<T>` 第一刀（堆上可复制纯数据单值：`box_new`/`*b` 读写/`&*b`/move/自动 free）；R26 把 `Box` 扩到**非 Copy/带析构元素**（`Box<String>`/`Box<Vec<T>>`/`Box<Box<T>>`/含 `String` 字段的聚合）、加 `box_take(b)`（取回所有权并释放外壳）、`b.field` 自动解引用（Copy/纯数据字段）、`Box::new(x)` 别名，并把元素 drop glue / move 语义 / 借用冲突 / `#[no_alloc]` 记账补齐。

## 1. 问题（R26 前）

- `Box<String>`/`Box<Vec<T>>`/`Box<Box<T>>`/`Box<Holder{String}>` → `E-UNSUPPORTED`「有析构/堆资源」（R25 第一刀只放行可复制纯数据）。
- 没有取回所有权的方式：`*b` 对非 Copy 元素会把值从堆上复制出来（双所有权/双 free），R25 未支持；`b.field`（`Box<Pair>` 的 `p.a`）→ `E-TYPE-MISMATCH`「这个类型没有字段」。
- 元素 drop glue 只 `free` 外壳；`Box<Box<T>>`/`Box<Vec<T>>`/`Box<Holder>` 会漏掉元素析构。

## 2. R26 语义（边界如实）

- **元素判据 `box_elem_ok`**（`l-hir/src/check.rs`）：**可拥有（owned）类型**——标量/`Unit`/`String`/`Vec<owned>`/`Box<owned>`/纯数据或含堆资源的 struct·enum·数组·元组（递归）；仍**拒绝**引用/裸指针/函数指针/切片/`str`/`Format`/闭包/`dyn`/`Cap`/`Shared`/`Atomic`/`Volatile`/`Mmio` 与 `CriticalSection` 令牌（生命周期/别名/令牌不能藏进堆里）；对齐 >16 仍拒（malloc 只保证 16）。`Box<Vec<&i64>>` 等嵌套引用也被递归拒（诊断元素显示 `Vec<&i64>`）。
- **`box_new(x)` 的 copy/move**：纯数据/Copy 元素（`needs_drop=false`）保持 R25 的**复制**语义（源仍可用）；**有析构元素（`needs_drop=true`：String/Vec/Box/含堆聚合）是 move 进堆**——lower 标 `mark_operand_moved`、move_check 标源 moved（`let s=string_from("a"); let b=box_new(s); let c=box_new(s)` → `E-USE-AFTER-MOVE`；源在作用域末不再析构 → 不双 free）。
- **`*b` 读**：只对 Copy/纯数据元素允许（按值复制）；**非 Copy 有析构元素在值上下文 `*b` 报 `E-UNSUPPORTED`**「不能把 `Box<...>` 里的非 Copy 值移出来（`*b` 只能读 Copy/纯数据元素）」——用 `&*b` 借用读，或 `box_take(b)` 取回所有权（`&*b`/`&mut *b` 走 place 路径不受此限）。
- **`*b = …` 写**：Copy/纯数据元素仍要求 `let mut b`（R25）；**非 Copy 有析构元素写回 → `E-ASSIGN-IMMUTABLE`**「Box 元素是非 Copy 有析构值：`*b = …` 写回暂不支持（用 `box_take` 取回后重新 `box_new`）」（写回需要先析构旧值；第一刀不做；`&mut *b` 字段写同样受「非 Copy 字段」限制）。
- **`box_take(b) -> T`**（新内建 `Callee::BoxTake`；resolve `box_take`）：从堆指针 load `T`（按值移出）→ `free` 外壳；`b` 被**消费**（move）：lower 标 moved、move_check 标 moved → 再用 `E-USE-AFTER-MOVE`（重复 take/移动后 take 均报）；借用检查把 `box_take` 当**写 b**——`let r=&*b; let x=box_take(b)` → `E-BORROW-CONFLICT`「无法写入 `b`：它正被 `&b.*` 借用」（防悬垂）；`#[no_alloc]`/ISR：`box_take` 计 alloc 效果（`alloc_usage` 加 `Rvalue::BoxTake`）；arity 1（`E-CALL-ARITY`）、非 Box 参数 `E-TYPE-MISMATCH`。
- **`b.field` 自动解引用**（`Box<Struct>`）：checker Field 增 `TyData::Box(inner)` 臂、lower 的 `lower_place`/`try_place` Field 增 Box 臂（push `Deref{ty:inner}` 再 Field）；读/写都支持（写需 `let mut b`，经 `place_mutability` 裸局部规则）；**只支持 Copy/纯数据字段**（`element_copyable`）：`b.s`（String 字段）→ `E-UNSUPPORTED`「`Box` 字段访问只支持可复制纯数据字段：`s` 是非 Copy 字段」（避免从堆里移出/覆盖非 Copy 字段造成所有权破坏或旧值泄漏）；未知字段 → `E-FIELD-UNKNOWN`「`Box` 指向的类型没有字段」；非结构体 Box（如 `Box<i64>`）字段 → 同 FIELD_UNKNOWN。
- **`Box::new(x)` 别名**：resolve 的 `Expr::Variant` 路径 `Box::new` → `Callee::BoxNew`（内建类型没有 impl/关联函数表；与 `box_new` 等价）。
- **元素 drop glue**：`collect_drop_types` 对 `TyData::Box(elem)`：若 `elem` needs_drop 则 push（生成元素 helper）；`emit_drop_helpers` Box 臂：`load ptr` → 若元素 needs_drop 调 `@__man_drop_<elem>(%d)` → `free(ptr %d)`。覆盖 `Box<String>`（String helper free 数据 + free 外壳）、`Box<Vec<T>>`（元素+缓冲 + 外壳）、`Box<Box<T>>`（内层 helper + 外壳）、`Box<Holder{s:String}>`（结构体 helper 逐字段 + 外壳）、`[Box<T>;N]`/struct 字段含 Box（既有聚合 helper 递归）。`drop_glue_allocs` Box=true 保持（`#[no_alloc]` 里 Box 的隐式 Drop 也计分配）。
- **实现落点**：`l-hir`（`box_elem_ok` 重写；`Callee::BoxTake`；`box_take`/`Box::new` resolve；BoxNew 诊断文案；BoxTake 类型检查；`place_mutability` 非 Copy 写回拒；Field Box 臂）；`l-mir`（`Rvalue::BoxTake{value,elem,ty}`；lower：BoxNew move 标记/BoxTake/Field Box/`*b` 非 Copy 拒；print；verify rvalue_ty/used_locals/alloc_usage；dce mark/read + is_pure false；borrow collect_operands/collect_refs + BoxTake 按写检查；move_check BoxNew/BoxTake；codegen emit BoxTake、drop helper Box 递归元素、collect_drop_types）；`l-types` 无改动（Box 已在 R25 加）。**无新诊断码（仍 100）**/关键字/EBNF（65）/样本；BI-29 文案扩展（`Box<T>`/`box_new`/`box_take`/`Box::new`；条数仍 29）。
- **第一刀仍不做（后续轮）**：`*b = …`/`box_set` 对非 Copy 元素的写回（先析构旧值）；`Box<dyn Trait>`；Box 的模式解构/`match`；`Box<&T>`/`Box<*T>`/函数指针/切片（生命周期/别名）；对齐 >16；`Box` 的 `as` 转型；`Box` 在 `const`/`static` 初值；`HashMap`/完整 std/async/事件循环/TLS/threads/core·alloc·std crate；`Box` 字段的非 Copy 字段借用读便利（可 `box_take` 整体或 `&*b` 借用）。

## 3. 测试

- `crates/lanc/tests/box_heap.rs` **5 项**（1.61s）：
  - （R25 保持）`box_allocates_reads_writes_moves_and_drops`（正向 12 组）、`box_move_borrow_and_write_rules`（负例；移除「字段自动解引用」负例——R26 已支持）、`box_element_restrictions_are_diagnostics`（改为 8 例：`Box<&i64>`/`Box<*const i64>`/`Box<fn>`/`Box<Vec<&i64>>`/`Box<Cap<u32>>`/`Box<Shared<i64>>`/`Box<CriticalSection>`/`Box<Mmio<i64>>` → `E-UNSUPPORTED`+needle）。
  - （R26 新）`box_owned_elements_move_take_and_drop`（`BOX_OWNED_SRC`、`--check`+`--run` 0；9 组）：`Box<String>` + `box_take` + `string_eq_str`；`Box<Vec<i64>>` move→take→`vec_len`；`Box<Box<i64>>` take 外层→解引用、另一例隐式 drop；`Box<Holder>` move→take→字段、另一例隐式 drop；`Box<Pair>` 字段自动解引用读 + 写（`mp.a=9; mp.b=10`）；`Box::new(42i64)` 别名；String move 进 Box 后隐式 drop（不双 free）；`&*b` 借用读（`r as &str`）后 take；`Box<String>` 作用域末隐式 drop。
  - （R26 新）`box_owned_element_rules`（14 负例）：`*b` 移出 String/Holder → `E-UNSUPPORTED`；`*b =` 非 Copy → `E-ASSIGN-IMMUTABLE`；`b.s` 读/写非 Copy 字段 → `E-UNSUPPORTED`；`p.zzz` → `E-FIELD-UNKNOWN`；`box_take(i64)` → `E-TYPE-MISMATCH`；`box_take()` → `E-CALL-ARITY`；`let r=&*b; box_take(b)` → `E-BORROW-CONFLICT`（`正被 &b.* 借用`）；`box_take(b); box_take(b)` / `let c=b; box_take(b)` / `let s=...; box_new(s); box_new(s)` → `E-USE-AFTER-MOVE`；`Box<String> = box_new(1i64)` → `E-TYPE-MISMATCH`；`#[no_alloc] fn f(b: Box<i64>) { box_take(b) }` → `E-UNSUPPORTED`「不能用分配器」。
- 定向：`box_heap` **5/5**（1.61s）；`l-types` 不变（50）。
- 测试总数：1438 → **1440**（`box_heap` +2；`l-types` 不变）。
- **precheck**（2026-12-19 18:34–18:38，215.2s）：`l-frontend` **66**、`l-types` **50**、`l-hir`+`l-borrow` **143**、`clippy` **0**；`checks` 364 + `nll` 2 + `nll_driver` 3 + `borrow_soundness` 42 + `box_heap` **5** + 18 系 57 = **473 passed / 0 failed / 1 ignored**；合计 **732 passed / 1 ignored**（53 result 行）。
- **官方本地全量门**（2026-12-19 18:39–18:47；main `5515ee9`（修复 AI 291：DAP next-at-call + pause 边界测试；`crates/lanc/src/dap.rs` + `tests/dap.rs`；dap 53→57）+ R26 改动；默认 target、串行、无并发全量门）：**exit 0 / 1444 passed / 0 failed / 6 ignored / 114 result 行 / 494.7s / `QUALITY GATE PASSED`**；`cargo fmt --check` 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 + H1 fuzz 1（1.81s）；**门后孤儿 0**（候选进程仅 DSH 自身；未杀任何测试进程；探针临时目录 `man_r26_probe` 已清理）。
  - **并发/窗口如实记录**：门启动于 `5515ee9` + R26，**门期间无其他提交**（`git log 5515ee9..HEAD` 在门末为空）；**代码/测试树与门树完全一致**；**1444 = 1440（R25 1438 + `box_heap` +2）+ 修复 AI 291 `dap` +4**。
- **CI**：R11–R25、280–291 success（**R25 `969ccc9` ci `50476506487` / release `50476524898` 均 success**；290 `a3ed0f0`/290b `2bdfb9b`(release cancelled)/290c `75597f4`/290 收尾 `4f36bfb` ci success；**291 `5515ee9` ci `50476952304` success / release `50476952301` in_progress**）；**R26 推送后触发**（HEAD 为本轮状态提交；写稿时 pending；R27 核对回填）。
- **孤儿清理/提交**：**门后孤儿 0**（候选进程仅 DSH 自身；未杀任何测试进程；探针目录 `man_r26_probe` 已清）；提交 **`17c3ffb`**（feature/tests/evidence：`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 改动 + `tests/box_heap.rs` + 本证据 + 手册 + P-42；15 文件 +570/−83；在 `5515ee9` 之上）；状态提交（03/13/17/18/21/22/三环/交接/台账/HANDOFF/manifest + hash 回填）见 `git log`。

## 4. GL-11c / GAP-30 现状与下一步

- R25 `Box<T>` 第一刀 + R26 收尾后：`Box` 可装标量/纯数据/`String`/`Vec`/`Box`/含堆聚合；`box_new`（copy 或 move 进堆）/`Box::new`/`*b` 读写（Copy/纯数据）/`&*b`/`&mut *b`/`box_take`/`b.field`（Copy 字段）/显式与隐式析构（元素 drop glue + 外壳 free）/struct 字段·数组·参数·返回；`#[no_alloc]`/ISR 计分配。
- **仍缺（GAP-30 🟡）**：`box_set`/`*b =` 非 Copy 写回（先析构旧值）；`Box<dyn Trait>`；Box 模式解构；`Box<&T>`（生命周期）；`HashMap<K,V>`；完整 std 系统子集（`Rc`/`Arc`/`Cell`/`RefCell`/`MaybeUninit` 等按需）；async/事件循环；TLS/threads；`core`/`alloc`/`std` 独立 crate；对齐 >16 分配。
- **R27 候选**：**HashMap 评估/第一刀**（需泛型/哈希/分配器；先看 GL-04b 用户泛型现状，可能先做内置 `HashMap<K,V>` 子集：i64/String 键 + `vec`-式内建）；或 **Box 剩余**（`box_set`/`*b=` 非 Copy、`Box<dyn Trait>`、模式解构）；或 **GL-11a 剩余**（字符串静态初值/长度位置/位域 OQ-U-05/const 泛型 OQ-U-06）；或 **GAP-07**（Cap 撤销/派生/UserPtr → OQ + 最小可验证）、**GAP-25**。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-28/29/30 均 🟡。
- 文档：本文件、03/18（BI-29 文案）、13 章、17 GL-11c、22 GAP-30、三环 GL-11c、手册 Box 说明、21 §276、`KNOWN_PITFALLS` P-42、台账、HANDOFF、manifest、交接。
