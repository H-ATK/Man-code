# GAP-03/GL-11c：**`Box` 自动解引用方法调用**——`b.m()`（`b: Box<T>`/`Box<Box<T>>`）、`(&b).m()`、`(&mut b).m()` 按最内层 `T` 解析并与显式 `(*b).m()`/`(**b).m()` 同形（MIR `ref b.*`/`copy b.*`）；`Box` 上按值 `self` 的 owned 值 `b.take()` 搬进 callee、调用方只 `free` 外壳；`place_mutability` 支持 `Box` 链递归（`(**b).bump()`/`b.bump()` 需 `let mut b`）；旧 `E-METHOD-NOT-FOUND` → 现 `--check`/`--run` 通过；`method_receiver.rs` 4→6；测试 1743→1745；H3 仍过

> 台账：**B3** `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` R21；起点 HEAD `ed5a6484`（含 Lead 的 D93– 文档提交；代码基线 = B3-R20 `140506b9` + 文档收口 `9fdc3295`）。
> 性质：**GAP-03（P0 借用/所有权）+ GL-11c（`Box` 系统服务 std）**——R13 修方法接收者调整（`&mut T` 上调 `&self` 重借用 `&*r`、`r.byval()` 取 `*r`）、R20 修按值 `self` 在 owned 值上的 move 语义后，**`Box<T>` 上的方法调用整体未做**（`b.len2()`/`b.bump()`/`b.take()` 一律 `E-METHOD-NOT-FOUND: 类型 Box<S> 没有方法 ...`），而字段访问 `b.x`/`b.s`（move）、显式 `(*b).len2()`/`(*b).bump()`/`(*b).take()`、`Box<Box<S>>` 的 `(**b).len2()`/`(**b).take()` 已可用；`(**b).bump()`（嵌套 `Box` 上 `&mut self`）因 `place_mutability` 只认「`*b` 的 `b` 是 `let mut` 局部」而误报「要求接收者可写（`let mut`）」。本轮补齐：
> - **check.rs 方法查找**（`HirExprKind::MethodCall`）：先按接收者类型精确找；找不到 → **一层 `Ref`**（R13 语义不变）→ **再剥任意层 `Box`** 找最内层 `T`；`dispatch_ty` 记为 `T`（可用方法提示也按 `T` 列）。`Ref` 仍只剥一层 → 嵌套 `&mut &mut T` 仍 `E-METHOD-NOT-FOUND`（R13 边界保持）。
> - **check.rs `place_mutability`**：`TyData::Box` 臂对「非 `Local` 基」递归 `place_mutability(inner)`（旧：`Err(No("Box 元素写只支持 `*b = …`"))`）→ `(**b)`（`let mut b`）、`(*r)`/`(**r)`（`r: &mut Box<…>`）按内部地点可写判定；`(*b)`/`*b = …` 语义不变（`Local` 分支保留：`let mut b` 必需）。
> - **lower.rs 方法调用 Static 分支**（R13+R20 块重构为统一解引用链）：`already`（接收者类型 == 目标接收者参数类型）保留；否则从 `recv.ty` 构造「**一层 `Ref` + 任意层 `Box`**」解引用链到 `self_ty`（`recv_ty` 解掉一层 `&`/`&mut`）：
>   - 链空（如 owned `s.get()`）→ 照旧 `try_place` 后取 `&`（或 Value 时 `lower_operand`）；
>   - `Ref`/`RefMut`：地点按链逐层 `Projection::Deref` 后 `Rvalue::Ref { place, mutable, ty: recv_ty }`（`&*r`/`&*b`/`&mut **b`，MIR `ref _N.*`/`ref _N.*.*`）；
>   - `Value`：`Operand::Copy(place)`（解引用后取值）。**链含 `Box` 且无 `Ref` 且 `self_ty` `needs_drop`** → 按地点路径 `mark_operand_moved`（等价 `(*b).take()`/R20）：内容整体搬进 callee（callee owned `self` 函数末 `drop(_0)` 一次）；调用方 Box 释放走 B2-R10 守卫（`*` 子树 moved → 只 `free` 外壳、不 drop 内容；嵌套 `Box<Box<S>>` 同理逐层 `free` 外壳）。
>   - 链含 `Ref`（`r.take()`，`r: &mut Box<S>`/`&Box<S>`）或纯 `Ref`（`r.byval()`）→ **不标** → move_check 报 `E-MOVE-OUT-OF-REF`（R13 边界）；Copy 值（`Box<C>.get()`）不标、按值拷贝。
>   - `already` + `Value` + owned（`s.take()`/`(*b).take()`）仍走 R20 标 moved（不变）。
> - 未改：move_check（`derefs_borrowed_place` 已把 `Box` 解引用视作自有、`&`/`&mut`/裸指针解引用视作借用）；borrow（对 `ref b.*` 的借用按 `b.*` 路径查冲突）；codegen（`Projection::Deref` 在 Box 上=load 指针；`Ref` 取地址）；诊断码（**仍 102**）；`find_method`/`HirImplMethod`。

