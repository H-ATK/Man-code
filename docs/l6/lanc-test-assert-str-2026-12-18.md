# `assert_eq`/`assert_ne` 支持 `&str`/`&mut str` 内容断言（2026-12-18，第 240 轮）

> 用户 2026-12-18“继续。并每轮结束后自动下一轮。优先修理待修清单任务”；续期 90→100。
> 第 240 轮（项目 98/100；目标 8/10）按待修清单 `lanc test` 剩余“字符串比较断言”补：
> 239 轮 `&str` 已按内容 `==`；本轮把 **`assert_eq`/`assert_ne`** 扩到 `&str`/`&mut str`（含 `&String` 两侧隐式转 `&str`），
> 失败消息里字符串两侧值**带引号**打印；`String` 值/聚合/枚举仍拒绝（聚合 `==` OQ-22 禁止）。

## 1. 语义

- **`assert_eq(a, b[, msg])` / `assert_ne(a, b[, msg])`** 两侧现支持：
  - 标量（整数/浮点/bool/char，203/233 起，行为不变）；
  - **`&str`/`&mut str`（第 240 轮起）**：按**内容**比较（`!=` 即 `!StrEq`；`assert_ne` 用 `StrEq` 直接判是否相等）；两侧类型须相同（`&str` 与 `&mut str` 混用仍 `E-TYPE-MISMATCH`“两侧”）；
  - **`&String`/`&mut String` 两侧（第 240 轮起）**：隐式转 `&str` 后按内容比较（`assert_eq(&x, &y)`；一 `&String` 一 `&str` 混用仍类型不一致报错）；
- **失败消息**（host 目标）：字符串两侧值带双引号：
  - `assert_eq 失败: left = "hi", right = "yo"` / 带消息 `assert_eq 失败: greet; left = "hi", right = "yo"`；
  - `assert_ne 失败: left = "hi", right = "hi"` / 带消息同理；
  - 标量消息格式不变（219/230/233）；freestanding 不打印（原行为）；
- **仍拒绝**：`String` 值（`assert_eq(x, y)`，`E-UNSUPPORTED`，help 提示 `assert_eq(&x, &y)` 或 `assert(string_eq(x, y))`）；聚合/枚举/数组/切片等非标量非 `&str`（`E-UNSUPPORTED`）；聚合 `==` 仍 OQ-22 禁止；
- 返回 `()`；仍需 `#[panic_handler]`；`assert_eq`/`assert_ne` 可在 `#[test]`/普通函数用；用户可同名遮蔽（不新增内建/诊断码，BI 仍 28）。

## 2. 实现

- **`crates/l-hir/src/check.rs`** 两个臂（`Callee::AssertEq`/`AssertNe`）：
  - infer 两侧并同型校验后：若 `t` 为 `Ref{String}`（`&String`/`&mut String`）→ `coerce_ref_string_to_str(args[0/1], &str)`，`t` 改为 `&str`；
  - 可比较判定 = 标量 **或** `Ref{Str}`（`&str`/`&mut str`）；否则 `E-UNSUPPORTED`，文案改为“支持同类型标量…或 `&str`/`&mut str`，却得到 …”，help 指向 `&String` 写法/`string_eq`/`assert(cond)`；
  - 可选第 3 参 `msg: &str` 逻辑不变；
- **`crates/l-mir/src/lower.rs`**：
  - `HirCallee::AssertEq`：`is_str_ref`（`arg_ty` 为 `Ref{Str}`）→ `eq = Rvalue::StrEq { a, b, ret: bool }`、`ne = Binary Ne (Copy(eq), Constant(Bool(true)))`；否则原 `ne = Binary Ne (a, b)`；switch 不变；
  - `HirCallee::AssertNe`：`is_str_ref` → `eq = Rvalue::StrEq`；否则原 `eq = Binary Eq`；
  - `assert_cmp_failure_parts`：`ty` 为 `Ref{Str}` 时两侧值用 `FormatPart::Str(operand)` 并前后加 `"` 字面量；标量走原 `assert_eq_value_part`；
- **文档**：03 章 BI-27/BI-28 行（支持 `&str`/`&mut str` 内容断言、`&String` 隐式、带引号失败消息；仍无 `String` 值/聚合断言）；手册附录 C BI-27/BI-28 与 `lanc test` 行；21 §226、本证据。

