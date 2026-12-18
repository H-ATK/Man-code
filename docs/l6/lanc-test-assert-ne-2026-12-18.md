# `assert_ne(a, b[, msg])`（2026-12-18，第 233 轮）

> 用户 2026-12-18 续期 **90→100**、解除暂停并继续自动轮次（“继续。并每轮结束后自动下一轮。优先修理待修清单任务”）。
> 第 233 轮（项目 91/100；目标 1/10）按待修清单 / 90 轮审计“lanc test 剩余”补 **`assert_ne`**（BI-28）：
> 与 `assert_eq` 对称的“不等断言”，支持可选 `&str` 自定义消息，复用 `assert_eq` 失败打印机制。

## 1. 语义

- `assert_ne(a, b)`：两侧须**同类型标量**（整数/浮点/bool/char）；两侧各求值一次；
  - `a != b` → 继续、不打印；
  - `a == b` → panic（`#[panic_handler]`；有定义失败）；host 目标先打印 `assert_ne 失败: left = <a>, right = <b>\n`，再 panic；freestanding 不打印；
- `assert_ne(a, b, msg)`：`msg: &str`（`&String`/`&mut String` 隐式转 `&str`；类型不符 → `E-TYPE-MISMATCH` “`assert_ne` 的消息需要 `&str`”）；相等失败时 host 打印 `assert_ne 失败: <msg>; left = <a>, right = <b>\n`；不等时不打印；freestanding 不打印；
- 类型/参数规则与 `assert_eq` 对称：类型不一致 `E-TYPE-MISMATCH`（“`assert_ne` 两侧”）；非标量 `E-UNSUPPORTED`；参数个数不是 2/3 → `E-CALL-ARITY`；仍无字符串/聚合/枚举比较与断言宏；
- 仍是普通内建函数 **BI-28**（不是关键字）；可在 `#[test]` 与普通函数中使用；不引入宏/新关键字；`assert`(BI-26)/`assert_eq`(BI-27) 行为不变。

## 2. 实现

- `crates/l-hir/src/hir.rs`：`Callee::AssertNe`；`resolve.rs`：`"assert_ne" => Callee::AssertNe`；
- `crates/l-hir/src/check.rs`：`Callee::AssertNe` 臂（arity 2/3；`infer`+两侧同类型+标量检查+可选 `&str` 消息 `infer/coerce/expect`；错误码/文案与 `assert_eq` 对称）；
- `crates/l-mir/src/lower.rs`：
  - `assert_eq_failure_parts` 参数化为 `assert_cmp_failure_parts(label, a, b, ty, msg)`（`assert_eq` 调用保持原格式；`assert_ne` 用 `assert_ne` 前缀）；
  - `HirCallee::AssertNe`：先算 `a == b`（`BinOp::Eq`）；`SwitchInt`：`eq==0` → next、否则 fail；fail 块 host 打印（若有消息+两侧值）→ `Panic` → `Unreachable`；`switch_to(next)`；freestanding 不打印；
- 文档：03 章 BI-28 行/标题/计数（27→28）、18 章 §7 索引/计数/清单（`assert_ne`(28)）、手册附录 C（BI-01..BI-28 + 行 + `lanc test` 行）；21 §219；证据本文件。

## 3. 回归（checks 337→338；test_cmd 15→16；全仓 1301→1303）

- `crates/lanc/tests/checks.rs::assert_ne_builtin_passes_panics_and_checks`（新）：
  - 通过：`assert_ne(1i64,2i64)`、`assert_ne(1.5,2.5)`、`assert_ne(true,false)`、`assert_ne('a','b')`、`assert_ne(1i64,2i64,"diff ok")`、`assert_ne(1i64,2i64,&s)`（`&String` 隐式转）→ exit 0；
  - 失败：`assert_ne(1i64,1i64)` → exit 9、stdout 含 `assert_ne 失败: left = 1, right = 1`；`assert_ne(3i64,3i64,"should differ")` → exit 9、含 `assert_ne 失败: should differ; left = 3, right = 3`；
  - `--check`：`assert_ne(1i64,2i32)` → `E-TYPE-MISMATCH`+`assert_ne`；`assert_ne(P(1),P(1))` → `E-UNSUPPORTED`+`assert_ne`；`assert_ne(1i64)` → `E-CALL-ARITY`+`assert_ne`；
- `crates/lanc/tests/test_cmd.rs::lanc_test_assert_ne_reports_pass_and_fail`（新）：
  - `#[test] pass_ne`（含带消息）、`fail_ne`（无消息）、`fail_ne_msg`（带消息）→ `test pass_ne ... ok`、`FAILED (exit 9)`、`assert_ne 失败: left = 5, right = 5`、`assert_ne 失败: same!; left = 5, right = 5`、`1 passed; 2 failed`；通过的 `never printed` 不出现；
- 手工探针：`assert_ne` 混合通过 exit 0；`assert_ne(3,3,"should differ")` 输出并 exit 9；三类负例诊断正确；
- 既有 337 checks / 15 test_cmd / 全仓 1301 全过；checks 337→**338**、test_cmd 15→**16**、全仓 1301→**1303**；诊断码 99 不变（复用既有码，新增内建名不新增诊断码）。

## 4. 本地门 / 报告 / CI

- **本地门**（最终）：exit 0 / **1303** / 93 result 行 / 诊断码 99 / 全门 **813.7s**（含 Linux musl 交叉 check 通过）；conformance 13 / 240.52s；探针 8 / 15.61s；DAP 29 / 9.13s；test_cmd 16 / 31.35s；checks 338 + 1 ignored / 162.35s；**门后孤儿 0**。
- **报告**：首跑（`3917d3a`）13 / 157.17s / 探针 11.21s / wall 171.03s；**收口重跑（`5185a4b`）13 / 102.32s / 探针 2.95s / wall 108.46s**；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`5185a4b` → release run `50262732078` **success**（`dev-latest` Linux full **173,540,099 B**，digest `sha256:6c7b479d...` 与 `SHA256SUMS-linux` 一致）；CI run `50262732119` **success**（Windows 1303 项全过 + Ubuntu 绿）。

## 5. 仍没做（不假装）

- 字符串/聚合/枚举比较断言（`assert_eq`/`assert_ne` 仍仅标量）；断言宏/格式化消息（`assert(cond, "x = @{x}")` 不支持）；`lanc test` 参数化、跨文件 fixture、`--fail-fast`；用户自写 `loop {}` handler 仍等 `--timeout`；
- DAP 剩余（`(*pp).x + 1`/`*p + *q`/`*p.f()`、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、跨平台/裸机）；`&&Vec<T>`/`Vec` 切片 `v[a..b]`/`vec_iter`/`vec_reserve`/`vec_get` owned；聚合 `==`；`str` 写入/比较；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
