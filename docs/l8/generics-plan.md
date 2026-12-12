# L8c 最小泛型方案（Result/Option 优先，2026-12-12）

> 前置：L8b 已完成（切片 / 原子 / alloc·free / `#[no_alloc]` / `str` / `String`）。
> 本文件是 **OQ-U-04 提案 A 的 L8c 段**施工图：只做"够 `Result`/`Option`/`Vec` 用"的最小泛型，
> **不做** trait、where 约束、关联类型、泛型函数（先不做）。
> 前提判断：**不做泛型函数也能有 `?`**——`fn f() Result<i64, E>` 是**具体实例化**签名，
> `?` 由编译器按"返回类型的 E"检查，不需要用户写 `fn unwrap<T>`。

## 1. 本轮盘点（代码锚点，grep 实数）

| 位置 | 现状 |
|---|---|
| `crates/l-frontend/src/parser.rs:300/343` | `parse_struct` / `parse_enum`：**没有类型参数列表** |
| `parser.rs:836-848` | `Cap<T>` 是**唯一**带泛型参数的类型；其它 `Name<...>` 直接报错 |
| `parser.rs:747 fn parse_type` | 类型名走 `Type::Named(String)`（line 862） |
| `ast.rs:189 pub enum Type` | `Named(String)` / `Cap(Box<Type>)` / `Array` / `Slice` / `Atomic` / `Str` / `String` |
| `resolve.rs:844/869` | `predeclare_struct_decl` / `predeclare_enum_decl` → `define_struct_aligned` / `define_enum_aligned`（**无参数化**） |
| `l-types` | `TyData::Struct(StructId)` / `Enum(EnumId)` 名义类型；无"类型构造器"概念 |

## 2. 设计选择：**prelude 泛型类型**（第一刀不做用户自定义泛型）

不引入类型构造器/实例化缓存（那是完整泛型系统），而是把 `Result`/`Option` 做成
**prelude 内建泛型类型**，只在类型位置出现时按实参实例化：

- 语法：`Result<T, E>`、`Option<T>`（AST 新增 `Type::Generic { name, args: Vec<Type> }`）。
- 解析期只收集语法；**HIR 解析时**按 `(name, args)` 查缓存，第一次见就：
  1. 把 `T/E` 代入预置的字段类型，生成一个新的**名义 enum**（`define_enum`）；
  2. 变体：`Result::Ok(T)` / `Result::Err(E)`；`Option::Some(T)` / `Option::None`；
  3. 缓存 `HashMap<(String, Vec<TyId>), TyId>`，同一实参复用同一个 TyId（保证类型同一性）。
- 用户写 `struct Foo<T>` / `enum Bar<T>` **先显式报 `E-UNSUPPORTED`**
  （"用户自定义泛型还没做；目前只有 Result/Option"）——不静默接受（P0 纪律）。

这样 `Result` 的布局/构造/match/codegen 全部复用现有 enum 机制（L2 已完成），
**唯一的新东西**是"按实参生成实例 + 类型同一性缓存"。`?` 也能在具体实例上做。

## 3. 分步（每步 `check.cmd` 必须绿）

- **G1（parser/AST/显式拒绝）**：
  - AST：`Type::Generic { name: String, args: Vec<Type> }`；`StructDecl/EnumDecl` 允许写 `<T>` 但
    resolver 报 `E-UNSUPPORTED`（用户自定义泛型）；
  - `parse_type` 支持 `Name<A, B>`（`Cap<T>` 保持原样或统一走 Generic 再特判）；
  - 负例测试：`struct Foo<T>` → `E-UNSUPPORTED`；`Result<i64>`（参数个数不对）→ 明确诊断。
- **G2（prelude 实例化）**：
  - `TypeTable` 侧只需现有 `define_enum`；在 HIR 加 `generic_cache: HashMap<(String, Vec<TyId>), TyId>`；
  - `Result<T,E>` / `Option<T>` 的变体定义在 resolver 里写死（T/E 代入）；
  - 测试：`fn f() Result<i64, i64>`、`let r: Option<u8> = ...` 能过 `--check`；
    实例化同一性：`Result<i64,i64>` 两处用是同一个 TyId（`--emit-mir` 类型名一致）。
- **G3（构造/match/`?`）**：
  - `Result::Ok(x)` / `Option::Some(x)` 构造走现有 `Callee::Variant`；
  - match 变体 match 走现有 `HirArmPat::Variant`；
  - `?`：parser 加 `?` 后缀；checker：所在函数返回 `Result<_, E>`，表达式 `Result<U, E2>` 且 `E2 == E`（结构相等）；
    MIR：按 tag 分支——Ok 取 payload 继续、Err 原样返回；
  - 负例：非 Result 函数用 `?`、错误类型不匹配、`?` 在 `#[no_alloc]` 里（允许，不涉及分配）。
- **G4（Option/Result 收口 + 文档）**：矩阵测试、运行级 e2e、AGENTS/17/21 状态同步。
- **`Vec<T>`**：依赖 push/增长策略（realloc/倍增），放最后单独一步。

## 4. 失败语义（必须先定）

| 场景 | 行为 |
|---|---|
| 用户自定义泛型 `<T>` | 编译期 `E-UNSUPPORTED`（不静默接受） |
| 泛型参数个数/类型不对 | 编译期诊断 |
| `?` 用于非 `Result` 返回函数 | 编译期诊断 |
| `?` 的错误类型不匹配 | 编译期诊断（不做隐式 From） |
| 未实例化的 `Result`（裸名字当类型用） | 编译期诊断（要求写全实参） |

## 5. 风险

- **类型同一性**：同一 `(name,args)` 必须映射同一 TyId，否则同一类型会被当成两个（struct 布局/ABI 分叉）。
- **实例化时机**：必须在填字段/算布局之前生成实例（自引用/递归 `Result<Foo, _>`）——顺序写进 resolver 步骤。
- 不做泛型函数意味着 `fn f<T>(...)` 报 `E-UNSUPPORTED`（`?` 不需要它）。
