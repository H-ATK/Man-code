# `lanc test`：自动注入 `#[panic_handler]`（无样板断言失败立即 `exit 9`）（2026-12-17，第 211 轮）

> 前情：`lanc test` MVP（187）、`--list/--filter/--exact`（190）、`assert`（193）、`--jobs`/多文件（198）、
> `--timeout`（200）、`assert_eq`（203）。但测试源仍必须自己写 `#[panic_handler]`；否则 `assert`/`assert_eq`/
> 越界/溢出路径编译报 `E-NO-PANIC-HANDLER`（实测 `#[test] fn ok() { assert_eq(1i64, 1i64) }` → `FAILED (编译失败)`）。
> 本轮让 harness 在测试源**没有** `#[panic_handler]` 时自动注入退出型 handler（`exit(9)`），断言失败立即
> `FAILED (exit 9)`，不再要求样板。

## 1. 行为

- 测试源**没有** `#[panic_handler]`：
  - 若源文件自己声明了 `fn exit(`（如 `extern "C" fn exit(code: i32)`），harness 只追加：
    `#[panic_handler] fn __lanc_test_panic() ! { exit(9); loop { } }`；
  - 否则 harness 追加 `extern "C" fn exit(code: i32)` + 上述 handler；
  - `assert`/`assert_eq` 失败、除零/溢出/越界等 panic 立即以退出码 9 结束，`lanc test` 报 `FAILED (exit 9)`；
- 测试源**已有** `#[panic_handler]`：不覆盖、不注入（用户 `loop {}` handler 仍按既有规则等 `--timeout`）；
- 注释行里的 `#[panic_handler]`/`fn exit(` 不算（按非注释行检测）；
- 注入 handler 必须发散：`exit(9)` 后接 `loop { }`（否则编译器报 `E-PANIC-HANDLER-RET`——首轮实现实测踩到并修正）；
- 不改变测试返回 `i64` 的 0..=255 归一逻辑（第 199 轮）与失败 stdout/stderr 捕获（第 198 轮）。

## 2. 实现（`crates/lanc/src/test_runner.rs`）

- 新增 `has_panic_handler(src)` / `has_exit_decl(src)`（跳过整行 `//` 注释）；
- `harness()` 在 `{src}` 与生成的 `fn main()` 之间追加 `panic_support`（已有 handler 时为空串）；
- 现有源码/诊断行为不变（测试源仍不得定义 `fn main`、`#[test]` 不接参数等）。

## 3. 回归（全仓 1275→1276）

- `crates/lanc/src/test_runner.rs` 单测 `harness_calls_test_and_returns_its_code` 扩展：
  - 无 handler 源 → 含 `extern "C" fn exit(code: i32)`、`fn __lanc_test_panic() !`、`exit(9)`、`loop { }`；
  - 已有 handler → 不注入（无 `__lanc_test_panic`/无 `extern "C" fn exit`）；
  - 已有 `extern "C" fn exit` → 只注入 handler、`fn exit(` 出现次数仍为 1；
  - 注释里的 `#[panic_handler]` → 仍注入。
- `crates/lanc/tests/test_cmd.rs` 新增 `lanc_test_injects_panic_handler_for_assertions_without_boilerplate`：
  - 源文件**无 panic handler**：`#[test] fn ok() { assert_eq(1i64, 1i64) }` 与 `#[test] fn bad() { assert_eq(1i64, 2i64) }`；
  - `lanc test` exit 非 0；stdout 含 `test ok ... ok`、`test bad ... FAILED (exit 9)`、`test result: FAILED. 1 passed; 1 failed`；
    且不含 `E-NO-PANIC-HANDLER`；
  - test_cmd 11→**12**、全仓 1275→**1276**；诊断码 99 不变。
- 首轮测试失败：注入的 handler `fn __lanc_test_panic() ! { exit(9) }` 报 `E-PANIC-HANDLER-RET`（handler 必须发散）→
  改为 `exit(9)` 后加 `loop { }` 后通过（编译器规则本身未改）。

## 4. 仍没做（不假装）

- 断言失败消息（左侧/右侧值）未打印；`assert_eq` 仍只支持同类型标量（第 203 轮）；
- 已有 `loop {}` handler 的失败仍要等 `--timeout`（默认 60s）；
- 参数化、shuffle、跨文件 fixture、测试级超时/过滤组合的进一步语义；测试源定义 `fn exit` 但签名不匹配时仍是类型错误；
- 若源文件用 `extern "C" fn exit` 以外的符号/自定义 handler 并期望特定退出码，harness 不覆盖；
- 其余：DAP 剩余、聚合 `==` 语义、P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量。
