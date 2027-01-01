# Archive — 08-HIR与类型检查.md

> 来源：`设计文档/08-HIR与类型检查.md`（D508 token 瘦身；原文未改，仅移出正文）
> 备份：`Man大文件/token-slim-2027-01-01/Man语言开发/08-HIR与类型检查.md`
> 说明：以下为移出的非规范/历史/证据/实现状态内容；正文保留指针。当前口径见 19 D505/D507/D508。

---

## 归档段：原 §6–§10 及决策回写（实现落点/测试与验收/现状与差距/开放问题/交叉引用） 归档

## 6. 实现落点

### 6.1 `crates/l-hir/src/hir.rs`（数据结构；行号为本校准日快照，定位以符号名为准）

| 项 | 位置 | 说明 |
|---|---|---|
| `LocalId`/`FnId`/`ConstId` | — | `u32` newtype；`u32::MAX` 是错误占位 |
| `Hir` | — | `fns`/`consts`/`statics` |
| `HirStatic` | — | 含 `used`/`align` |
| `HirFormatPart` | — | `Lit`/`Named(LocalId)`/`Interp(HirExpr)` |
| `HirFn` | — | `attrs: Vec<String>`（名字列表）+ 派生的 bool |
| `HirParam` | — | `{name, ty, local}` |
| `HirConst` | — | `{name, ty, value, internal}` |
| `HirBlock` | — | `{stmts, tail}` |
| `HirStmt` | — | 本章细列 **10 个变体 + `Error`**；源码已新增 `AssignOp`/`For`/`ForEach`/`Unchecked` |
| `HirExpr` | — | `{kind, ty: Option<TyId>, span}` |
| `HirExprKind` | — | 本章细列 **22 个变体 + `Error`**；源码已新增 `MethodCall`/`FnRef`/`Closure`/`Try`/`PreludeVariant`/`SliceFromArray` 等 |
| `Callee` | — | 本章 4 个 + 内建族（`Atomic`/`Alloc`/`Drop`/`Fence`/`Format`/`Print`/`Volatile` 等） |
| `HirArm`/`HirArmPat` | — | `Wild`/`Variant{enum_ty,index,bindings}` |
| `LibraryIndex` trait / `MansLibraries` / `NoLibraries` / `FakeLibraries` | — | 库索引接口与实现（07 章） |

### 6.2 `crates/l-hir/src/check.rs`（类型检查；行号为本校准日快照）

| 项 | 位置 | 说明 |
|---|---|---|
| `check(hir, types)` | — | 先收函数签名，再检查函数体与常量 |
| `Checker` 状态 | — | `locals`/`muts`/`fn_sigs`/`current_ret`/`unsafe_depth`/`in_user_domain` |
| `check_fn` | — | 参数登记 → body → 缺 return 检查 |
| `check_block` | — | 语句 + 块尾 infer（**不检查块尾是否被丢弃**，§5.5） |
| `check_stmt` | — | `Let`/`Assign`/`Semi`/`Unsafe`/`If`/`While`/`Loop`/`Return`/`Break`/`Continue` |
| `infer` | — | 包装层：保证写回 `expr.ty` |
| `infer_inner` | — | 本章表列的 **22 个** `HirExprKind` 分支（源码更多） |
| `binary` | — | 5 组二元规则 |
| `cast_allowed` | — | P0-20：`as` 白名单 → `E-CAST-INVALID` |
| `forbid_cap_copy` | — | `E-CAP-COPY`：`let`/赋值/返回/闭包捕获 |
| `drop(v)` 内建检查 | — | `E-DROP-COPY`/`E-DROP-REF`/`E-DROP-CAP` |
| `expect`/`mismatch` | — | `!` 可当任何类型（`Never` 短路） |
| `variant_payload` | — | 变体 payload 字段类型 |
| `type_name` | — | 诊断用类型打印（`TyData` 全覆盖） |
| `check_literal_range` | — | 落位范围 + 两种 help |
| `default_int` | — | `i32` |
| `scalar_from_suffix` | — | 14 个后缀（未知 → `i64` ⚠️） |
| `float_from_suffix` | — | `f32`/其余 `f64` |
| `place_mutability` | — | 三值：`Yes`/`No(reason)`/`NotAPlace` |
| `block_returns` | — | 只看顶层 `return` + while/loop/unsafe 递归 |

> **move/借用检查不在本 crate**：`E-USE-AFTER-MOVE`/`E-DOUBLE-DROP` 在 `crates/l-borrow/src/move_check.rs`
> （MIR 之后、codegen 之前，见 09/10 章）；隐式 Drop 的 MIR `Statement::Drop` 由 `l-mir` 生成。

**`Checker` 的状态表（读源码前先看这张）**：

