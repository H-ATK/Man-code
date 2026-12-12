# L8 C3 实施方案：切片语义与 codegen（2026-12-12）

> 前置：C1（`TyData::Slice` 布局）与 C2 前段（parser 认 `[T]`、HIR 显式 `E-UNSUPPORTED`）已完成。
> C3 要把它变成**真能用的能力**：`&[T]` 参数传参、`xs.len()`、`xs[i]`、边界检查。
> 关键难点不是切片本身，而是**数组→切片的 unsizing 强转**（`&[T; N]` → `&[T]`）——
> 代码库里目前**没有 coercion 基础设施**（grep `coerc` 零命中），所以要新加一条最小路径。

## 1. 代码锚点（grep 实数）

| 位置 | 现状 | C3 要做什么 |
|---|---|---|
| `l-hir/check.rs:513-520` | 逐参数 `self.infer(arg, expected)`，没有强转 | 加 `maybe_coerce(arg, expected)`：只处理 `&[T; N]`→`&[T]`（含 `&mut`） |
| `l-hir/check.rs`（HirExprKind 附近） | 无 coercion 节点 | 新增 HIR 节点 `ExprKind::SliceFromArray { array: Box<Expr>, len: u64 }`（只在强转处由 checker 插入） |
| `l-mir/lower.rs:375` | `new_temp(ty)` | 强转降级：建 `{ ptr, len }` 结构值 —— 复用 `Rvalue::Aggregate`（同 1079/1183 行的用法） |
| `l-mir/lower.rs:1878` | `Rvalue::Aggregate` 的类型推断 | 新 Rvalue 走 Aggregate 即可，无需新变体 |
| `l-codegen-llvm/src/emit.rs:430-433` | `is_aggregate` = Struct/Enum/Array/Tuple | **必须把 `Slice` 加进去**（否则按标量处理，ABI 错） |
| `l-codegen-llvm/src/emit.rs:504` | `fn_params` 生成参数 | 结构体按值传参已有路径；确认 `{i8*,i64}` 走它 |
| `l-mir/print.rs` | `ty_name` 已支持 `[T]` | 打印强转/切片值 |

## 2. 分步（每步 `check.cmd` 必须绿）

- **C3a（不暴露语法，纯 MIR/codegen 基础）**：
  - `is_aggregate` 加 `Slice`；
  - MIR 加"构造切片值"的能力（可先用 `Rvalue::Aggregate` 直接喂两个字段的测试）；
  - 单测：`l-codegen-llvm` 里断言 `Slice` 的 LLVM 类型是 `{ i8*, i64 }` 且走结构体传参。
- **C3b（强转 + 参数）**：HIR `SliceFromArray` + checker 强转 + MIR 降级；
  把 HIR `lower_type` 的 `E-UNSUPPORTED` 收窄为"只在非 `&[T]` 值位置报错"（参数位置放行）；
  端到端：`fn first(xs: &[i64]) i64 { return xs[0] }` → `first(&[1,2,3])` 返回 1。
- **C3c（索引 + 边界）**：`xs[i]` 降级为 `ptr + i*sizeof(T)` + 边界检查（复用 P0-14 的检查/trap 路径）；
  常量越界 = 编译期 `E-INDEX-OOB`；负例齐全。
- **C3d 收口**：`Ty::ALL` 矩阵、差分测试（C/Rust 等价程序）、17/21/AGENTS 文档。

## 3. 失败语义（必须逐条实现，不改口径）

| 场景 | 行为 |
|---|---|
| `xs[i]` 运行时越界 | `panic/trap`（与数组一致，不是 UB） |
| `xs[i]` 常量越界 | 编译期 `E-INDEX-OOB` |
| `&mut [T; N]` → `&[T]`（可变→不可变） | 允许；`&mut [T]` → `&[T]` 也允许 |
| `&[T]` → `&mut [T]` | **禁止**（编译期诊断） |
| `[T]` 按值 | **禁止**（诊断，提示 `&[T]`） |
| 切片长度溢出（ptr+i*size） | 沿用现有整数溢出语义（`usize` 回绕是 UB 面？——检查现有数组索引的实现口径，保持一致） |

## 4. 风险与决策

- 单态化/ABI：如果结构体按值传参在 Windows x64 有 byval 细节，`{i8*,i64}` 必须与
  `Layout` 一致（size 16/align 8），否则调用约定错 → 先跑最小 e2e（C3b）验证。
- 不引入 trait/泛型：`len` 用**内建字段读**（slice 是内建 Ty），不做 `impl`。
- 先做 `&[T]`（不可变）再做 `&mut [T]`，避免同时改两套可变性路径。

## 5. 定义级落点（2026-12-12 复查）

- `l-hir/src/hir.rs:173` `HirExpr { kind, ty: Option<TyId>, span }`；`HirExprKind` 在 194 行起。
  → 新节点定为 `HirExprKind::SliceFromArray { array: Box<HirExpr>, len: u64 }`，
  **只由 checker 在参数强转处插入**（用户语法里写不出来）。
- `check.rs:513-520` 是逐参数 `self.infer(arg, expected)` 的唯一位置；强转挂钩就在这里：
  当 `expected` 解成 `Ref{ Slice(T) }` 且 `arg.ty` 解成 `Ref{ Array{elem: T, len: N} }` 时，
  把 `arg` 换成 `SliceFromArray { array: arg, len: N }` 再 infer。
- `l-mir/src/mir.rs:197` `Rvalue`、`297` `Operand`；`Aggregate { ty, fields }`（lower.rs:1065/1079）
  已经是"按字段列表造聚合值"，切片值就用它：`fields = [ptr, len_const]`。
  `ptr` 由 `Rvalue::Ref`（取数组值的地址）得到，与现有 `&x` 降级一致。
- `l-mir/lower.rs:375 new_temp(ty)` 造切片临时值；`print.rs` 打印新 Rvalue 形态（走 Aggregate 即可）。

### 重排后的最小步（每步可独立变绿）

- **C3b1**：`lower_type` 的 `Ref` 分支特判 `inner = Slice` → 放行 `&[T]` 参数类型；
  只测"声明 `fn f(xs: &[i64]) i64 { return 0 }` 能被 `--check` 接受"（还不能调用）。
- **C3b2**：`SliceFromArray` 节点 + checker 强转 + MIR Aggregate 降级；
  e2e：`fn f(xs: &[i64]) i64 { return 0 }` + `f(&[1,2,3])` 编过并跑出 0。
- **C3b3**：`xs.len()`（读切片第 2 字段，内建字段读，不引入 trait）。
- **C3c/D**：索引+边界 trap → 矩阵/差分/文档。