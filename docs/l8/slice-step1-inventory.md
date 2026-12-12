# L8 Step 1 前置盘点：加 `Ty::Slice` 会碰哪些地方（2026-12-12）

> 目的：把一个"类型系统变体"的真实改动面先数清楚，再动手。
> 结论先行：**不是加一个 enum 变体就完事**；`l-hir/check.rs` 有 42 处 `TyData` 匹配、
> codegen 有 32 处（`ty.rs` 13 + `emit.rs` 19）、`l-mir` 27 处（`lower.rs` 12 + `print.rs` 15）。
> 硬规则「codegen 禁用 `_ =>`」「语义层接受/代码生成拒绝 = P0」意味着必须**垂直切片**一次做完，
> 不能先让语义层收下再让 codegen 拒绝。

## 1. 改动面清单（从 grep 得到，非估计）

| 文件 | `TyData` 匹配数 | 需要做什么 |
|---|---:|---|
| `crates/l-types/src/`（`TyData` 定义处） | — | 加 `Slice(TyId)` + `layout_of`（2×usize，align=usize）+ `Ty::ALL` 矩阵 |
| `crates/l-hir/src/check.rs` | 42 | 类型规则：`[T]` 不能按值使用（只能经 `&`），索引返回 `T`，`len` 内建 |
| `crates/l-hir/src/resolve.rs` | 10 | 名字解析：`len`/索引相关名字不新增全局，走内建 |
| `crates/l-mir/src/lower.rs` | 12 | 索引/子切片降级 + 边界检查（复用 P0-14 路径） |
| `crates/l-mir/src/print.rs` | 15 | MIR 文本打印支持新 Rvalue/类型 |
| `crates/l-codegen-llvm/src/ty.rs` | 13 | `llvm_ty(Slice)` = `{ i8*, i64 }` |
| `crates/l-codegen-llvm/src/emit.rs` | 19 | 切片 load/store/传参/返回、索引地址计算 |
| `crates/l-frontend/src/parser.rs` + `ast.rs` | 1+1 | `[T]`/`&[T]` 语法（借 `[T;N]` 已有的解析路径扩展） |
| `lanc`（main/lsp/doc） | 10 | 诊断/文档/hover 文案遇到新类型不能 panic |

## 2. 为什么必须一次做完（P0 纪律）

- 「语义层接受、代码生成拒绝」= P0（AGENTS 硬规则 2）。所以顺序只能是：
  类型层 → 语义层 → codegen **在同一条提交链里逐层编译**，最后才让语法可达；
- 中间态允许"变体存在但任何用户代码都构造不出来"（parser 不产 `[T]`），
  这不算 P0，因为用户写不出半支持的代码。

## 3. 建议提交拆分（每步 `check.cmd` 必须绿）

1. **C1 类型层**：`TyData::Slice(TyId)` + `layout_of` + `Ty::ALL` 矩阵测试；
   所有 `match` 补显式分支（语义层先报 `E-UNSUPPORTED`，codegen 先 `llvm_ty` 返回 `{i8*,i64}`）。
2. **C2 语义层**：`[T]` 语法（只允许 `&[T]` 作为参数/局部借用的位置）+ 索引 + `len` + 边界检查 + MIR 降低 + 负例。
3. **C3 codegen**：切片 ABI/索引地址/边界 trap 的 IR 发射 + QEMU/宿主端到端最小程序。
4. **C4 收口**：`Ty::ALL` 矩阵、差分测试（C/Rust 等价程序）、文档（17/21 章、AGENTS 已知不足更新）。

## 4. 第一步（C1）的准确定义（下一轮可直接做）

- `TyData` 加：
  ```rust
  /// 切片 `[T]`：`{ ptr: *const T, len: usize }` 胖指针；v1 只能经 `&[T]`/`&mut [T]` 使用
  Slice(TyId),
  ```
- `layout_of`：`size = 2 * ptr_size`、`align = ptr_size`（与 `&[T]` 同布局）。
- `Ty::ALL`（矩阵测试驱动表）加入 `Slice`（用一个已知 `Int` 作元素）。
- 逐个 `match` 补分支：`check.rs` 里 `Slice` 出现在值位置 → `E-UNSUPPORTED`（带"用 `&[T]`"提示）；
  codegen `llvm_ty` → `{ i8*, i64 }`；`print.rs` → `[T]`。
- 测试：`l-types` 布局矩阵断言 `Ty::Slice(Int(i64))` 的 size/align；`check.rs` 负例断言提示文案。

## 5. 风险

- 42 处 `TyData` 匹配集中在 `check.rs`，容易漏；必须靠编译器"match 不穷尽"报错驱动，不能靠搜。
- `Ty::ALL` 目前是 `const` 数组还是函数需先看；若是 `const`，`Slice(TyId)` 需要动态构造 → 可能要把矩阵测试改成"遍历 + 追加 slice 用例"，而不是硬塞进 ALL。