## 3. 回归（checks 342→343；test_cmd 16→17；全仓 1309→1311）

- `crates/lanc/tests/checks.rs::assert_eq_assert_ne_support_str_refs`（新）：
  - 通过：`a="hi"`、`b="hi"`、`c="yo"`；`assert_eq(a,b)`、`assert_eq(a,b,"same")`、`assert_ne(a,c)`、`assert_ne(a,c,"diff")`、`assert_eq(&x,&y)`（`&String`）、`&mut str` 两 `"zz"` `assert_eq`、`assert_ne(a,c,"ok")` → exit 0；
  - 失败：`assert_eq(a,c,"greet")` → exit 9 + 输出 `assert_eq 失败: greet; left = "hi", right = "yo"`；`assert_ne(a,b)` → exit 9 + `assert_ne 失败: left = "hi", right = "hi"`；
  - 负例：`assert_eq(string_from("a"), string_from("a"))` → `E-UNSUPPORTED` + “`String`”；
- `crates/lanc/tests/test_cmd.rs::lanc_test_assert_str_refs_report_pass_and_fail`（新；17 个 test_cmd 测试）：
  - `#[test]` 文件：`pass_str`（&str &String &mut str 断言）→ `ok`；`fail_str_eq`/`fail_str_ne` → `FAILED (exit 9)`；stdout 含 `assert_eq 失败: greet; left = "hi", right = "yo"`、`assert_ne 失败: left = "hi", right = "hi"`；通过的 `same`/`diff` 不打印；`test result: FAILED. 1 passed; 2 failed`；
- 手工探针：`assert_str.man`（成功 exit 0）、`assert_str_bad.man`（exit 9 + 带引号消息）、`assert_str_bad2.man`（exit 9 + 带引号消息）；
- 既有 checks 342 / test_cmd 16 / 全仓 1309 全过；checks 342→**343**、test_cmd 16→**17**、全仓 1309→**1311**；dap 31、conformance 13 不变；诊断码 99 不变；BI 仍 28。

## 4. 本地门 / 报告 / CI

- **本地门**：exit 0 / **1311** / 93 result 行 / 诊断码 99 / 全门 **673.7s**（含 Linux musl 交叉 check）；conformance 13 / 94.35s；探针 8 / 3.05s；DAP 31 / 12.09s；test_cmd 17 / 12.01s；checks 343 + 1 ignored / 162.95s；**门后孤儿 0**；clippy 0；无门失败。
- **报告**：首跑（`e494bc1`）13 / 107.49s / 探针 3.10s / wall 113.76s；**收口重跑（`d76a69a`）13 / 107.87s / 探针 3.12s / wall 114.60s**；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`d76a69a` → release run `50297512508` **success**（`dev-latest` Linux full **173,553,678 B**，digest `sha256:3051a1d9...` 与 `SHA256SUMS-linux` 一致）；CI run `50297512468` **success**（Windows 1311 项全过 + Ubuntu 绿）。

## 5. 仍没做（不假装）

- `String` 值断言（`assert_eq(x, y)`；用 `assert_eq(&x, &y)` 或 `assert(string_eq(x, y))`）；聚合/枚举/数组/切片断言（OQ-22 聚合 `==` 禁止；用 `assert(cond)` 组合/逐字段）；`assert_eq` `&String` 与 `&str` 混用（先统一成 `&str` 字面量）；
- 断言宏/格式化消息模板、参数化测试、跨文件 fixture、`--fail-fast`、用户自写 `loop {}` 仍等超时；
- 其它待修：`&Vec`/`&mut Vec`/数组/`&[T]` 切片、`&mut [T]` 可变切片/写穿；`try_reserve`/`drain`/`retain`/`iter`、`&&Vec<T>` 下标；DAP 剩余（`Vec<*const *const T>`、`*p.f()`、`(*p + 1)`、`*p + 1 + *q`、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、跨平台/裸机）；`String == String`/`&String == &String` 地址比较/`&[T]`/`&dyn` 内容比较（239 已明确报错）；`str` 排序比较/切片、`Hash`/`match` on `&str`；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