| 字段 | 类型 | 作用域 | 说明 |
|---|---|---|---|
| `types` | `&mut TypeTable` | 全局 | 造复合 `TyId`（intern） |
| `diags` | `Vec<Diagnostic>` | 全局 | 错误 |
| `locals` | `HashMap<LocalId, TyId>` | **每函数清空** | 局部/参数/模式绑定类型 |
| `muts` | `HashMap<LocalId, bool>` | 每函数清空 | 是否 `let mut` |
| `fn_sigs` | `Vec<(Vec<TyId>, TyId)>` | 全局 | 所有函数签名（按 `FnId` 索引） |
| `fn_rets` | `Vec<TyId>` | 全局 | 返回类型表（与 `fn_sigs` 平行；⚠️ 冗余） |
| `current_ret` | `TyId` | 每函数 | 当前返回类型 |
| `unsafe_depth` | `u32` | 每函数 | 只影响域检查 |
| `in_user_domain` | `bool` | 每函数 | `#[domain(user)]` |

> ⚠️ `fn_rets` 与 `fn_sigs` 信息重复（`fn_sigs[i].1 == fn_rets[i]`），且 `fn_rets` 似乎没有读者。
> 属可清理项（OQ-36）。

### 6.3 调用链（一次 `lanc` 里 HIR 相关的全部步骤）

```text
main.rs
  parse(&src)                        -> Program
  load_libraries(...)                -> .mans items + MansLibraries 索引（07 章）
  resolve_with_libs(...)             -> ResolveResult{hir,types,diags,warnings}（07 章）
  check(&mut hir.hir, &mut hir.types)-> Vec<Diagnostic>          ← 本章
  lower_with(&hir.hir, &mut hir.types, debug) -> Mir             （09 章）
  verify(mir) / borrow check / move check / dce / verify(mir)
  emit_module_opts(...)              -> LLVM IR                  （12 章）
```

**本章的缺口（以 22 章为准）**：GAP-04/08（未初始化/部分 move/块尾与规范一致性；原 GAP-01 的安全子集 5 类已关闭）、
GAP-04（未初始化/部分 move）、GAP-05（const/泛型/trait 规则）、GAP-06（Drop 全语义）。

**HIR 的读者清单**（加字段时要同步的地方）：

| 读者 | 读了什么 | 文件 |
|---|---|---|
| `l-mir::lower` | 几乎全部（`ty`/`kind`/`attrs`/`statics`） | `crates/l-mir/src/lower.rs` |
| `lanc::audit` | `HirStmt::Unsafe` 计数 + `attrs` 里的 `unsafe` | `crates/lanc/src/audit.rs` |
| `lanc::lsp` | 诊断（不读 HIR 结构，只用 spans） | `crates/lanc/src/lsp.rs` |
| 测试 | 结构断言（`HirStmt`/`HirExprKind` 匹配） | `crates/l-hir/tests/*` |

---

## 7. 测试与验收

### 7.1 `crates/l-hir/tests/type_check.rs`

| 测试 | 锁住什么 |
|---|---|
| `integer_literal_lands_on_the_declared_type` | 落位 |
| `literal_out_of_range_is_rejected` | `E-LIT-RANGE` |
| `literal_without_context_defaults_to_i32` | 默认 `i32` |
| `arithmetic_requires_same_type` / `arithmetic_result_type` | 二元类型 |
| `comparison_yields_bool` | 比较 → `bool` |
| `condition_must_be_bool` | `if`/`while` 条件 |
| `logical_ops_require_bool` | 历史测试名；`&&` / `\|\|` 已接通（P0-11，`binary::And/Or` 可达） |
| `address_of_yields_reference` / `deref_yields_the_pointee` / `deref_of_non_pointer_is_rejected` | 引用/解引用 |
| `call_checks_arity` / `call_checks_argument_types` | 调用 |
| `return_type_is_checked` / `missing_return_is_reported` / `never_function_needs_no_return` | 返回 |
| `unused_call_result_is_reported` | `E-UNUSED-RESULT` |
| `cast_changes_the_type` | `as` |
| `every_expression_has_a_type_when_check_succeeds` | **不变量 1** |
| `library_slice_typechecks` | 垂直切片 |

### 7.2 `crates/l-hir/tests/assign.rs`（10 条）

| 测试 | 锁住什么 |
|---|---|
| `assign_to_mut_local` / `assign_to_immutable_local_is_rejected` | `let mut` |
| `assign_checks_type` / `right_hand_literal_lands_on_left_type` | 赋值类型 |
| `assign_through_mut_pointer` / `assign_through_const_pointer_is_rejected` | `*mut`/`*const` |
| `assign_to_struct_field_through_pointer` | `(*p).f = v`（P0-03 回归） |
| `assign_to_field_of_immutable_value_is_rejected` / `assign_to_field_of_mut_local` | 字段继承可变性 |
| `assigning_to_a_call_is_not_a_place` | `E-NOT-A-PLACE` |
| `mmio_write_sequence_typechecks` | MMIO 写法端到端 |

### 7.3 `crates/l-hir/tests/fields.rs` / `structs.rs` / `enums.rs`

