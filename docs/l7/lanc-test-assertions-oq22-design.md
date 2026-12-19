# `lanc test` 断言设计门（OQ-22）：`String` 值 / 聚合 / 枚举 / 数组 / 切片 / `Vec` 断言（设计稿，2026-12-19）

> 修复 AI 第 294 轮（项目 152/160；续期窗口 22/30）**设计门**产出；**本轮不改编译器/core**。
> **状态（2026-12-19 用户/Lead 裁决）**：**A1+A2 已批准**；**并已实现并验证（修复 AI 296 实现 A1、297 实现 A2；见 §6 实现状态）**；不重开 OQ-22。
> 来源：待修 §3.2「`lanc test` 剩余项（设计门）」：`String`/聚合/枚举/数组/切片断言（OQ-22 禁止聚合 `==`，需设计；可考虑 `String`/`&String` 内容特判或 `assert_str_eq` 内建）；断言宏/格式化消息模板、参数化、跨文件 fixture。
> 基线：`docs/l6/lanc-test-*.md`（264–283）、`docs/l6/repair-283-lanc-test-help-and-gap-audit-2026-12-19.md`、`设计文档/06-类型系统与数据布局.md` §4.2（`==` 矩阵；**OQ-22 已决：聚合 `==` 禁止**，G-06-15 关闭）。
> 实测二进制：快照 `C:\tmp\man-origin-293`（`git archive HEAD`@`04df285`，含 R27）+ `CARGO_TARGET_DIR=C:\tmp\target-283` 的 `lanc.exe`；探针用例在 `C:\tmp\lt294\`。

## 0. 结论（给裁决者）

- **建议批准 Option A（分两步、可各自独立落地，均不重新打开 OQ-22）**：
  - **A1**：`assert_eq`/`assert_ne` 增加 **`String` 值**支持（按内容比较；失败消息引号打印两侧；不改变 `String` 的 move/借用语义；无新内建名）。
  - **A2**：`assert_eq`/`assert_ne` 增加 **元素为标量（整数/bool/char）的 `&[T]`/`&mut [T]`/`[T;N]`/`Vec<T>`** 支持（逐元素比较；失败消息给出长度或首个不同下标/两侧值；不比较填充字节、不比较浮点/引用/聚合；不新增 `==` 运算符）。
  - 聚合/枚举/嵌套结构：**v1 不加内置深比较**；文档化 helper 模式（字段逐一/`match` 分支/循环，实测可行）。
- **不做（v1 非目标，保留为测试框架/L10/外部 harness 议题）**：断言宏、格式化消息模板、参数化 `#[test(args)]`、跨文件 fixture/import、自动生成 `PartialEq`。
- **已裁决（2026-12-19 用户/Lead）：批准 A1+A2**（`String` 值断言 + 标量元素数组/切片/`Vec` 逐元素断言）；**不重开 OQ-22**；不做宏/参数化/fixture/深比较；实现排主线 core 窗口/修复 AI 续期，避开主线 WIP。**已实现：A1（296：`b99b585`+`44925c3`）、A2（297：`5d02d93`）——见 §6。**

## 1. 现状（已实现并实测）

`lanc test` 已有：`--list`/`--filter`/`--exact`/`--jobs`/`--timeout`/`--retry`/`--shuffle[=种子]`/`--fail-fast`/`--help`；多文件/目录递归发现；自动注入退出型 `#[panic_handler]`；失败时 stdout+stderr；`assert`（BI-26）、`assert_eq`/`assert_ne`（BI-27；第 203/219/230/233/240 轮起：标量 + `&str`/`&mut str` + `&String`/`&mut String` 内容比较，失败值带引号，可带第 3 参消息）。`test_cmd` 20/20。

**探针实测（`lanc test`，2026-12-19）**：