## 1. 修复前探针（R20 后二进制，`--check`/`--run`）

| 探针 | 修复前 | **B3-R21 后** |
|---|---|---|
| `b.len2()`（`b: Box<S>`，`&self`） | `E-METHOD-NOT-FOUND` | 0 / exit 2（len） |
| `b.bump()`（`let mut b`，`&mut self`） | `E-METHOD-NOT-FOUND` | 0 / exit 3 |
| `b.bump()`（`let b` 非 mut） | `E-METHOD-NOT-FOUND` | `E-TYPE-MISMATCH`「要求接收者可写（`let mut`）」（同显式 `(*b).bump()`） |
| `b.take()`（owned 按值 self） | `E-METHOD-NOT-FOUND` | 0 / exit 2（内容搬出，无双 free） |
| `Box<Box<S>>.len2()` / `.bump()` / `.take()` | `E-METHOD-NOT-FOUND` | 0 / exit 2 / 3 / 2 |
| `(&b).len2()`、`(&mut b).bump()` | `E-METHOD-NOT-FOUND` | 0 / exit 2 / 3 |
| `r.take()`（`r: &mut Box<S>`） | `E-METHOD-NOT-FOUND` | `E-MOVE-OUT-OF-REF`（拒绝搬出引用里的内容） |
| `(&b).bump()`（共享引用） | `E-METHOD-NOT-FOUND` | `E-TYPE-MISMATCH`「不能通过 `&T` 调用 `&mut self` 方法」 |
| `Box<C>.get()`（Copy 按值 self） | `E-METHOD-NOT-FOUND` | 0 / exit 5 |
| `b.show()`（trait impl 方法经 Box） | `E-METHOD-NOT-FOUND` | 0 / exit 2 |
| `(**b).bump()`（显式，`let mut b`） | `E-TYPE-MISMATCH`「要求接收者可写」 | 0 / exit 3（`place_mutability` 递归修复） |
| `vec_push(*bb, ..)`（`bb: Box<Box<Vec<i64>>>`，`let mut bb`） | `E-TYPE-MISMATCH`「要求第一参可变地点」（R4 边界：多层 Box 只读 `**bb`） | 0 / exit 0（`place_mutability` 递归放开；`vec_len(*bb)==2`/`**bb` 和=15） |
| `hashmap_insert(*mm, ..)`（`mm: Box<Box<HashMap<i64,i64>>>`，`let mut mm`） | `E-TYPE-MISMATCH` | 0 / exit 0（`hashmap_len(*mm)==1`/`get(*mm,5)==6`） |
| `vec_push(*bb, ..)`（`let bb` 非 mut） | `E-TYPE-MISMATCH` | `E-TYPE-MISMATCH`「要求第一参可变地点」（不变） |
| `(**b).len2()`/`(**b).take()`（显式） | 0 / exit 2 | 不变 |
| 嵌套 `&mut &mut C` 调 `get()` | `E-METHOD-NOT-FOUND` | 不变（R13 边界） |
| `let r=&b; b.bump()` | （无方法） | `E-BORROW-CONFLICT`（「`&b` 与 `&mut b.*` 冲突」） |
| `let b: Box<S>; b.len2()` | （无方法） | `E-UNINIT-USE`（「不能调用未初始化的局部 `b` 的方法」） |
| `b.take(); b.len2()` | （无方法） | `E-USE-AFTER-MOVE`（`b` 已 move/drop） |
| `(**b) = S(..)` / `(*b) = box_new(..)` / `(*r) = box_new(..)` | `E-TYPE-MISMATCH`（嵌套）/ 0（单层） | 0 / exit 2（`place_mutability` 递归放开；MIR/运行正常） |

