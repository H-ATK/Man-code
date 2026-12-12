# L9 最小方案：函数指针优先，闭包/dyn 分步（2026-12-13）

> 前置：L8c 收口（切片/str/String/原子/分配器/no_alloc/Result/Option/?/Vec 全通）。
> 本轮盘点结论：**`fn(T) -> U` 类型、函数指针值、间接调用全都没有**；
> `dyn Trait` 需要 trait 系统（更没有）。UI 库 01 章写明 v1 immediate-mode 是
> **「`Msg` 枚举 + 函数指针」**，所以**函数指针是 UI 的第一个语言前置**，比 `dyn` 更急。

## 1. 现状锚点（grep 实数）

| 位置 | 现状 |
|---|---|
| `crates/l-hir/src/resolve.rs:1765-1772` | 调用目标不是函数名/库函数 → `E-RESOLVE-NOT-CALLABLE`「函数指针调用还没支持」 |
| `crates/l-mir/src/mir.rs` `enum Callee` | 只有 `Fn(FnId)` / `Lib{lib,name}`，**没有间接调用** |
| `crates/l-types/src/lib.rs` `enum TyData` | **没有 Fn/Closure/Trait 变体**；`layout_of` 无处安放 |
| `crates/l-frontend/src/ast.rs` `enum Type` | 没有 `fn(...) -> T` 类型形式 |
| `docs`（05/06 章） | 明确把 `fn(T) U` 列在"不支持的类型形式（⬜）" |

## 2. L9 拆步（每步可独立验收，不许跳）

### L9a（第一刀）：函数指针

1. **语法**：类型位置 `fn(i64, i64) -> i64`；`-> ()` 可省略（`fn(i64)`）。
   注意：`fn` 在表达式位置仍是函数声明关键字，类型位置才解析成 `Type::Fn`。
2. **类型**：`TyData::Fn { params: Vec<TyId>, ret: TyId }`
   - 布局：`{ size: ptr, align: ptr }`（代码指针），`is_copy = true`；
   - `llvm_ty = "ptr"`；`field_offset` 不适用；显示 `fn(i64) -> i64`。
3. **函数当作值**：函数名出现在表达式位置（非调用）→ 新 HIR 节点 `FnRef(FnId)`，
   类型 `Fn(params, ret)`；MIR `Rvalue::FnAddr { fn_id, ty }` → codegen `ptr @<symbol>`。
4. **间接调用**：`Call` 的 callee 不是 `Callee::Fn/Lib/...` 而是**表达式**（局部变量/参数/字段）且类型是 `Fn`：
   - checker：按 `Fn` 签名校验实参个数/类型，结果类型 = ret；
   - MIR：`Callee::Indirect { ptr: Operand }` → codegen
     `call <ret> <params>(ptr %f)(args...)`（LLVM opaque pointer 的间接调用语法）。
5. **失败语义**：函数指针不能为 null（v1 没有 `null` 字面量可写成 fn 类型；`0 as fn(...)` 显式拒绝）；
   签名不匹配 = 编译期错误；调用非 Fn 类型 → 现有 `E-RESOLVE-NOT-CALLABLE` 改成更精确的诊断。
6. **测试**：`let f: fn(i64) -> i64 = double; f(21) == 42`；函数指针作参数/返回值；
   负例：签名不匹配、调用 i64。

### L9b：非捕获闭包

`|x| x + 1` 若**不捕获**环境 → 直接降级成 L9a 的函数指针（生成匿名函数）。
捕获环境的闭包 v1 显式报 `E-UNSUPPORTED`（不静默）。

### L9c：`dyn Trait`（需要 trait 系统）

- 需要：trait 声明/method 签名/vtable/`impl` 检查/对象安全规则。**这是 L9 最大的一块**。
- 与 UI 的关系：retained UI 的"控件 trait"需要它；immediate-mode 不需要。
  **建议**：UI 库 U1 先用 `Msg` 枚举 + 函数指针（L9a/L9b 够用），`dyn` 等 U2/U3 实际提出 `MU-REQ` 再做。

## 3. 与 UI 库的接口

- UI 事件回调 v1 形态：`fn(Msg) -> ()` 函数指针字段（或 `Msg` 枚举分派）。
- 语言侧只保证：**函数值可存进结构体字段、可当参数/返回值、可间接调用**。
- 不引入 trait bound/泛型约束（L8c 的 prelude 泛型不扩展到 Fn 约束）。

## 4. 风险

- **LLVM 间接调用语法**：opaque pointer 下是 `call i64 (ptr %f)(i64 %x)`，不是旧式 `%ret = call i64 %f(i64)`；
  必须实测 IR 能过 llvm-as。
- **ABI 一致性**：fn 指针与直接调用必须用同一调用约定（默认 C-like），否则跨函数指针调用会错。
- **符号可见性**：内部函数符号带 `l.` 前缀，取地址要用 `fn_symbol()` 的同一套命名。