| 用例 | 结果 |
|---|---|
| `assert_eq(&s1, &s2)`（`&String`，内容） | ✅ 通过（内容相等）；失败消息 `assert_eq 失败: greet; left = "hi", right = "yo"`，exit 9 |
| `assert(string_eq(a, b))` / `string_eq_str(a, "hi")` / `str_eq("hi","hi")` | ✅ 通过 |
| 数组逐元素：`while i < 3 { assert_eq(a[i as usize], b[i as usize]) }` | ✅ 通过 |
| `Vec<i64>` 逐元素：`assert_eq(vec_len(a), vec_len(b))` + `i: u64` 循环 `assert_eq(a[i], b[i])` | ✅ 通过（`vec_len` 返回 `u64`；`i` 需 `u64`） |
| `assert_eq(a, b)`，`a/b: String` | ❌ `E-UNSUPPORTED`（“支持同类型标量…或 `&str`/`&mut str`，却得到 `String`”；help 指向 `assert_eq(&x, &y)`/`string_eq`） |
| `assert_eq(a, b)`，`Vec<i64>` / `[i64; 2]` / `struct P` | ❌ `E-UNSUPPORTED`（同上，类型为 `Vec<i64>`/`[i64; 2]`/`P`） |
| `assert_eq(x, y)`，`x/y: &[i64]` | ❌ `E-UNSUPPORTED`（`&[i64]`） |
| `let x: &[i64] = &a`（`a: [i64; 2]`） | ❌ `E-TYPE-MISMATCH`：Man 不做隐式转换（`&[i64; 2]` ≠ `&[i64]`）——写切片/数组断言的注意点 |
| `vec_push(a, x)` 但 `a` 未 `let mut` | ❌ `E-TYPE-MISMATCH`（第一参必须是可变地点）——测试写法注意点 |

**规范约束**：`06` §4.2 / OQ-22 / G-06-15：`==`/`!=` 只允许标量/裸指针/引用/函数指针；**聚合/字符串/枚举/切片 `E-TYPE-MISMATCH`**；`&str`/`&mut str` 内容相等是 239 轮的特殊处理（`@__man_str_eq`）；`string_eq`/`string_eq_str`/`str_eq` 为既有内建替代（`assert(string_eq(...))`）。**断言内建（`assert_eq` 等）不是 `==` 运算符**——扩展它们不等于重新开放聚合 `==`。

## 2. 目标 / 非目标

**目标**
1. 让最常见的测试对象（`String` 值、标量数组/切片/`Vec`）有多带可读失败信息的断言，减少用户手写循环与 `assert(cond)` 无值信息。
2. **不重开 OQ-22**：不新增数组/切片/`Vec`/聚合的 `==`/`!=` 运算符；不改变既有 `E-TYPE-MISMATCH` 判定。
3. 不改变运行时语义/布局/ABI/稳定性；不影响 freestanding 目标（断言消息本来只在 host 打印）；不新增诊断码（仍 100）。
4. 归修复 AI 的 `lanc test` 域；实现时避开主线 core WIP 窗口。

**非目标（v1；需要另立测试框架设计/L10/外部 harness）**
- 断言宏（`assert_eq!` 风格）、格式化消息模板（`"x={}"` 插值）。
- 参数化（`#[test(args)]`/case 表）、跨文件 fixture/import、setup/teardown、shuffle 以外排序策略。
- 聚合/枚举/嵌套结构的通用深比较（含填充字节、浮点 NaN/-0.0、引用/指针身份、`String`/`Vec` 字段递归比较）。
- 自动派生/生成相等函数。

## 3. 选项与权衡

### Option A（推荐）：受控的断言内建扩展（测试专用语义，`==` 不变）

**A1 `String` 值断言**
- `assert_eq(s1, s2)` / `assert_ne(s1, s2)`（`s1/s2: String`；第 3 参消息同现状）：按**内容**比较；不 move `String`（只读 ptr/len）；失败消息引号打印两侧内容（与 `&String` 一致）：`assert_eq 失败: left = "hi", right = "yo"`。
- 与 `&String` 规则统一：`String` 与 `&String` 混用？**拒绝**（与现有 `&String` 与 `&str` 混用一致：`E-TYPE-MISMATCH`）；`String` 与 `&str` 混用拒绝；仍可用 `assert(string_eq_str(s, "x"))`。
- 说明：`assert_eq(&s1, &s2)` 已可用；A1 只是去掉 `&` 的便利，价值中等但实现小、语义清晰。