| 测试 | 锁住什么 |
|---|---|
| `struct_construction_typechecks` / `..._checks_arity` / `..._checks_field_types` | 构造 |
| `field_access_yields_field_type` / `unknown_field_lists_available_fields` | 字段访问 |
| `field_through_pointer_needs_explicit_deref` / `deref_then_field_works` | 无隐式解引用 |
| `field_on_non_struct_is_rejected` / `nested_field_access` / `mmio_style_struct_works` | 边界 |
| `struct_declaration_becomes_a_type` / `struct_can_be_used_as_parameter_type` / `..._as_return_type` | 名义类型 |
| `struct_layout_is_available` / `fields_have_offsets` / `nested_struct_field` | 布局可查 |
| `unknown_type_is_reported` / `duplicate_struct_is_reported` | 诊断 |
| `enum_declaration_becomes_a_type` / `enum_can_be_used_as_parameter_and_return_type` | enum 类型 |
| `enum_layout_is_computed` / `enum_with_wide_payload_aligns_up` / `enum_as_struct_field` | enum 布局 |
| `duplicate_enum_is_reported` / `enum_and_struct_share_the_type_namespace` / `unknown_enum_payload_type_is_reported` | 诊断 |

### 7.4 `crates/l-hir/tests/match_expr.rs`（16 条）

| 测试 | 锁住什么 |
|---|---|
| `unit_variant_expression` / `payload_variant_construction` | 变体构造 |
| `payload_variant_checks_field_type` / `payload_variant_checks_arity` / `unit_variant_used_with_parens_is_rejected` | 构造检查 |
| `unknown_variant_lists_available` | `E-VARIANT-UNKNOWN` |
| `match_covers_all_variants` / `match_with_wildcard_is_exhaustive` / `missing_variant_is_reported` | 穷尽性 |
| `binding_has_the_payload_type` / `binding_type_is_checked_in_body` / `wildcard_binding_in_pattern` | 绑定 |
| `arm_types_must_agree` / `matching_a_non_enum_is_rejected` / `binding_arity_must_match_payload` | 分支规则 |
| `error_handling_style_works` | 端到端风格（`describe(Error) u32`） |

### 7.5 `crates/l-hir/tests/capability.rs` / `domain.rs` / `visibility.rs`

见 07 章 §7.2（`#[internal]`/`#[override]`/属性契约）与本表：

| 测试 | 锁住什么 |
|---|---|
| `cap_type_is_recognized` / `cap_is_not_copy` / `constructing_a_cap_is_rejected` / `cap_forge_help_explains_where_they_come_from` / `cap_works_in_signature_end_to_end` | `Cap` |
| `other_generics_are_rejected_for_now` | `Vec<T>` 之类不可解析 |
| `kernel_domain_may_deref_raw_pointers` / `kernel_domain_may_use_asm` | kernel 域 |
| `user_domain_cannot_deref_raw_pointers` / `user_domain_cannot_use_asm` / `user_domain_may_use_references` | user 域 |
| `kernel_attribute_is_explicit_and_allowed` / `user_domain_violation_explains_alternatives` | 域属性 |

### 7.6 CLI 级（`crates/lanc/tests/checks.rs`，节选）

| 测试 | 锁住什么 |
|---|---|
| 浮点字面量/运算/转换一组 | `f64` 默认、`f32` 后缀、四则、比较、`as` 双向 |
| `float_to_int_nan_traps_instead_of_being_ub` | **QEMU 实跑**：NaN → panic（`IP`） |
| 未使用变量 4 条 | `unused_local_is_warned_but_not_fatal`（警告且退出码 0）、`underscore_pattern_suppresses_the_unused_warning`、`unused_parameter_is_warned`、`underscore_parameter_is_exempt`（**「只写不读」已实现但没有专门测试**，见 T-08-11） |
| `mans_library_is_visible_without_import` | `.mans` 裸名字调用（QEMU `C`） |
| `float_to_signed_integer_uses_fptosi` / `negative_float_casts_to_signed_integer` | P0-19：浮点→有符号整数用 `fptosi` |
| P0-20 组（`cast_allowed` 负例） | 非法 `as` 格 → `E-CAST-INVALID`（`struct as`/`Cap as`/`() as i8` 等） |
| `cap_copy_let/assign/return` 等 | `Cap` 复制 → `E-CAP-COPY`（P0-21 已修） |
| `crates/lanc/tests/drop_frontend.rs`（9 条） | `drop(v)`/`E-DROP-COPY`/`E-DROP-REF`/`E-USE-AFTER-MOVE`/`E-DOUBLE-DROP`/move 后可用新局部 |
| `l-borrow/src/move_check.rs` 单元测试 | move 状态机（`use_after_move`/`double_drop` 构造函数） |
| MIR DCE / 借用 / 域 / 属性一组 | 见 09/10 章 |

### 7.7 应当补的测试（⬜）

