# `String` 容量/清空内建（`string_capacity` / `string_reserve` / `string_try_reserve` / `string_clear`）（2026-12-18，第 252 轮）

> 用户 2026-12-18“继续。直接开30轮。每轮结束后自动下一轮” → 续期 100→130；第 252 轮 = 110/130；目标 10/30。
> 按待修清单 / 100 轮审计 §6“`String` reserve/try_reserve（与 245 轮 `vec_try_reserve` 同批）”补；顺带补 `string_capacity`（让容量可观察/可测）与 `string_clear`。

## 1. 语义（4 个内建）

| 内建 | 签名 | 行为 |
|---|---|---|
| `string_capacity(s)` | `String -> usize` | 读 `cap`（`{ptr,len,cap}` 第 3 字段）；只读、不分配；`&mut s` 活着时读 `s` 报 `E-BORROW-CONFLICT` |
| `string_reserve(s, additional)` | `(String 可变地点, usize) -> ()` | 保证 `cap >= len + additional`；`len + additional` 溢出 → panic；容量够 → 不分配；不足 → `newcap = max(4, need, cap*2)`（`cap*2` 溢出则取 need）`malloc + memcpy + free`；malloc 失败 → panic |
| `string_try_reserve(s, additional)` | `(String 可变地点, usize) -> bool` | 像 reserve 但**不 panic**：溢出 / malloc 失败 → `false` 且 **String 内容与容量不变**；已够或扩容成功 → `true` |
| `string_clear(s)` | `(String 可变地点) -> ()` | `len = 0`（保留容量、不分配）；之后可继续 `string_push_str` |

- 例（运行输出）：`c0=5`（`string_new`+`push_str("hello")` → cap 5）、`string_reserve(s, 100usize)` → `c1=105`（need=5+100）、`l1=5`；`t="abc"`：`string_try_reserve(t, 50)` → `ok1=true`、`c2=53`；`try_reserve(t, 18446744073709551615)` → `ok2=false`、`c2b=53`（不变）；`try_reserve(t, 1000000)` → `ok3=true`、`c3=1000003`；`string_clear(t)` → `l2=0`、`c4=1000003`（容量保留）；再 `push_str(t, "x")` → `l3=1`；`a=101`；
- `string_reserve(s, 18446744073709551615usize)`（溢出）→ panic exit 9；
- **写 String 地点走借用检查**（与 250 轮 `string_push_str` 同规则）：`let t = s[1..4]; string_clear(s)`、`let t: &str = (&s) as &str; string_reserve(s, 10)`、`let t = s[1..4]; let ok = string_try_reserve(s, 10)` 均 `E-BORROW-CONFLICT`；`let r: &mut String = &mut s; string_capacity(s)` 也冲突（读）；
- **`s` 须可变地点**（`let mut s`；`&mut String` 局部？`string_clear(r)` 的 `r: &mut String` 类型不是 String → 类型错）；不可变 `let s` → `E-TYPE-MISMATCH`“要修改字符串，第一参/参数必须是可变地点（`let mut s`）”；
- 参数类型：`additional` 须 `usize`（`5i64` → `E-TYPE-MISMATCH`“需要 `u64`，却得到 `i64`”）；`string_clear(1i64)` → “参数必须是 `String`”；`string_capacity(&s)` → “需要 `String`，却得到 `&String`”；元数错 → `E-CALL-ARITY`；
- **效果**：`string_reserve`/`string_try_reserve` 计入“可能分配”（CS 内 `E-CS-EFFECT`、`#[no_alloc]` 拒绝）；`string_clear`/`string_capacity` 不分配（CS 内允许）；
- 失败语义：`string_reserve` 溢出/OOM → `l.panic()`（有定义失败）；`string_try_reserve` 失败不改变 `s` 的 ptr/len/cap（可继续使用）。

## 2. 实现

- **HIR**：`StringBuiltin` 新增 `Reserve`/`TryReserve`/`Clear`/`Capacity`（`hir.rs`）；`resolve.rs` 名字映射；`check.rs` 四个臂（类型/可变地点/`usize` 参数/返回 `unit`/`bool`/`usize`/元数错误）；
- **MIR**：`Rvalue::StringReserve { string: Place, additional: Operand, ret }`、`StringTryReserve`、`StringClear { string, ret }`、`StringCapacity { value: Operand, ret }`；`lower.rs` 映射（reserve/clear 用 `lower_place(&args[0])`；capacity 用 `lowered.first()`）；
- **codegen（`emit.rs`）**：新 helper `@__man_string_reserve(ptr %s, i64 %add)` 与 `@__man_string_try_reserve(ptr %s, i64 %add) -> i1`（按 `cap`/`len` 倍增规则；`%len+%add` 用 `xor -1` 溢出检查；`malloc` null；`malloc + memcpy + free`；只在用到时发射——`need_str_reserve`/`need_str_try_reserve` 扫描）；`StringCapacity` 取 `{i8*,i64,i64}` 第 3 字段（`extractvalue ..., 2`）；`StringClear` 内联 `store i64 0` 到 `s+8`；`StringReserve`/`StringClear` 返回 void、`StringTryReserve` 返回 i1（与 `VecTryReserve` 同约定）；
- **借用（`l-borrow/check.rs`）**：`StringReserve`/`StringTryReserve` → `check_write_place(string)` + 读 `additional`；`StringClear` → `check_write_place(string)`；`StringCapacity` 按 `StringLen` 读操作数；`StringReserve/TryReserve` 出现在 `collect_refs`/读操作数列表（操作数中的 `&` 借用照常登记）；`move_check`/`dce` 同步（reserve 标 write、clear 标 write、capacity 纯读、三者非纯）；
- **效果（`verify.rs` `alloc_usage`）**：`StringReserve`/`StringTryReserve` → “可能分配”；`StringClear`/`StringCapacity` 不列入；
- **print/verify**：MIR 打印 `string_reserve(s, n)`/`string_try_reserve(s, n)`/`string_clear(s)`/`string_capacity(s)`；`rvalue_ty`/used locals 同步；
- 文档：13 章 §13.3.5 现状提示（252 段）、10 章借用补充、手册内建段。