**A2 标量元素的数组/切片/`Vec` 断言**
- 支持类型：`[T; N]` 值、`&[T]`/`&mut [T]`、`Vec<T>`，其中 `T ∈ {i8,i16,i32,i64,u8,u16,u32,u64,bool,char}`（标量；**不含** f32/f64——NaN/-0.0 语义需另定；不含引用/指针/聚合/`String`）。
- 语义：仅当两侧**同类型族且元素类型一致**；`assert_eq` 判长度相等 + 逐元素 `==`；`assert_ne` 判“不相等（长度不同或任一元素不同）”；`&str` 元素不纳入（按内容比较需另定，可二期）。
- 失败消息（host；freestanding 不打印，保持现状）：
  - 长度不同：`assert_eq 失败: left.len() = 2, right.len() = 3`；
  - 首差：`assert_eq 失败: left[2] = 7, right[2] = 9`（带消息时前置 `msg; `，与现状格式一致）；`assert_ne` 相等时：`assert_ne 失败: left.len() = 2`（或截断展示前 8 个元素，明确截断标记）。
- 实现约束：`Vec<T>` 只读 `len`+元素（不 move、不消费；不要求 `let mut`）；`[T; N]` 值按值传参可能复制（N 大时成本）→ 建议同时接受 `&[T; N]` 并文档建议传引用；不新增 `==` 运算符。**实际实现（297）：`&[T; N]` 未接受（仍 `E-UNSUPPORTED`；用数组值或 `a[..]`/`a[0..n]` 切片）——见 §6 差异。**
- 无新内建名（仍 `assert_eq`/`assert_ne`），BI 表不变；`E-UNSUPPORTED` 文案更新（列出新增支持类型）。

### Option B：扩展 `==` 到聚合/切片（**不推荐**，违反 OQ-22）
- 需定义填充字节、浮点 NaN、引用身份、`String`/`Vec` 深比较、枚举 payload 等；与 06 §4.2 冻结结论冲突；会波及 codegen/常量折叠/借用；收益与风险不成比例。**拒绝**。

### Option C：`lanc test` 自动注入 Man prelude 辅助函数
- 如注入 `fn assert_str_eq(a: &str, b: &str)`、`fn assert_slice_eq_i64(a: &[i64], b: &[i64])`；不改编译器内建，但：
  - helper 名进入用户命名空间（遮蔽/冲突/诊断归属）；失败信息弱（`assert(cond)` 无值）；`Vec<T>` 泛型 helper 写不了（无用户泛型）；`&[T]` 参数与数组引用不隐式转换（实测）→ 用户仍要显式转换；每个测试文件编译前注入源码需设计（测试框架）。
  - 可作为 A 的补充/二期，不适合作为唯一方案。

### Option D：测试框架层（参数化/宏/fixture/外部 harness）
- 宏/L10 非当前 1.0；参数化与 fixture 可由外部 harness 或 `lanc test` 后续框架设计承担；**不阻塞**断言本身。
- 现状已可覆盖部分需求：多个 `#[test]` 函数 + `--filter`；单文件内 helper 函数；`--retry/--shuffle/--jobs/--timeout`。

### 聚合/枚举/结构体的做法（v1 文档化，不做内置）
- 结构体：逐字段 `assert_eq(a.x, b.x)`（或先比 `assert_eq` 各标量字段；`String` 字段用 A1/`&` 写法）；`assert(cond)` 组合。
- 枚举：`match (a, b) { ... }` 分支配对后对 payload 用标量断言；不匹配/ payload 不同 → `assert(false, "...")` 或 `assert(cond)`。
- 数组/切片/`Vec`：A2 落地前用实测可行的循环（`i: u64` + `vec_len`；数组用 `i as usize`）；或 `vec_contains`/`vec_position` 辅助检查。
- 这些写法已在 §1 探针中实测通过（数组/Vec/`String`）。

## 4. 推荐方案与验收（若批准）

**推荐：A1 + A2**（v1 断言收口；A3 文档化 helper 模式；B/C/D 不做或后置）。

**验收（批准后实现、归 `lanc test` 域，需避开主线 core WIP）**
1. `crates/lanc/tests/test_cmd.rs` 新用例：
   - `String` 值：相等通过；不等失败消息 `left = "…", right = "…"`+带消息；`assert_ne` 相等失败；混用 `String`/`&str`/`&String` 报 `E-TYPE-MISMATCH`；`String` 之后仍可用（不 move）。
   - 数组/切片/`Vec`（`i64`/`u8`/`bool`/`char` 至少）：相等/长度不同/首差（含下标与两侧值）/空/单元素/`assert_ne`；`Vec` 不 move（断言后仍 `vec_len`/可 push 若 `let mut`）；`&[T; N]` 与 `[T; N]` 两种实参；元素类型不一致/不支持元素（f64/引用/聚合/`String`）仍 `E-UNSUPPORTED` 或 `E-TYPE-MISMATCH` 且文案准确。
   - 回归：`assert_eq` 标量/`&str`/`&String` 行为与消息不变；`--check` 编译期即可判类型；`test_cmd` 20→N 全过。