| # | 测试 | 期望 | 优先级/状态 |
|---|---|---|---|
| T-08-1 | `const_is_usable_in_expression` | `const N: i64 = 1` + `let a = N` / `N + 1` 通过（`+` 需 panic handler）；**2026-12-19 GL-11a 首刀 + R1 + R2 + R3 已落地**（常量读 `tests/const_static.rs`；整数/bool/char 常量运算 `tests/const_eval_ops.rs`；浮点常量运算/`as` 转换 `tests/const_eval_float_cast.rs`；数组长度/重复次数 `tests/const_array_len.rs`；长度表达式 `tests/const_len_expr.rs`；嵌套聚合读 `tests/const_nested_read.rs`；枚举常量/静态 `tests/const_enum.rs`；编译期断言 `tests/const_assert.rs`；布局内建 `tests/layout_builtins.rs`；布局内建进数组长度/前向引用/寄存器布局 `tests/layout_in_len.rs`；内建泛型/枚举载荷/重复/const 前向 `tests/layout_generic_len.rs`）；比较·逻辑常量求值仍缺 | P0（22 章 GAP-05，🟡 部分） |
| T-08-2 | `array_len_accepts_const` | `[u8; N]`（`N` 是 const） | P1 |
| T-08-3 | `return_inside_if_is_recognized` | `fn f(c: bool) i64 { if c { return 1 } return 2 }` 不报 `E-MISSING-RETURN` | P1 |
| T-08-4 | `library_call_has_a_type` | `use` 导入的函数调用有返回类型（`Callee::Lib` 路径现在 `None`） | P1 |
| T-08-5 | `unary_neg_on_bool_is_rejected` | `-true` 必须报错（现在 `None` 不报） | P1 |
| T-08-6 | `match_unreachable_arm_warns` | `_` 之后的分支 → 警告 | P2 |
| T-08-7 | `interrupt_bad_arg_is_rejected` | `#[interrupt(foo)]` 报错（现在静默忽略） | P2 |
| T-08-8 | `domain_bad_value_is_rejected` | `#[domain(foo)]` 报错 | P2 |
| T-08-9 | `format_misuse_has_type_check` | `Format` 当参数/返回值时的诊断 | P2（依赖 L8） |
| T-08-10 | `const_fuel_limit` | 常量求值死循环必须终止 | 🟡 **R11/R12**：`const fn` 调用预算 fuel=1024 + 嵌套≤32 + **循环迭代 fuel=4096**（`while`/`for`/`loop` 每轮扣 1；用尽显式报错）；递归显式拒绝；`for-each` 不支持（显式报错）；数组长度/重复次数尚未接 const fn；后续轮补长度位置与 for-each |
| T-08-11 | `write_only_binding_warns` | `let mut a = 1; a = 2` 未读 → `W-UNUSED-VARIABLE`（已实现但无测试） | P2 |
| T-08-12 | `block_tail_value_is_not_silently_dropped` | `fn f() { g() }`（`g` 有返回值）应报 `E-UNUSED-RESULT`/规则化 | P1（22 章 GAP-04/08） |
| T-08-13 | `let_without_init_is_rejected_or_tracked` | `let x: i64` 后读它必须报错或做 definite assignment | P0（22 章 GAP-04） |
| T-08-14 | `borrow_escape_is_rejected` | `fn f(a: &i64) &i64 { return a }` 报错（**`E-BORROW-ESCAPE` 已实现**，第 133 轮） | ✅ 已关闭（GAP-01 第 133 轮） |

### 7.8 验收门槛

1. `every_expression_has_a_type_when_check_succeeds` 必须对所有 **CLI 能编过的程序**成立
   （目前只对一个手写用例成立；应扩成「跑全部 fixtures」）。
2. 每个 `HirExprKind`/`HirStmt` 变体至少一条测试（`match` 穷尽 + 用例）。
3. `unsafe` 块内：类型/借用诊断**照旧**（至少一条负例）。
4. 警告通道：有错时不打警告、退出码不变、JSON 单对象（三条各有测试）。
5. 落位矩阵：每个整数类型 × `MIN`/`MAX`/越界 1（06 章 §7.3）。

---

## 8. 现状与差距

### 8.1 ✅ 已实现

