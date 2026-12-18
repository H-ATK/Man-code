# DAP `Vec<*const T>`/`Vec<&T>`（标量指针）元素自动解引用（2026-12-18，第 238 轮）

> 用户 2026-12-18“继续。并每轮结束后自动下一轮。优先修理待修清单任务”；续期 90→100。
> 第 238 轮（项目 96/100；目标 6/10）按待修清单 / 90 轮审计“DAP 剩余：`Vec<*const T>` 元素自动解引用”补；
> 聚合/枚举/String pointee 的 `Vec<&T>` 已在 220 轮解引用；本轮补**标量 pointee**（`i64 *`/`&i64` 等）。

## 1. 背景

- 220 轮：`Vec<&String>`/`Vec<&Point>`/`Vec<&Enum>` 元素解引用（`pointee_aggregate_name` 分支）；
- 但对标量指针元素（`Vec<i64 *>`、`Vec<*const i64>`、`Vec<&i64>`）此前显示地址（`0x...`），
  与 `Vec<&String>` 显示内容的风格不一致，待修清单记为“`Vec<*const T>` 元素自动解引用”。

## 2. 本轮语义

- **`Vec<*const T>`/`Vec<&T>`（T 为标量：整数/浮点/bool/char）** 与 **`&[*const T]`/`&[&T]`**：
  `elems:` 中每个元素若指针非空 → 解引用读取 T 并显示值（如 `[7, 3]`）；空指针 → 显示地址
  `0x0000000000000000`；读取失败 → `?`（不猜）；**不改变元素类型名**（仍 `Vec<i64 *>`/`&[i64 *]`）；
- **Locals 展开 `[i]` 子项**与摘要 `elems:` 一致（同样解引用；空指针显示地址；无子 ref）；
- **聚合/枚举/String pointee** 行为不变（220 轮的 `Vec<&String>` → `"hi"`、`Vec<&Point>` → `Point { .. }`、`Vec<&Enum>` → 变体+payload）；
- **`evaluate` 不变**：`v[0]` 仍返回指针值（`0x...`，type `i64 *`）；要取值用 `*v[0]`（已可用：`*v[0]` → `i64` `7`）；`v[0].x` 等路径指针自动解一层语义不变；**DAP 显示与 evaluate 的分工**：显示做只读自动解引用，evaluate 保持指针语义（诚实边界，已入证据/22 章）；
- `Vec<*const T>` 指向指针（`i64 **`）不在本轮（`scalar_pointee_name` 要求被指类型是标量；`i64 *` 不是标量 → 仍显示地址）；
- 不改变 DAP 协议结构/字段；不新增诊断码。

## 3. 实现（`crates/lanc/src/dap.rs`）

- 新增自由函数 `scalar_pointee_name(ty, aggregates, enums) -> Option<String>`：`pointee_type_of(ty)` 得被指类型，排除聚合/枚举（它们走 220 轮分支），仅当 `var_size(base)` 为标量尺寸时返回；
- 新增方法 `format_ptr_scalar_elem(eaddr, base) -> Option<String>`：读 8 字节指针；`0` → `"0x0000000000000000"`；否则按 `base` 尺寸读目标内存并 `format_scalar`（读失败 `?`；指针读取失败返回 `None` → 调用方 `?`）；
- `format_vec_elements`：在聚合/枚举 pointee 分支之后、普通标量分支之前加 `scalar_pointee_name` 分支（`Vec<...>` 与 `&[...]` 共用）；
- `aggregate_variables`（Locals 展开 `[i]` 子项）：在枚举/聚合分支后加 `scalar_pointee_name` 分支（值同摘要；无子 ref）；
- `dap.rs` 头注释、22 章 GAP-24 行更新；21 §224、本证据。

## 4. 回归（dap 30→31；全仓 1307→1308）

