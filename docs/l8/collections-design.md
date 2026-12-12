# L8 设计：集合、字符串、`Result`/`?`、分配器、原子（设计稿，2026-12-12）

> 状态：**设计稿（写码前必须先定这页）**。L8 是语言 1.0 之后的第一批增量，
> 系统轨道（S）也把切片/原子/分配器列为硬需求（见 `docs/sys-track-requirements.md`）。
> 纪律：先改类型层/语义层，再动代码生成；每个 Ty 变体必须有矩阵测试。

## 1. 范围（L8 交付什么）

| 项 | 交付 | 不做（留 L9+） |
|---|---|---|
| 切片 | `[T]` / `&[T]` / `&mut [T]`、`len`、索引、子切片、数组↔切片 | 切片模式、trait 对象迭代器 |
| `String` | UTF-8 字节容器 + `str` 布局；`&str` 字面量；基本操作（len、索引字节、拼接最小集） | 格式化 `print` 全量（阶段 B–E）、正则 |
| `Vec<T>` | 堆分配、push/pop/索引、容量增长策略 | 迭代器适配器、`drain`/`splice` 全家桶 |
| `Result<T,E>` / `?` | 类型 + `?` 语法糖（仅上游已报错即返回） | `From`/错误转换链（L9） |
| 分配器 | `Allocator` 最小 trait 或 `Region` 接口 + `try_alloc`（失败可见） | 全局分配器替换策略、NUMA |
| 原子 | `AtomicU8/16/32/64` + load/store/RMW/CAS + 内存序（最小集） | 128 位原子、fence 完整模型 |
| `#[no_alloc]` | 编译期禁止分配（含隐式分配） | 分配逃逸分析 |

**依赖关系**：`Vec`/`String` 依赖分配器；`Result`/`?` 不依赖分配器；原子独立。
`#[no_alloc]` 依赖分配器 API 存在（否则无"分配"可禁）。

## 2. 类型层（l-types）

1. 新增 `Ty::Slice(Box<TyId>)`（胖指针 `{ptr, len}`，`layout_of`：2×usize，align=usize）。
2. 新增 `Ty::Str`（UTF-8 字节切片，布局同 `[u8]`；`str: !Sized` 的 v1 简化：只允许经 `&str` 使用）。
3. `String`/`Vec<T>` **不建内建类型**：用 `#[repr(C)] struct` + `extern "C"` 风格的内建函数在
   std 包里实现（std 是 Man 源码 + 少量 compiler-known 内建），避免把容器语义写进 codegen。
   - 例外：`String`/`Vec` 的 `Index`/`len` 走普通字段访问即可。
4. `Result<T,E>`：`enum` + 标准库 `Result` 定义；`?` 是语法糖（语义层降级，不新增 Ty）。
5. 原子：`Ty::Atomic(IntKind)`（`layout_of` = 对应整数，align=size），只有
   load/store/RMW/CAS 允许；普通算术直接拒绝（避免把非原子语义误用）。

## 3. 语义层（l-hir / l-mir）

- 切片：`Index` 降级为 `ptr + i*sizeof(T)` + 边界检查（沿用 P0-14 的检查路径）；
  子切片 = 指针加法 + 新长度。**边界失败走 trap/panic**（与数组一致，不是 UB）。
- `?`：`match r { Ok(v) => v, Err(e) => return Err(e) }` 的 MIR 降低；
  只允许出现在返回 `Result` 的函数里；类型不匹配报诊断（不静默）。
- 分配器：`alloc(size, align) -> Option<NonNull<u8>>`（失败可见，不 panic）；
  `try_alloc` 与 `Vec` 的增长失败必须可返回错误（`Vec::try_push`），`push` 可在 OOM 时 panic（文档写明）。
- `#[no_alloc]`：HIR 层标记函数；MIR 检查该函数调用图里**没有**分配调用（含 `Vec::new` 等
  compiler-known 分配），有就报 `E-NO-ALLOC`（不是警告）。
- 原子：`load/store/RMW/CAS` 检查内存序参数（编译期常量），非法组合报诊断。

## 4. 代码生成（l-codegen-llvm）

- 切片：`{ i8*, i64 }` 结构体传参（按 SysV/Windows ABI 规则），`len` 走字段。
- 原子：`load atomic` / `store atomic` / `cmpxchg` / `atomicrmw`；内存序映射
  `Relaxed/Acquire/Release/AcqRel/SeqCst`（v1 不做 Consume）。
- 分配器：普通函数调用（不内建）；`Vec` 增长策略在 std 源码里。
- `?`：纯 MIR 降低，codegen 无新增。

## 5. 失败语义（必须逐条回答「报错/错值/UB」）

| 场景 | 行为 |
|---|---|
| 切片越界（运行时） | **panic/trap**（不是 UB，不是静默） |
| 切片越界（常量） | 编译期 `E-INDEX-OOB` |
| `alloc` 失败 | 返回 `None`（调用方必须处理）；`Vec::push` 失败 = panic，`try_push` = 返回错误 |
| `?` 遇到 `Err` | 立即 return `Err`（上游已报错语义） |
| `?` 用在非 Result 函数 | 编译期诊断 |
| `#[no_alloc]` 里分配 | 编译期 `E-NO-ALLOC` |
| 原子非法内存序/普通算术 | 编译期诊断 |
| `str` 非法 UTF-8（构造 `String` 时） | 报错（`String::from_utf8` 返回 `Result`）；**内部字节切片不做 UTF-8 校验**（文档写明边界） |

## 6. 测试矩阵（每条 Ty 变体都要有）

- `Ty::ALL` 驱动：`Slice`/`Str`/`Atomic` 进矩阵测试（layout、align、ABI）。
- 差分：切片/`Vec`/`String` 与 C/Rust 等价程序对拍（沿用 bench 方式）。
- 失败语义：越界/`?`/OOM（注入 alloc 失败）/`#[no_alloc]` 负例。
- QEMU 端到端：freestanding 下用 `[T]` 参数 + 原子（无 std 依赖）。

## 7. 分步落地（每步单独编译 + 测试）

1. `Ty::Slice` + 布局 + 索引/子切片语义 + codegen + 矩阵测试；
2. `str` 布局 + `&str` 字面量 + `String`（std 源码）最小集；
3. `Result`/`?` 语义 + MIR 降低 + 负例；
4. 分配器接口 + `Vec`（std 源码）+ OOM/`try_alloc` 语义；
5. `Atomic*` + 内存序 + RMW/CAS + 矩阵/freestanding 测试；
6. `#[no_alloc]` 调用图检查 + 负例；std 包发布（`MAN_HOME/lib/man/std`）并让 doctor D3 从 skip 变 ok。

## 8. 与 D53 的关系

`std` 进 full 包：`MAN_HOME/lib/man/std`（doctor D3 现在 skip）。L8 第 2/4 步完成后把 std 打进
`package.ps1 -Full` 与 `package-full.sh`，D53 的"std 随语言分发"才算齐。