## 3. 回归（checks 352→353；全仓 1322→1323）

- 新 `checks.rs::string_capacity_reserve_clear_run_and_borrow`：
  - 运行程序 → **`c0=5 c1=105 l1=5 c2=53 c2b=53 c3=1000003 l2=0 c4=1000003 l3=1 a=101`**（exit 0）；
  - `string_reserve` 溢出 → exit 9；
  - 借用冲突 4 例：`clear` 时 `s[1..4]` 切片活着、`reserve` 时 `(&s) as &str` 活着、`try_reserve` 时切片活着、`capacity` 时 `&mut s` 活着 → `E-BORROW-CONFLICT`；
  - 负例 8 例：`clear`/`reserve`/`try_reserve` 不可变 `let s` → `E-TYPE-MISMATCH`“可变地点”；`reserve(s, 5i64)` → “需要 `u64`，却得到 `i64`”；`string_clear(1i64)` → “参数必须是 `String`”；`string_capacity(&s)` → “却得到 `&String`”；`string_try_reserve(s)` / `string_capacity(s, 1)` → `E-CALL-ARITY`；
- 既有 352 checks 全过；checks 352→**353**、全仓 1322→**1323**；test_cmd 18、dap 32、conformance 13 不变；诊断码 99 不变（无新诊断码）。

## 4. 本地门 / 报告 / CI

- **本地门**：exit 0 / **1323** / 93 行 / 诊断码 99 / 全门 **427.3s**（含 Linux musl 交叉 check）；conformance 13 / 60.83s；探针 8 / 2.59s；DAP 32 / 4.66s；test_cmd 18 / 4.78s；checks 353+1 ignored / 159.36s；**门后孤儿 0**；clippy 0；**一次通过（无首次门失败）**。
- **报告**：首跑（`7fa88d0`）13 / 60.39s / 探针 2.60s / wall 65.91s；**收口重跑（`bdf33f0`）13 / 55.55s / 探针 2.59s / wall 60.82s**（以 `conformance-report.json` 为准：commit=`bdf33f0`）；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`bdf33f0` → release run `50352287156` **success**（`dev-latest` Linux full **173,569,518 B**，digest `sha256:1f41e871...` 与 `SHA256SUMS-linux` 一致）；CI run `50352287091` **success**（Windows 1323 项全过 + Ubuntu 绿）。

## 5. 仍没做（不假装）

- `string_push_char`（`char` 追加）、`string_pop`/`string_truncate`/`string_shrink_to_fit`（String 缩容）、`string_insert`/`string_remove`、`&mut String` 写穿（`string_clear(r)` 其中 `r: &mut String` 类型不接受——内建第一参须 `String` 地点；要写 `string_clear(*r)`？`*r` 是 place 吗？未测/不支持）；
- `String` 排序、`&[T]`/结构体排序；`str` 的 `Hash`/`match`、按字符迭代/`find`/`split`/`trim`、`sort`/`min`/`max`；
- `Vec`/`String` 的 OOM 注入/allocator 注入/`Region`/`PlatformSpec`（`string_try_reserve` 只覆盖超出容量与 malloc 失败路径的返回约定；真实 OOM 路径仍未强制触发）；
- `&mut vec[i]`/`&mut a[i]` 单元素可变引用；`&mut String`/`&mut str`/`String` 切片写穿；`&mut [T] as &[T]`；`drain`/`retain`/`vec_iter`/`try_with_capacity`；
- `lanc test` 剩余（`String`/聚合断言、断言宏、参数化、跨文件 fixture、`--retry`、`--fail-fast` 并行不取消在跑）；DAP 剩余（`*p.f()`、`*p + 1.5`、`Vec<*const *const T>`、`Vec` 元素参与链式表达式、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、跨平台/裸机）；`Use(copy r)` 引用复制不传播；`char` `Hash`/`match`/移位右侧；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
