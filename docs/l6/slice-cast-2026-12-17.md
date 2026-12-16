# 显式 `&[T; N] as &[T]` 强转 / 胖引用强转校验 / DAP 结构体字段切片（2026-12-17，第 202 轮）

> 第 202 轮 = 60/60 收口轮；在审计前做的一处真实编译器修复 + DAP 结构体字段切片验证。
> 证据：`21` §188；审计：`docs/l9.5/final-audit-2026-12-17-60.md`。

## 1. 问题（实测）

- `let xs: &[i64] = &a as &[i64]`（`a: [i64; 3]`）此前：
  - 类型检查 `cast_allowed` 对任意 `Ref → Ref` 返回 true；
  - MIR/codegen 走通用 `Rvalue::Cast` → `bitcast ptr %t to { i8*, i64 }`；
  - clang 报 `invalid cast opcode for cast from 'ptr' to '{ ptr, i64 }'`（**非法 IR**，不是干净诊断；用户看到的是 clang 内部错误）。
- 同类：`&i64 as &[i64]`、`&[i64] as &[u8]`、`&String as &str` 等胖引用强转也会放进 codegen；`&[T;N]` 显式转切片本应走已有 `SliceFromArray`（函数实参强转用的同一路径）。
- 另发现：加上 `SliceFromArray` 后外层 `Cast` 的 `&[T] → &[T]` 会生成 `bitcast { ptr, i64 } to { ptr, i64 }`（同样非法）。

## 2. 修复

- **`crates/l-hir/src/check.rs`（`HirExprKind::Cast`）**：先尝试 `coerce_ref_array_to_slice(inner, target)`；成功则把内层替换为 `SliceFromArray`（`{ptr, len}`，类型=目标 `&[T]`/`&mut [T]`）并返回 `Some(target)`；`&mut` 目标要求实参本身是可变借用。
- **`crates/l-hir/src/check.rs`（`cast_allowed`）**：非 trait-object 的**胖引用**（`Slice`/`Str`/`TraitObject`/`DynFnObject` 源，或 `Slice`/`Str`/`DynFnObject` 目标）只允许同类型强转；`&T as &dyn Trait`/`&closure as &dyn Fn` 仍走各自专用分支。其余非法胖引用强转在语义层报 **`E-CAST-INVALID`**（不再让 clang 报非法 IR）；细引用↔细引用、指针↔整数等白名单不变。
- **`crates/l-codegen-llvm/src/emit.rs`（`Rvalue::Cast`）**：`from_is_ptr && to_is_ptr` 且 LLVM 类型相同（`fl == tl`）时**直接透传**，不发 `bitcast`（`{ptr,i64} → {ptr,i64}` 非法；细指针同宽亦无需 bitcast）。
- 既有 `&[T;N]` 实参→`&[T]` 形参强转不变（同一 `SliceFromArray` 路径）。

## 3. 回归

- `crates/lanc/tests/checks.rs`（317→319 运行测试；含 1 ignored）：
  - 新增 `explicit_array_ref_to_slice_cast_runs`：`&a as &[i64]` 传 `sum`=60；`&mut b as &mut [i64]` 写穿 `ys[0]=5`、`ys[1]=2`；`--run` 退出 0。
  - 新增 `invalid_fat_ref_casts_are_rejected_before_codegen`：`&x as &[i64]`（`x: i64`）→ `--check` 报 `E-CAST-INVALID`。
- `crates/lanc/tests/dap.rs`（17→18）：
  - 新增 `dap_shows_struct_field_slice`：`struct View { xs: &[i64], n: i64 }`（`let xs: &[i64] = &a as &[i64]`；`View(xs, 7)`）；停 `return s` 行（s=17）：
    - `evaluate v` → `View { xs: &[i64] { ptr: 0x..., len: 3, elems: [10, 20, 30] }, n: 7 }`；
    - `evaluate v.xs` → `&[i64] { ptr, len: 3, elems: [10, 20, 30] }` 类型 `&[i64]`；
    - `evaluate v.xs[1]` → `20`；`evaluate v.n` → `7`；Locals 里 `v` 显示字段切片；exit 17。
- 既有 DAP 17 条、cast 相关 11 条测试保持通过；全仓 1263→**1266**；诊断码 99 不变。
- 首次门：clippy `-D warnings` 拒绝 `&mut **inner`（`explicit_auto_deref`）；改 `inner` 后重跑通过（如实记录）。

## 4. 仍没做（不假装）

- `&String as &str` 等其它胖引用转换未支持（现在明确 `E-CAST-INVALID`，不再进 codegen）；trait object / `dyn Fn` 的跨类型强转规则保持原样。
- DAP 结构体字段里的嵌套 `Vec`/`Vec<Vec<T>>`、`Vec<Struct>` 元素子 ref、>32 数组后段、结构体内枚举 payload 子 ref、指针解引用、CFI/多帧、pause、跨平台仍未做。