| 项 | 证据 |
|---|---|
| typed HIR（名字 → id，类型 → `TyId`） | `hir.rs` 全表；`every_expression_has_a_type_when_check_succeeds` |
| 每个表达式带类型（写回机制） | `infer` 包装层（修 `(p+i)+j` 类嵌套） |
| 本章表列的 22 个 `HirExprKind` 变体类型规则（+ Error） | `infer_inner`（`match` 穷尽；源码已扩展更多变体） |
| 字面量落位 + 范围 | `integer_literal_lands_on_the_declared_type`、`literal_out_of_range_is_rejected` |
| 局部推断边界（默认 `i32`/`f64`、歧义 `E-INFER-AMBIGUOUS`） | 推断测试组 |
| 赋值可变性（`let mut`/`*mut`/字段继承） | `assign.rs` 10 条 |
| `E-NOT-A-PLACE` + `*(p+n)=v` 回归 | `assigning_to_a_call_is_not_a_place`、`assign_to_struct_field_through_pointer` |
| `static mut` 要 `unsafe` | `E-UNSAFE-REQUIRED`（resolve） |
| struct 构造/字段访问/未知字段列候选 | `fields.rs` 等 |
| enum 构造/变体/payload | `match_expr.rs` 16 条 |
| `match` 穷尽性 + 绑定类型 + 分支同型 | `missing_variant_is_reported`、`arm_types_must_agree` |
| user 域禁裸指针解引用/`asm!` | `domain.rs` 7 条 |
| `Cap` 不可构造 / `Cap` 不可复制（`E-CAP-COPY` 发射点） | `constructing_a_cap_is_rejected`、`forbid_cap_copy`、`cap_copy_let/assign/return` |
| `drop(v)` + `E-DROP-*`；move 后使用/重复 drop（`l-borrow`） | `drop_frontend.rs` 9 条、`move_check.rs` |
| 隐式 Drop 范围（函数返回 / `unsafe`/`unchecked`/`if` 词法块 / 循环体 / `match` arm 临时值逆序） | MIR `Statement::Drop` + codegen drop glue（GL-04a 第一层） |
| 属性契约（未知/未实现/参数；已实现项按 06 章 §3.3.3） | `visibility.rs` |
| `W-UNUSED-VARIABLE`（含参数、只写不读、`_` 豁免、独立通道） | CLI 6 条 + `resolve.rs` |
| `E-UNUSED-RESULT`（仅语句位置的调用） | `unused_call_result_is_reported` |

### 8.2 🟡/⬜ 差距（按优先级）

| # | 差距 | 类型 | 后果 | 修法/去向 |
|---|---|---|---|---|
| G-08-1 | `infer_inner` 仍有分支「返回 None 但不报错」（一元 `-` 非数值；`Call::Lib`；`Const`/`LibConst`） | 🟡→P1 | 后续报「缺类型/推断失败」，真实原因被吃掉 | 每个 `None` 前先 `diag`（C8-2/D35） |
| G-08-2 | `const` 读取无类型、不可降级 | 🟡 部分（2026-12-19：标量/单层聚合读 + R1 整数/bool/char 常量运算 + R2 浮点常量运算/`as` + R3/R4 数组长度/重复次数（顶层 const 名 + 任意常量表达式）+ R5 嵌套聚合读 + R6 枚举值初值/读取 + R7 编译期断言 `const _: () = assert(cond)` + R8 布局内建（`size_of::<T>()`/`align_of::<T>()`/`offset_of(T, field)`）+ R9 布局内建进数组长度/长度上下文（`[u8; size_of::<S>()]`、`const N = size_of::<S>(); [u8; N]`；前向引用可用；自引用/循环报错；寄存器布局断言）+ R10 内建泛型/枚举载荷/重复/const 前向（`Option`/`Result`/`Vec` 实例纳入 refresh；GAP-28 审计）+ R11 `const fn` 最小可用（`let`/`return`/`if`/`assert` + 嵌套/多级调用 + 读 const；非 const 调用/递归显式报错；fuel=1024、嵌套≤32；运行期仍普通函数；数组长度位置未接）+ R12 `const fn` 循环/赋值（`let mut` + 局部赋值/`+=`、`while`/`for 整数范围`/`loop`、`break`/`continue`、循环内 `assert`；循环迭代 fuel=4096；`for-each`/字段·下标赋值/递归仍显式拒绝）已落地；位域（OQ-U-05）、const 泛型（OQ-U-06）、`const fn` 长度位置/for-each/递归、字符串/非零指针/长度里的比较·逻辑求值仍缺） | `const` 声明了不能正常使用 | §5.7.3 四步；22 章 GAP-05 |
| G-08-3 | `as` 不判合法性 | ✅ 已修（P0-20） | — | `cast_allowed` + `E-CAST-INVALID`（D29 已落地） |
| G-08-4 | `HirConst` 无消费者（MIR/codegen 不读） | 🟡 部分（2026-12-19：lower 已消费标量/聚合常量与 R1/R2 常量运算/转换；R3/R4 起 const 值在 resolve 提前求值供数组长度/重复次数；R5/R6 起 const 读支持嵌套聚合/枚举；`LibConst` 仍无类型） | 常量值被丢弃 | 与 G-08-2 同一修法；22 章 GAP-05 |
| G-08-5 | `block_returns` 不递归 `If` | 🟡 | 「分支 return」写法被误拒 | 递归 `If`（含 `otherwise`；OQ-35） |
| G-08-6 | `Place` 缺「对齐/volatile」标志 | ⬜ | MMIO 语义无处表达 | 13 章 `Volatile<T>` 已落地一部分；完整语义 10/13 章 + 22 章 GAP-07 |
| G-08-7 | `HirExprKind::Str` 是死变体 | 🟡 | 清理债务 | 删除或合并进 `StrLit` |
| G-08-8 | `Callee::Lib` 无类型、无签名 | 🟡 | 真实驱动里 `.mans` 函数被拼接成本地 `Fn` 有类型；纯 `Lib` 路径（FakeLibraries）仍 `None` | 稳定签名（07 章 OQ-32）+ 22 章 GAP-11 |
| G-08-9 | 一元 `-` 非数值不报错 | 🟡 | `-true` 通过类型检查 | 报 `E-TYPE-MISMATCH` |
| G-08-10 | `match` 无不可达分支警告 | ⬜ | 用户写了死分支不知道 | `W-UNREACHABLE-ARM`（需注册） |
| G-08-11 | `match` 不支持嵌套/区间/字符串模式与可达性分析 | 🟡 | 字面量模式（整数/`bool`/`char`）第 256 轮已支持；嵌套/区间/字符串/浮点/守卫/择一仍缺；无不可达分支警告 | 有用性算法（G-08-10/11 一并） |
| G-08-12 | 无标签 `break`/`continue`、无 `break value` | ⬜ | 嵌套循环只能靠标志位 | D22/19 章 OQ-09 |
| G-08-13 | `interrupt(N)`/`domain(x)` 参数非法不报错 | 🟡 | 静默当默认值 | 加 `E-ATTR-VALUE` 检查 |
| G-08-14 | `#[unsafe(reason="…")]` 字符串参数解析不了 | ✅ 已修 | — | 属性参数三形式已支持（2026-12-14 实测） |
| G-08-15 | `#[opaque]` 被拒、字段无可见性 | 🟡 | 见 07 G-07-8 | 属性 + 可见性 |
| G-08-16 | `fn_rets` 冗余字段无读者 | 🟡 | 维护噪声 | 删除 |
| G-08-17 | **`let x: T` 无初值可读**（无 definite assignment；读未初始化值） | 🟡→P0 | 静默垃圾值 | 22 章 GAP-04；规范要求必须有初值（T-08-13） |
| G-08-18 | **块尾值被静默丢弃**（`fn f() { g() }` 不报 `E-UNUSED-RESULT`） | 🟡→P1 | 「有返回值必须使用」规则有洞 | 22 章 GAP-04/08（T-08-12；§5.5） |
| G-08-19 | **借用逃逸无诊断**（安全代码可返回悬垂引用） | ✅ 已修（第 133 轮） | GAP-01 关闭；`E-BORROW-ESCAPE` 保守拒绝返回引用 | 22 章 GAP-01 关闭记录（T-08-14）；10 章 |
| G-08-20 | **move/Drop 只到 GL-04a 第一层**：`E-CAP-COPY`/`E-DROP-*`/`E-USE-AFTER-MOVE`/`E-DOUBLE-DROP` 已有发射点；`E-MOVE-*` 仅 `E-MOVE-OUT-OF-REF`（新批 R4：引用/解引用后移出 owned 拒绝；修 double-free/UAF）；闭包捕获 owned 仍 `E-CAP-COPY`；Drop trait/pattern binding/泛型 move/panic=abort 未做 | 🟡 | 资源语义不闭合 | 22 章 GAP-06（02/09/11/13 章） |

