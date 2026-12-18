# `assert` / `assert_eq` 自定义消息（2026-12-18，第 230 轮）

> 待修清单 `lanc test` 剩余项“断言失败消息/自定义消息”。第 219 轮已让 `assert_eq` 失败打印两侧值；
> 本轮补**可选 `&str` 自定义消息**：`assert(cond, msg)` 与 `assert_eq(a, b, msg)`，host 目标失败时先打印消息再 panic。
> 不是断言宏；`assert_ne` 未做。

## 1. 语义

- `assert(cond)`（不变）：`cond: bool`；假 → panic（`#[panic_handler]`）；1 参时 **不打印**任何消息（保持既有行为）。
- `assert(cond, msg)`（新）：`cond: bool`；`msg: &str`（`&String`/`&mut String` 隐式转 `&str`；其它类型 → `E-TYPE-MISMATCH` “`assert` 的消息需要 `&str`”）；**真 → 继续、不打印**；**假 → host 目标先打印 `assert 失败: <msg>\n` 再 panic**；freestanding 目标不打印（与原行为一致，不引 libc/stdout）。
- `assert_eq(a, b, msg)`（新）：两侧仍须同类型标量；`msg: &str`（同上隐式强转/类型错误）；相等**不打印**；不等 → host 先打印 `assert_eq 失败: <msg>; left = <a>, right = <b>\n` 再 panic；freestanding 不打印。
- 2 参 `assert_eq(a, b)` 失败格式**不变**：`assert_eq 失败: left = <a>, right = <b>\n`（第 219 轮既有测试不变）。
- 参数个数：`assert` 只接受 1 或 2 个；`assert_eq` 只接受 2 或 3 个；否则 `E-CALL-ARITY`（消息保留 “需要 2 个参数” 措辞，兼容既有断言）。
- 消息只支持 `&str`（字面量/`&s`/`&mut s` 强转/已有 `&str` 变量）；不支持 `String` 所有权直接传入（需 `&s`）、不支持格式插值（需要格式化请先 `format`/`string_from` 生成 `String` 再 `&s`）。
- 仍是普通内建函数（BI-26/BI-27），可在 `#[test]` 与普通函数中用；不引入宏/新关键字。

## 2. 实现

- `crates/l-hir/src/check.rs`：
  - `Callee::Assert`：arity 1/2；第 2 参用 `infer(Some(&str))` + `coerce_ref_string_to_str` + `expect(..., "`assert` 的消息")`；
  - `Callee::AssertEq`：arity 2/3；第 3 参同上（“`assert_eq` 的消息”）；
  - 既有错误文案保留（`E-WRONG-ARITY` → 渲染为 `E-CALL-ARITY`；“需要 2 个参数” 子串仍在）。
- `crates/l-mir/src/lower.rs`：
  - `assert_eq_failure_parts(a, b, ty, msg: Option<Operand>)`：`Some(m)` → `assert_eq 失败: ` + `FormatPart::Str(m)` + `; left = ` + 值 + `, right = ` + 值；`None` → 原格式；
  - `assert_failure_parts(msg)`：`assert 失败: ` + `Str(msg)` + `\n`；
  - `HirCallee::Assert`：有消息时自建 fail/next 块（`SwitchInt` 真→next、否则 fail；fail 内 host 打印 + `Panic` + `Unreachable`；空 `StorageLive` 临时同 `assert_eq` 做法）；无消息时仍走 `trap_block`/`branch_on` 原路径；
  - `HirCallee::AssertEq`：`msg = lowered.get(2).cloned()`，传给 `assert_eq_failure_parts`；
- 文档：03 章 BI-26/BI-27、手册附录 C 与 `lanc test` 行、21 §216；证据本文件。

## 3. 回归（checks 335→336；test_cmd 14→15；全仓 1297→1299）

- `crates/lanc/tests/checks.rs::assert_and_assert_eq_optional_messages`（新）：
  - 运行时：`assert(1<2, "cond ok")`、`assert(1<2, &ok)`（`&String` 隐式转）、`assert_eq(3,3,"eq ok")`、`assert_eq(true,true,&ok)` 通过；然后 `let s = string_from("why"); assert(2<1, &s)` → exit **9**、stdout 含 `assert 失败: why`；通过的 `cond ok`/`eq ok` 不打印；
  - `assert_eq(3,4,"counts differ")` → exit **9**、stdout 含 `assert_eq 失败: counts differ; left = 3, right = 4`；
  - `--check`：`assert(true, 42i64)` → `E-TYPE-MISMATCH`+`assert`+`&str`；`assert_eq(1,1,"m","n")` → `E-CALL-ARITY`+`assert_eq`；
- `crates/lanc/tests/test_cmd.rs::lanc_test_assert_custom_messages`（新）：
  - `#[test] pass_msg`（带消息通过）、`fail_assert`（`&String` 消息）、`fail_assert_eq`（带消息）→ `test pass_msg ... ok`、`test fail_assert ... FAILED (exit 9)`、`assert 失败: bad state`、`assert_eq 失败: mismatch!; left = 1, right = 2`、`1 passed; 2 failed`；`never printed`/`same` 不出现；
  - `--filter pass_msg` → 通过且无 `失败:`；
- 手工探针：`assert(2<1, &s)` 输出 `assert 失败: why`（exit 9）；`assert_eq(3,4,"counts differ")` 输出 `assert_eq 失败: counts differ; left = 3, right = 4`（exit 9）；
- 既有 335 checks / 14 test_cmd / 全仓 1297 全过；checks 335→**336**、test_cmd 14→**15**、全仓 1297→**1299**；诊断码 99 不变（复用既有码）。

## 4. 本地门 / 报告 / CI

- **本地门**（最终）：exit 0 / **1299** / 93 result 行 / 诊断码 99 / 全门 **654.3s**（含 Linux musl 交叉 check 通过）；conformance 13 / 110.91s；探针 8 / 3.14s；DAP 28 / 12.43s；test_cmd 15 / 7.30s；checks 336 + 1 ignored / 163.55s；**门后孤儿 0**。
- **报告**：首跑（`a204712`）13 / 105.8s / 探针 3.49s / wall 111.8s；**收口重跑（`89c67c6`）13 / 109.05s / 探针 3.62s / wall 114.87s**；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`89c67c6` → release run `50228695805` **success**（`dev-latest` Linux full **173,538,877 B**，digest `sha256:f7966989...` 与 `SHA256SUMS-linux` 一致）；CI run `50228695597` **success**（Windows 1299 项全过 + Ubuntu 绿）。

## 5. 仍没做（不假装）

- `assert_ne`；字符串/聚合/枚举比较的断言（`assert_eq` 仍仅标量）；断言宏/格式化消息模板（`assert(cond, "x = @{x}")` 不支持；需先拼接字符串）；
- 消息仅 `&str`（`String` 需 `&s`）；freestanding 不打印（与第 219 轮一致）；
- `lanc test` 其余：参数化、跨文件 fixture、`--fail-fast`；用户自写 `loop {}` panic handler 仍等 `--timeout`；
- DAP 复合表达式/`Vec` 各层/CFI/多帧/pause；`&&Vec<T>`/`Vec` 切片/`vec_iter`/`vec_reserve`；`vec_get` owned；聚合 `==`；`&mut str`；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**GAP-25 仍未关闭**；**Gate-L 未过、无发布**。