2. 诊断：不新增诊断码（仍 100）；`E-UNSUPPORTED` help 文案更新；BI 表不变（无新内建名）——若决定加 `assert_str_eq` 等则需 BI/03/18 同步（**本设计不要求**）。
3. 文档：`lanc test --help` 断言说明行、`docs/l6/lanc-test-assertions-*.md` 证据、`06` §4.2 备注（“断言内建 ≠ `==`；A2 仅测试断言标量元素”）；待修条更新。
4. 验证：定向 `cargo test -p lanc --test test_cmd` + `--check` 探针 + 失败消息实测；全量门由主线收口时复跑；CI/release 正常。

**实现草图（批准后；预计 1 个 core 改动窗口 + 1 个测试/文档窗口）**
- `crates/l-hir/src/check.rs`：`AssertEq`/`AssertNe` 的类型判定扩为“标量 / `&str` 族 / `String` 值（A1）/ 标量元素数组·切片·`Vec`（A2）”；新增 helper 判元素类型；错误文案/help 更新。
- `crates/l-mir/src/lower.rs`：`AssertEq`/`AssertNe` 分支按类型生成：A1 复用 `@__man_str_eq`（读 `String` 的 ptr/len）；A2 生成/调用逐元素比较（建议在 `l-codegen-llvm` emit 一个 `@__man_assert_*` 或直接内联循环；需与主线确认避免与 MIR 验证器/借用/移动分析冲突——只读操作数，不 move）。
- `crates/l-codegen-llvm/src/emit.rs`：比较循环/失败消息（下标、长度、截断策略；host 打印；freestanding 不打印保持）。
- 风险：core 与主线 WIP 冲突（需等窗口）；数组按值传参复制成本；消息缓冲/无堆约束（host 可分配；freestanding 不打印）；`Vec<T>` 索引读不 move；`u64`/`usize` 下标类型；`char` 比较、`bool` 打印；与 `--check`/常量折叠/借用检查的交互（只读）。

## 5. 决策记录

- 2026-12-19 修复 AI 294：出设计稿（本文件）；**未改 core**；建议 **A1+A2**，聚合/枚举/宏/参数化/fixture 维持 v1 非目标/文档化 helper。
- **2026-12-19 用户/Lead 裁决：批准 A1+A2**；修复 AI 294 负责后续实现/验收，排主线 core 窗口或修复 AI 续期，避开主线 WIP；范围仅 A1+A2，不重开 OQ-22、不新增 `==`/内建名/诊断码；宏/参数化/fixture/深比较维持 v1 非目标。
- 现状可立即使用（无需批准）：`assert_eq(&s1, &s2, "msg")`、`assert(string_eq(...))`、数组/`Vec`/字段逐一 `assert_eq` 循环（§1 实测通过）。
- **2026-12-19 实现（修复 AI 296/297）**：A1 落 `b99b585`（+`44925c3` 适配 checks 旧负例）；A2 落 `5d02d93`（基于 R31 收口 `3203e52`）；证据 `docs/l6/repair-296-lanc-test-a1-string-assert-2026-12-19.md`、`docs/l6/repair-297-lanc-test-a2-sequences-2026-12-19.md`。实现与设计草图差异、验收实测见 §6。

## 6. 实现状态（2026-12-19，A1/A2 已落地）