### 8.3 ⚠️ 文档与实现的冲突

| 冲突 | 早期文档说 | 实现是 | 处理 |
|---|---|---|---|
| C-08-1 | 早期单文件 §4.1「Place 带对齐、是否 volatile」 | HIR 无 Place 节点；MIR `Place` 只有类型+偏移 | 06/09 章标「目标形态」；`Volatile<T>` 已部分落地（13 章） |
| C-08-2 | 早期单文件 §3.7「`const` 编译期求值、可用于数组长度」 | 2026-12-19 起：`const` 读取（标量/单层聚合）、R1 整数/bool/char 常量运算、R2 浮点常量运算/`as` 转换可用；**R3 起 `[T; CONST]`/`[v; CONST]` 支持顶层 const 名；R4 起支持任意常量表达式**（`[T; N+1]`、`[v; LEN*2]`）；**R5 起嵌套聚合 `const` 读可用；R6 起枚举值 `const`/`static` 初值与读取可用；R7 起编译期断言 `const _: () = assert(cond)` 可用（`E-ASSERT-FAILED`）；R8 起布局内建 `size_of::<T>()`/`align_of::<T>()`/`offset_of(T, field)` 可用；R9 起布局内建进数组长度/长度上下文（前向引用/寄存器布局；自引用/循环报错）；R10 起内建泛型/枚举载荷/重复/const 前向（Option/Result 实例 refresh）；R11 起 `const fn` 最小可用（`let`/`return`/`if`/`assert` + 嵌套调用；非 const 调用/递归显式报错；fuel=1024、嵌套≤32）；R12 起 `const fn` 循环/赋值（`let mut` + 局部赋值/`+=`、`while`/`for 整数范围`/`loop`、`break`/`continue`；循环迭代 fuel=4096；`for-each`/字段·下标赋值/递归仍显式拒绝）**；长度位置里的 `const fn`、比较/逻辑/浮点常量求值未做；位域/const 泛型待设计（OQ-U-05/06） | GL-11a 首刀 + R1 + R2 + R3 + R4 + R5 + R6 + R7 + R8 + R9 + R10 + R11 + R12；本章标 🟡 + G-08-2/G-08-4；22 章 GAP-05 |
| C-08-3 | 早期单文件 §3.8「返回类型推断不做」 | ✅ 一致（**块尾值也不当返回值**，需写 `return`；块尾丢弃规则见 §5.5） | 文档已补「块尾值不构成返回」+ 缺口说明 |
| C-08-4 | D22「带标签 break/continue」 | 无标签语法 | 19 章 OQ-09 |
| C-08-5 | 早期单文件 §3.5「`Option<T>`/`Result<T,E>` 是普通枚举，`?` 只用于它们」 | **已实现（L8c）**：`Result`/`Option`/`Vec` 内建泛型；`?` 有 `HirExprKind::Try`；泛型嵌套有已知 bug（22 章 GAP-05） | 11 章边界；本文不再写「无 Result」 |
| C-08-6 | 早期 AGENTS「`&&`/`\|\|` 逻辑运算只能靠 `if`/`!` 拼」 | **已修（P0-11）**：`binary::And/Or` 可达，短路 CFG | 06 章 §8.4 已记录历史 |