- `crates/lanc/tests/dap.rs::dap_derefs_scalar_pointer_vec_elements`（新；31 个 DAP 测试）：
  - 源：`a=7`、`b=3`、`p1=&a`、`p2=&b`、`pn=0usize as *const i64`；`Vec<*const i64>` push p1/p2/pn；`Vec<&i64>` push `&a`；`arr: [*const i64;2]`、`sl: &[*const i64]`；断点第 20 行；返回 16；
  - Locals 摘要：`v` → `Vec<i64 *> { ..., elems: [7, 3, 0x0000000000000000] }`；`vr` → `Vec<i64 *> { ..., elems: [7] }`；`sl` → `&[i64 *] { ..., elems: [7, 3] }`；
  - 展开 `v`：`[0]`=7、`[1]`=3、`[2]`=`0x0000000000000000`（type 均 `i64 *`）；展开 `sl`：`[0]`=7、`[1]`=3；
  - `evaluate v[0]` → `0x...`（type `i64 *`，仍指针）；`evaluate *v[0]` → `i64` `7`；
  - `continue` → exitCode 16；
- 既有 30 个 DAP 测试（含 `Vec<&String>`/`Vec<&Point>`/`Vec<&Enum>`、`Vec<String>`、`Vec<Point>`、`Vec<Msg>`、嵌套 Vec 等）全部通过；dap 30→**31**、全仓 1307→**1308**（checks 341、test_cmd 16、conformance 13 不变）；诊断码 99 不变。

## 5. 本地门 / 报告 / CI

- **本地门**（最终）：exit 0 / **1308** / 93 result 行 / 诊断码 99 / 全门 **883.3s**（本轮机器较慢；含 Linux musl 交叉 check 通过）；conformance 13 / 66.50s；探针 8 / 3.15s；DAP 31 / 3.98s；test_cmd 16 / 5.38s；checks 341 + 1 ignored / 159.31s；**门后孤儿 0**；clippy 0。
- **门小插曲**：首次门在 `cargo check (linux musl target)` 失败——新函数 `scalar_pointee_name` 用了 Windows-only 的 `BTreeMap`/`StructType`/`EnumType` 却缺 `#[cfg(windows)]`（本地 Windows 通过、Linux 交叉 check 抓到；485.2s）；补 `#[cfg(windows)]` 后 musl check 通过、重跑全门；首次失败门不计最终门。
- **报告**：首跑（`be134f1`）13 / 66.59s / 探针 3.06s / wall 73.22s；**收口重跑（`00a6bfd`）13 / 67.38s / 探针 3.13s / wall 74.22s**；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`00a6bfd` → release run `50288803958` **success**（`dev-latest` Linux full **173,549,851 B**，digest `sha256:bf4a46fe...` 与 `SHA256SUMS-linux` 一致）；CI run `50288803914` **success**（Windows 1308 项全过 + Ubuntu 绿）。

## 6. 仍没做（不假装）

- `Vec<*const *const T>`（指针的指针元素）不自动解引用（仍显示地址；`Vec<*const String>`? pointee String 是聚合 → 220 分支 `typed_value_at` 可能可读字符串内容，未专门验证）；`Vec<&[T]>` 已有（217）；
- `evaluate v[0]` 不自动解引用（与摘要不同；用 `*v[0]`）；`v[0].x` 对 `Vec<*const Point>` 未专门验证（路径指针自动解一层已有 231）；
- DAP 其余：`*p.f()`/方法调用、`(*p + 1)`、`*p + 1 + *q`、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、跨平台/裸机、`&mut str` 显示；
- 其它：`&Vec`/`&mut Vec`/数组/`&[T]` 切片、`&mut [T]` 可变切片、非 Copy 元素切片；`try_reserve`/`drain`/`retain`/`iter`、`&&Vec<T>` 下标；`lanc test` 字符串/聚合比较断言、断言宏/参数化/跨文件 fixture；`str` 写入/比较；聚合 `==`（OQ-22 禁止）；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