**A1（296：`b99b585` + `44925c3`）**
- 仅改 `crates/l-hir/src/check.rs`（未动 MIR/codegen/诊断码/`==`）：新增 `coerce_string_value_arg_to_str_ref` —— 把 `String` 值实参改写为 `Unary{Ref(arg)}`（`&String`）→ 既有 `coerce_ref_string_to_str` → `StrFromString`（`&str` 视图）；`AssertEq`/`AssertNe` 加 `else if TyData::String` 分支，两侧都改写后 `t=&str`，复用 240 轮 `StrEq` 比较与引号 `FormatPart::Str` 失败消息。**不是**设计草图说的直接复用 `@__man_str_eq`（走既有 `&str` 断言语义更小改动）。
- 语义：按内容比较、失败引号打印、**不 move**（`&s` 借用只覆盖断言语句；断言后仍可用/移动/再断言；临时值 `assert_eq(string_from("hi"), string_from("hi"))` 可用）；混用 `String` 与 `&String`/`&str` 仍 `E-TYPE-MISMATCH`；`==` 不变、OQ-22 不重开；无新内建/诊断码。
- 测试：`test_cmd` +1 `lanc_test_assert_string_values_content_and_messages`（20→21）；`checks` 240 轮旧负例适配（`44925c3`；String 值改按内容通过 + 混用仍拒）；`test_cmd` 21/21、`checks` 363/1 ignored、clippy/fmt 0；CI `44925c3` success。

**A2（297：`5d02d93`）**
- 实现方式：新增 MIR `Rvalue::AssertSeq { a, b, elem, len: Option<u64>, is_vec, want_eq, msg, ret }`（返回 bool 通过）+ `crates/l-hir/src/check.rs`/`l-mir/lower.rs` 同口径 `assert_seq_info`；lower 生成 `pass = AssertSeq; SwitchInt(pass,[1→next], else→fail: Panic; Unreachable)`；`mir/print/verify/dce/l-borrow(check_reads+collect_operands+collect_refs)/move_check` 补臂（读 a/b/msg；不 move/不写；`is_pure=false`）；`l-codegen-llvm/emit.rs`：`need_assert_seq` 扫描（host 联动 print/fmt；freestanding 不发）+ `emit_assert_seq_helper`（`@__man_as_pval`/`@__man_as_ext`/`@__man_as_pmsg` + `@__man_assert_seq`：长度比较 + 1/2/4/8 字节元素加载 + 首差/全等分支；host 打印、freestanding 只比较不打印）+ `Rvalue::AssertSeq` arm（数组值落 alloca 取首元素指针+常量 N；切片 `{i8*,i64}`；Vec `{ptr,i64,i64}` 前两字段；msg `{i8*,i64}`）。**不是**设计草图说的在 emit 里加 `@__man_assert_*` 直接比较（需要 MIR 表达比较结果/失败分支；采用 `Rvalue::AssertSeq` + host helper）。
- 支持元素：`T ∈ {i8,i16,i32,i64,u8,u16,u32,u64,bool,char}`；`[T;N]` 值、`&[T]`/`&mut [T]`、`Vec<T>`；两侧同类型（`[T;N]` vs `[T;M]` N≠M → `E-TYPE-MISMATCH`，不是运行期长度消息；数组 vs Vec/切片 → `E-TYPE-MISMATCH`）。
- 失败消息（host；实测）：`assert_eq 失败: [msg; ]left.len() = A, right.len() = B` / `left[i] = A, right[i] = B`；`assert_ne 失败: [msg; ]left.len() = N, all elements equal`；bool→`true`/`false`、char→码位十进制、整数按 signed/unsigned。**`assert_ne` 相等消息**实际为 `left.len() = N, all elements equal`（设计草图写 `left.len() = 2` 或截断展示前 8 元素——实际选择明确 `all elements equal`，不截断）。
- **`&[T; N]` 未接受**（设计草图建议接受）：仍 `E-UNSUPPORTED`；用数组值或 `a[..]`/`a[0..n]` 切片；f32/f64、引用/指针、聚合/enum、`String`、嵌套数组、`Vec<String>` 均 `E-UNSUPPORTED`。
- 测试：`test_cmd` +1 `lanc_test_assert_sequences_scalar_elements`（21→22）；`checks` 363/1 ignored；`test_cmd` 22/22；freestanding 数组断言 boot 镜像可构建（IR 无 print/fmt 引用）；证据 `repair-297-...`；CI `5d02d93` success。

**未变**：断言宏、格式化消息模板、参数化、跨文件 fixture、聚合/枚举深比较、`==` 聚合/切片扩展——仍为 v1 非目标；`assert_eq(&s1,&s2)`、`assert(string_eq(...))`、循环 helper 仍可立即使用。