---

## 9. 开放问题（OQ）

> 缺口编号统一以 22 章（GAP-01..33 + GAP-35；GAP-34 已撤销、GAP-27 已删除）为准（GAP-28..31 为 D88 当前 1.0/GL-11 系统语言补齐）；本章 G-08-x 只是便于本章内引用的历史编号。

| 编号 | 问题 | 建议 | 状态 |
|---|---|---|---|
| OQ-33 | `E::A::B` 多段变体路径：忽略多余段还是报错？ | 报错（`E-VARIANT-UNKNOWN` 或专用码） | 待登记 |
| OQ-34 | `#[interrupt(N)]` 的 N 非法 / `#[domain(x)]` 的 x 非法 | 必须报 `E-ATTR-VALUE`（现在是静默默认值） | 待登记 |
| OQ-35 | 「所有分支都 return」是否算有返回 | 建议做**最小控制流分析**（至少递归 `If`）；不做完整 CFG | 待登记 |
| OQ-36 | `fn_rets` 冗余字段 | 删除，只留 `fn_sigs` | 待登记 |
| OQ-37 | HIR 要不要引入真正的 `Place` 节点（带对齐/volatile） | 建议只在 MIR 加，HIR 保持「表达式即 place」，但**补 `volatile` 类型**（13 章） | 待登记 |
| OQ-38 | 库函数的类型从哪来（签名元数据格式） | 与 07 OQ-32 / 06 OQ-23 是同一问题：稳定类型签名 | 待登记 |
| OQ-39 | `E-UNUSED-RESULT` 会不会太严（`drop(x)`/`_ = f()` 写法） | v1 保持严格；若有 `_ = expr` 语法则豁免 | 待登记 |
| OQ-40 | 警告是否需要 `-D warnings`（CI 把警告当错） | 建议 L7 加（不影响默认行为） | 待登记 |
| OQ-41 | 块尾表达式是否应允许作返回值 / 是否必须报 `E-UNUSED-RESULT` | 规范先写「块尾必须是 `()`/`!`」；实现补检查（22 章 GAP-04/08） | 待登记 |

**决策状态（以 19 章 D 表为准）**：

| 编号 | 提案 | 影响章 | 状态 |
|---|---|---|---|
| D35 | HIR 检查的「不返回 None 而不报错」硬规则（C8-2 升级为不变量）：每个 `None` 必须有对应诊断 | 08/15 | ⬜ 未落地（G-08-1 仍在） |
| D36 | `const` 最小可用集：标量初值内联 + `[T; CONST]` 数组长度（其余留 L8） | 06/08/09 | 🟡 部分（2026-12-19 GL-11a 首刀 + R1 + R2 + R3：标量/单层聚合读 + `static` 聚合初始化 + 整数/bool/char 常量运算 + 浮点常量运算/`as` 转换 + **`[T; CONST]`/`[v; CONST]` 顶层 const 名（R3）与长度/次数常量表达式（R4）+ R5 嵌套聚合读 + R6 枚举值初值/读取 + R7 编译期断言 `const _: () = assert(cond)` + R8 布局内建（`size_of::<T>()`/`align_of::<T>()`/`offset_of(T, field)`）+ R9 布局内建进数组长度/长度上下文 + R10 内建泛型/枚举载荷/重复/const 前向 + R11/R12 `const fn`（最小可用 + 循环/赋值；无递归/for-each；调用 fuel=1024、循环 fuel=4096、嵌套≤32）**；位域/const 泛型待设计（OQ-U-05/06）；`const fn` 长度位置/for-each/递归；比较/逻辑常量求值未做；22 章 GAP-05） |

---

## 10. 交叉引用