## 2. 测试（`crates/lanc/tests/method_receiver.rs` 4→**6**；测试 1743→**1745**；bins 129）

- 新 `box_receiver_method_calls`（正例；`--check` 0 + `--run` 真跑 exit 0 + `--emit-mir`）：`Box<S>` 的 `len2`/`show`（trait impl）/`bump`/`take`；`Box<Box<S>>` 的 `len2`/`bump`/`take`；`&Box<S>.len2()`；`&mut Box<S>.bump`；`Box<C>.get()`（Copy 按值 self）；MIR 断言 `= ref _N.*`（解引用后重借用）与 `.*.*`（Box 链两层解引用）。
- 新 `box_receiver_method_boundaries`（负例 8 连）：① 非 mut `b.bump()` → `E-TYPE-MISMATCH`「要求接收者可写（`let mut`）」；② `&Box<S>` 调 `&mut self` → `E-TYPE-MISMATCH`「不能通过 `&T` 调用 `&mut self` 方法」；③ `&mut Box<S>.take()` → `E-MOVE-OUT-OF-REF`；④ 嵌套 `&mut &mut C` → `E-METHOD-NOT-FOUND`「没有方法 `get`」；⑤ `b.nope()` → `E-METHOD-NOT-FOUND`；⑥ `let r=&b; b.bump()` → `E-BORROW-CONFLICT`；⑦ 未初始化 Box → `E-UNINIT-USE`；⑧ `b.take()` 后再 `b.len2()` → `E-USE-AFTER-MOVE`。
- 既有 `by_value_self_moves_owned_receiver`/`by_value_self_move_rules`（R20）、`method_calls_reborrow_mut_ref_receivers`、`method_receiver_boundaries`（R13）**仍过**（6/6）。
- **既有测试更新（`crates/lanc/tests/box_heap.rs`，仍 7 项）**：`place_mutability` 递归使「多层 `Box<Box<Vec|HashMap>>` 写」放开（旧 R4 边界：只读 `**bb`、写拒绝）→ `boxed_container_boundaries` 的负例 `box_multi_nested_write`（`let mut bb; vec_push(*bb, ..)`）改为 `box_multi_nested_write_immut`（**非 mut** 仍拒绝 → `E-TYPE-MISMATCH`）；正例 `boxed_containers_auto_deref_and_inference` 增加嵌套写：`vec_push(*bbw, 7/8)` + `vec_len(*bbw)==2`/`vec_len(**bbw)==2`/`for x in **bbw` 和 15；`hashmap_insert(*mm, 5, 6)` + `hashmap_len(*mm)==1`/`hashmap_get(*mm, 5)==6`；doc 注释同步（R4 边界 → R21 起放开，需 `let mut`）。
- 回归：crates 6 个 + lanc 29 定向（71 行/**1104** passed/0 failed/1 ignored）；`evidence-counts -Update` bins 129/tests 1749/ignored 6/cargo-passed 1743/门预期 1745=manifest ✓。

## 3. 正确性（与显式 `(*b)`/`(**b)` 同形；R13/R20 边界保持）

- **同形性**：`b.len2()` 的 MIR 与 `(*b).len2()` 一致（`ref b.*` 传 `&S`）；`b.bump()` 与 `(*b).bump()` 一致（`ref b.*` mutable）；`b.take()` 与 `(*b).take()` 一致（`copy b.*` + 调用方标 moved；callee `drop(_0)`；Box 释放守卫跳过内容 drop、只 `free` 外壳）；`Box<Box<S>>` 与 `(**b)` 一致（`ref b.*.*`/`copy b.*.*`；嵌套释放：`*` 与 `*.*` 子树 moved → 逐层 `free` 外壳）。
- **所有权/析构**：`b.take()`：S 由 callee drop 一次；Box 外壳由调用方 `free`（不 drop 内容）——总计 S 析构一次、两份分配（外层 Box + 内层 S 堆）各 free 一次；嵌套同理（外/内 Box 外壳各 free 一次）。`--run` 真跑无崩（双 free 会 abort）。
- **借用**：`&self`/`&mut self` 经 Box 生成 `ref b.*`（borrow 按 `b.*` 路径登记）→ `let r=&b; b.bump()` 冲突报 `&b` 与 `&mut b.*`；`b.len2()` 与 `&mut b` 冲突同理。`&T`/`&mut T` 语义不因 Box 改变。
- **move_check**：`derefs_borrowed_place` 对 `Box` 解引用按自有（R18 既有）；`r.take()`（`&mut Box<S>`）链含 Ref → 不标 moved → 报 `E-MOVE-OUT-OF-REF`；`b.take()` 标 moved → 之后 `b.len2()` `E-USE-AFTER-MOVE`；`b` 未初始化 → `E-UNINIT-USE`（`try_place` 既有检查）。
- **check**：方法查找失败消息仍在未找到时用 `recv_ty`（`b.nope()` → 「类型 `Box<S>` 没有方法 `nope`」；提示按 `Box<S>` 列）——行为不变；`Ref` 单层限制保持（嵌套 `&mut &mut` 不解析）；`&Box<S>` 调 `&mut self` 仍 `E-TYPE-MISMATCH`。
- **place_mutability 递归**：只对 `TyData::Box` 且基非 `Local` 时递归内部地点；`Local` 分支语义（`let mut` 必需）不变；`(*b) = …`/`*b = …` 旧行为不变；`(**b) = …`/`(*r) = …` 新放开——MIR 生成对应解引用地点赋值（`--run` exit 0）；`(*b).bump()` 非 mut 仍报「要求接收者可写」（既有测试边界）。
- **嵌套 `Box` 容器写放开（`place_mutability` 递归的连带效果；旧 R4 边界更新）**：`vec_push(*bb, ..)`/`hashmap_insert(*mm, ..)`（`bb/mm: Box<Box<…>>`，`let mut`）与 `(**b) = …` 同路——`box_deref_receiver` 先把 `*bb`（`Box<Vec>`）包成 `**bb`，`place_mutability(**bb)` 现递归到 `bb` 的 `let mut` → 允许；lowering 已有 Box 链解引用地点写（`vec_push` 等内建收 `**bb` 地点）；`--run` 验证：push 7/8 后 `vec_len(*bb)==2`、`**bb` 遍历和 15；`hashmap_insert(*mm,5,6)` 后 `len==1`/`get==6`；`let bb` 非 mut 仍 `E-TYPE-MISMATCH`（`mut` 门槛保留）。这是**能力放开**而非收紧：R4 时因 `place_mutability` 只认 `*b` 的 `Local` 而拒绝多层写；现在与「多层读 `**bb`」「多层 `&mut self`（`(**b).bump()`）」一致。

## 4. 测试 / 门 / 提交（回填）
- 测试数：1743 → **1745**；`method_receiver.rs` 4→6；诊断码 **102**；内建名 **32 行**；文法 69/95/17；bins 129。
- H3（B3-R21 后）：10k-fn 1.52s/146.6MB；10k-fields 0.29s/8.5MB；100k-lines 2.19s/252.9MB；200-deep 0.28s exit1；many-blocks-4k 0.61s/4.7MB；H3 STRESS PASSED。
- precheck（D91 P0 轮：1 次通过）——2026-12-22 11:58:33–12:05:49（≈436.8s；开跑 HEAD `52655fa2`（= R20 代码基线 `140506b9`/`9fdc3295` + Lead D93–D102 文档提交）；`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（71 行/**1104** passed/0 failed/1 ignored：`method_receiver` **6**、`box_heap` **7**、`l-mir/verify` **26**、`l-mir/lower` **19**、`l-frontend/lexer` **23**、`cli` **65**、`move_borrow` **3**、`init_flow` **11**、`checks` 384/1 ignored、`dap` 107 等；未含 conformance 15）、clippy 0、fmt 0、evidence-counts 0（`EVIDENCE COUNTS OK`）。
- **官方门尝试 1 通过（2026-12-22 12:05:49–12:18:36，≈766.1s；exit 0 / 1745 passed / 0 failed / 6 ignored / 146 行 / `QUALITY GATE PASSED` / 门后孤儿 0）**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`method_receiver` **6**、`box_heap` **7**、`l-mir/verify` **26**、`l-mir/lower` **19**、`l-frontend/lexer` **23**、`cli` **65**、`move_borrow` **3**、`init_flow` **11**、`closure_owned_capture` 7、`const_strings` 18、`checks` 384/1 ignored、`box_heap` 7、`box_field_move` 6、`borrow_soundness` 44、`replace_swap` 4、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`miscompile_probes` 8、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**门期间 Lead 文档提交（诚实说明）**：开跑 HEAD `52655fa2`；门中（12:05–12:18）Lead 提交 `1547a38f`（D103）、`d874d96c`、`65aa3800`（规则/交接/规划整理）、`e26c9177`（HANDOFF）——**仅文档/规则/规划 + 把主线 R21 未提交文档入库**；`git diff 52655fa2..HEAD -- crates scripts Cargo.toml Cargo.lock` **为空**（代码/测试/构建输入零改动）→ 门所测代码/测试树与当前树一致；最终 HEAD `e26c9177`。**P-51**：代码/测试无变化（Lead 提交仅文档）→ 无需 P-51 重跑（门即稳定代码树）；**最终 1745 = 门 1745 + 0**（R20 1743 + `method_receiver` 4→6）。**D91 实测**：precheck 1 次通过 + 门 1 次；无失败/flake；门 766.1s（~12.8min）。
- **P-51**：代码/测试无变化（Lead 门中文档提交仅 docs/规则/规划）→ 无需 P-51 重跑；见上。
- 最终：**1745 = 门 1745 + 0**；**提交**：**`cc359043`**（`crates/l-hir/src/check.rs` 方法查找 Box 链 + `place_mutability` 递归、`crates/l-mir/src/lower.rs` 接收者解引用链、`crates/lanc/tests/method_receiver.rs` 4→6、`crates/lanc/tests/box_heap.rs` 7 内容更新、B3-R21 证据、P-130、21 §363、22 GAP-03/GAP-30、17 L8 状态行、三环 GL-11c、B3 台账、`evidence-counts.json`（tests 1749）+ 状态提交）；**门后孤儿 0**；**下一轮 B3-R22 等待用户/Lead 指示（本批 R21 后用户要求先核对设计清单/规划清单更新 D93–D103）**。

## 5. 边界（如实）与后续
- **本轮范围**：`crates/l-hir/src/check.rs`（方法查找 `Box` 链回退；`place_mutability` `Box` 臂递归）；`crates/l-mir/src/lower.rs`（方法调用 Static 分支：`Ref`+`Box` 解引用链统一；`b.take()` 标 moved）；`crates/lanc/tests/method_receiver.rs`（模块文档 + 2 测试）；其余零改动。
- **未做/边界**：`Vec<S>` 非 Copy 元素下标 `E-UNSUPPORTED`；`let s: S = *b` 整值搬出非 Copy（`E-UNSUPPORTED`；`b.take()`/`b.s` 字段搬出可用）；`&T` 调 `&mut self`、嵌套 `&mut &mut` 单层限制、`&mut`→`&` 不隐式强转、混合名方法不自动判写（R13 边界，未动）；`r.byval()` 引用上按值 owned 仍 `E-MOVE-OUT-OF-REF`；`Box` 外壳在 `b.take()` 后仍 `free`（外层分配回收；嵌套逐层）——无泄漏路径在测试内覆盖（未做 sanitizer/valgrind）；`Box<HashMap>`/`Box<Vec>` 的**内建**（非方法）仍走 `box_deref_receiver`（未动）；trait 签名 `Self`/泛型方法/`dyn Fn` 未动；FnOnce、`&mut` match/`if let` 绑定、线程/锁/SMP/litmus、泛型 move、Drop trait、`Shared` 引用 T 未动。**旧 R4 边界「多层 `Box<Box<Vec>>` 写拒绝」已由本轮放开**（`let mut` 必需；非 mut 仍拒绝）——22/17/三环 与 `box_heap.rs` 注释同步。
- 仍缺（D90 全部 1.0 必做）：GAP-03 余项（**FnOnce**、方法 auto-mutation 余项（混名/按值 self/`&mut T` 引用语义）、`*r` 引用 T/更广自别名、自定义迭代器、`&mut` match/`if let` 绑定、线程/锁/SMP/litmus、泛型 move/`Vec` 元素级 move、Drop trait、条件分支流敏感、`Shared` 引用 T）；GAP-07 余项（映射/权限/页表校验、`cap_revoke_all(domain)`、`validate`/EFAULT、故障处理、TOCTOU、页表隔离/CR3、CoW/在途 DMA、MMIO 解映射、跨包域检查、syscall 边界等；注：`user_slice_addr`/重叠检测/32 位上限已由新批 R13/R37/R38 实现，22 行「仍缺」文本陈旧待清理）；GAP-25 余项（readall 继续：parse(lex 0.12 + parser 0.10)、lower 段 0.234、resolve 0.217、verify1 0.163、moves 0.155、check 0.082；夜间 `-Hours 8`、Linux 宿主全量、多机/RSS、parser 形式等价、`entry_alloca` 全槽类）；GL-11c 余项（HashMap 其他键值/`Entry`/`for`/`try_with_capacity`、`Box<HashMap>` for/Entry、`vec_try_with_capacity`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GAP-28 余项（位域/寄存器布局 OQ-U-05、const 泛型 OQ-U-06、`const fn` 长度位置、枚举内指针/函数指针载荷、闭包/条件函数指针初值、`const fn` 内 const 指针/函数指针调用、`const` 聚合里的指针）；GL-04f/GAP-19 余项（`if let`/`while let`/`let ... else` 等）；GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-03 仍 🟡**（B3-R2/R3/R7/R8/R13/R20/R21 七刀：ref 重借用/`r.byval()`/闭包自动判写/按值 self move/Box 自动解引用方法；FnOnce/泛型 move/并发借用/Drop trait 仍在）；GAP-25、GL-11c/GAP-30、GAP-07、GAP-28、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布；诊断码 **102**；测试 **1745**；bins **129**；文法 69/95/17。
- **落点/经验**：① **方法查找与 lowering 要一起改**：check 的 `find_method` 只按接收者类型/一层 Ref 找 → `Box<T>` 上方法必 `E-METHOD-NOT-FOUND`；lowering 的接收者调整（R13/R20）只处理 `&T`/`&mut T` 一层 Ref → 必须把「一层 Ref + 任意层 Box」统一成解引用链，并保持 `Ref` 单层（`&mut &mut` 仍不解析）；② **`Box` 上按值 owned self 可支持**：与 `(*b).take()` 同形——copy `b.*` + 标 moved → B2-R10 守卫跳过内容 drop、只 `free` 外壳；**不要**直接 `Copy(b)`（会把 Box 指针当 S 值传，静默错值/双 free）；链含 `Ref` 时不要标 moved（否则绕过 `E-MOVE-OUT-OF-REF` 且误清借用根 flag）；③ `place_mutability` 的 Box 臂只认「`*b` 的 `b` 是 `let mut` 局部」→ 递归内部地点即可支持 `(**b)`/`(*r)`（并顺带修显式 `(**b).bump()`）；④ 新增测试用 `--run` 真跑（内容搬出/双 free）+ MIR `= ref _N.*`/`.*.*` + 负例 8 连（非 mut、共享引用、`&mut Box` take、嵌套 `&mut &mut`、无方法、借用冲突、未初始化、move 后）；⑤ 下轮候选：GAP-03 `FnOnce`/`&mut` match 绑定/线程模型，或 GAP-25 parse/lower，或 GL-11c `vec_try_with_capacity`/HashMap `for`。

## 6. 备注
- 同轮只动 `crates/l-hir/src/check.rs`（方法查找 Box 链 + `place_mutability` 递归）、`crates/l-mir/src/lower.rs`（接收者解引用链 + `b.take()` 标 moved）、`crates/lanc/tests/method_receiver.rs`（文档 + 2 测试）；move_check/borrow/codegen/诊断码零改动；未改 R13/R20 与 R14–R19 的优化。
