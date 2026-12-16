# `assert_eq(a, b)` 内建（BI-27，2026-12-17，第 203 轮）

> 续期 60→70 后的第一轮（项目 61/70；目标 1/10）。`lanc test` 已有 `assert(cond)`（BI-26，第 193 轮）；
> 本轮补 **`assert_eq(a, b)`**（BI-27）——同类型标量相等通过、不等走 `#[panic_handler]`（有定义失败）。
> **仍无失败消息/`assert_eq` 格式化输出/字符串/聚合/枚举比较**（不假装）。

## 1. 语义

- `assert_eq(a, b)`（内建函数，不是关键字；用户可定义同名函数遮蔽）：
  - 两侧**同类型标量**：整数（`i*/u*/isize/usize`）、浮点（`f32`/`f64`）、`bool`、`char`；
  - 两侧各求值一次；
  - 相等 → 继续；不等 → 走 panic（`#[panic_handler]`；有定义失败，不是 UB）；返回 `()`；
  - 必须有 `#[panic_handler]`（与其它 panic 路径同规则）；
  - 类型不一致 → `E-TYPE-MISMATCH`（“`assert_eq` 两侧”）；非标量（结构体/数组/字符串/枚举等）→ `E-UNSUPPORTED`；
    参数个数不是 2 → `E-CALL-ARITY`。
- 浮点采用 IEEE 比较：`NaN != NaN` 会触发 panic；`-0.0 == 0.0` 视为相等。

## 2. 实现

- `crates/l-hir/src/hir.rs`：`Callee::AssertEq`。
- `crates/l-hir/src/resolve.rs`：未解析到同名函数时 `"assert_eq" => Callee::AssertEq`（与 `assert` 一致）。
- `crates/l-hir/src/check.rs`：`Callee::AssertEq` 分支——2 参数、同类型、标量限制；返回 unit；诊断 `WRONG_ARITY`/`TYPE_MISMATCH`/`UNSUPPORTED`。
- `crates/l-mir/src/lower.rs`：`HirCallee::AssertEq`——算 `a != b` 到 bool 临时量；`SwitchInt`：`Ne==0`（相等）→ 下一块；否则 → `trap_block()`；返回 unit。
- 既有 `assert(cond)` 路径不变；`BinOp::Ne`/SwitchInt/trap_block 复用现有降级。

## 3. 回归

- `crates/lanc/tests/checks.rs`（+1；319 passed + 1 ignored）：
  - 新增 `assert_eq_builtin_passes_equal_panics_unequal_and_checks_types`：
    - `assert_eq(7i64, 7i64)`、`assert_eq(true, true)`、`assert_eq(1.5, 1.5)` → `--run` exit 0；
    - `assert_eq(7i64, 8i64)` → panic handler `exit(9)` → exit 9；
    - `assert_eq(1i64, 2i32)` → `--check` exit 1，诊断含 `E-TYPE-MISMATCH` + `assert_eq`；
    - `assert_eq(P(1i64), P(1i64))`（结构体）→ `--check` exit 1，诊断含 `E-UNSUPPORTED` + `assert_eq`；
    - `assert_eq(1i64)` → `--check` exit 1，诊断含 `assert_eq` + `2 个参数`。
- `crates/lanc/tests/test_cmd.rs`（+1；11 passed）：
  - 新增 `lanc_test_assert_eq_builtin_reports_pass_and_fail`：`#[test] same` 用 `assert_eq(3,3)` 通过；`#[test] diff` 用 `assert_eq(3,4)` → `FAILED (exit 9)`。
- 全仓 1266→**1268**；诊断码 99 不变；既有 `assert`/`lanc test`/DAP 测试保持。
- 首次写测试用元组字面量 `(1i64, 2i64)` 触发 parser 报错（Man 元组表达式语法不支持该写法），改用结构体 `P(1i64)` 作非标量负例；实现无改动。

## 4. 规范/文档

- 03 章：BI-26→**BI-27**（计数 27；新增 `assert_eq` 行；BI-26 行注明另有 BI-27；仍无失败消息/宏）。
- 18 章：内建名索引 26→**27**，内建函数行加 `assert_eq`(27)。
- 手册附录 C：标题/TOC/链接 anchor BI-01..**BI-27**，新增 BI-27 行。
- 更新 `17`/`21`/待修/`HANDOFF`/`manifest`/`AGENTS`/滚动交接（本轮收口）。

## 5. 仍没做（不假装）

- 失败消息/格式化输出（`assert_eq` 不打印两侧值；仍只能看 `FAILED (exit N)` 或 panic handler 行为）；
- 字符串/聚合/枚举比较；`assert_ne`、自定义消息参数、断言宏；
- `lanc test` 参数化、shuffle、跨文件 fixture、自动 panic handler 注入；
- 既有 `==` 对聚合/字符串的类型层仍宽松（未在本轮改动；`assert_eq` 已限制标量避免生成非法比较）。