| 方向 | 章 | 关系 |
|---|---|---|
| 上游 | 05（语法） | `ast::Expr`/`Stmt` 的形状；块尾表达式 |
| 上游 | 06（类型/布局） | `TyId`、`layout_of`、`as` 矩阵、字面量落位规则 |
| 上游 | 07（名字解析） | `Hir` 的生产者；`LocalId`/`FnId`/`Callee::Lib`；属性校验在 resolve |
| 同层 | 09（MIR） | HIR 的消费者：`expr.ty?`、`place_addr`、`Place`/`Projection` |
| 下游 | 10（借用/能力/域） | `unsafe_depth` 的语义边界；`Cap` 检查；`&mut` 独占 |
| 下游 | 11（失败语义） | `E-UNUSED-RESULT`/`E-NOT-A-PLACE` 的运行期后果；`break` 在循环外 |
| 下游 | 12（代码生成） | `Callee` → 调用指令；`Format` 的消费（未实现） |
| 下游 | 14（工具链） | LSP 的诊断/ hover（⬜）；`--check` 的终点 |
| 汇总 | 15（测试策略） | 每个 `HirExprKind` 一条测试的矩阵门 |
| 汇总 | 18（诊断码总表） | §4.3 的全量索引 |
| 决策 | 19（风险/决策） | C-08-1…C-08-6、D35/D36、OQ-33…OQ-41；状态以 19 章 D 表为准 |
| 缺口 | 22（规范缺口） | GAP-04（未初始化/部分 move）、GAP-05（const/泛型/trait）、GAP-06（Drop 全语义）；原 GAP-01 已关闭 |

**历史沿革（旧单文件，仅供追溯；规范依据一律引 01–19 章）**：§4.1（Place vs Value）、§4.2（MIR 概述）、
§4.3（硬规则 1–6）、§3.7（常量）、§3.8（推断）、§8.1（管线）、§8.2b（未使用变量/DCE）。

## 决策回写（第 6 轮；2026-12-14 校正落地状态）

- **D35**：类型检查返回 `None` 必须**同时产生诊断**，禁止静默"无类型"。**未落地**（G-08-1）。
- **D36**：`const` 最小可用集——整数/布尔/字符/字符串/数组/结构体；禁止函数/闭包/裸指针/堆对象。
  **🟡 部分（2026-12-19 GL-11a 首刀 + R1 + R2 + R3 + R4 + R5 + R6 + R7 + R8 + R9 + R10）**：`const` 标量/数组/结构体/枚举读（R5 起任意嵌套；R6 枚举 unit/载荷/嵌套/Option·Result）、`static` 聚合/枚举初始化、整数/bool/char 常量运算、浮点常量运算/`as` 转换、`[T; CONST]`/`[v; CONST]`（顶层 const 名）与长度/次数常量表达式、编译期断言 `const _: () = assert(cond)`（R7；`E-ASSERT-FAILED`）、布局内建 `size_of::<T>()`/`align_of::<T>()`/`offset_of(T, field)`（R8；`layout_of`/`field_by_name`）+ 布局内建进数组长度/长度上下文（R9；前向引用可用；自引用/循环报 `E-UNSUPPORTED`；寄存器布局断言）+ 内建泛型/枚举载荷/重复/const 前向（R10；`Option`/`Result` 实例 refresh）+ `const fn` 最小可用（R11；`let`/`return`/`if`/`assert` + 嵌套/多级调用；非 const 调用/递归显式报错；fuel=1024、嵌套≤32；运行期仍普通函数；数组长度位置未接）+ `const fn` 循环/赋值（R12；`let mut` + 局部赋值/`+=`、`while`/`for 整数范围`/`loop`、`break`/`continue`、循环内 `assert`；循环迭代 fuel=4096；`for-each`/字段·下标赋值/递归仍显式拒绝）已落地；位域（OQ-U-05）、const 泛型（OQ-U-06）、`const fn` 长度位置/for-each/递归、字符串/非零指针初值、长度里的比较/逻辑/浮点常量求值未做（G-08-2/4 部分；22 章 GAP-05 未关）。
- **D34**：`Callee::Lib` 类型规则随真库索引实现——真索引 `MansLibraries` 已接（P0-22，07 章）；
  仍缺稳定签名（07 OQ-32），纯 `Callee::Lib` 路径无类型。

<!-- TODO-ROUND2（第 4 轮已收口至 20 章 §4.5；2026-12-14 大改后仅余历史说明）：
① G-08-1/2 修完后把 §5.7 从「现状」改成「规范 + 实现」双列，并补 const 求值器的 fuel 契约；
② 补 §5.3 的有用性算法小节；
③ §4.2 矩阵扩成四列表（15 章矩阵门要求）；
④ 真库索引已接（P0-22），`Callee::Lib` 的签名元数据仍待（07 OQ-32/22 章 GAP-11）；
⑤ `Volatile<T>` 已部分落地，MMIO 赋值语义仍待 13 章/22 章 GAP-07。 -->



---

