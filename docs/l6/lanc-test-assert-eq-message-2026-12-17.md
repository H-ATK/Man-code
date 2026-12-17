# `assert_eq` 失败消息打印两侧值（2026-12-17，第 219 轮）

> 第 203 轮 `assert_eq(a,b)` 只做到“不等 → panic/exit 9”；`lanc test` 失败时只有 `FAILED (exit 9)`，
> 看不到 `a`、`b` 是什么（待修清单一直列着“断言失败消息（两侧值）”）。
> 本轮在 host 目标上让 `assert_eq` 失败前打印：`assert_eq 失败: left = <a>, right = <b>`。

## 1. 语义

- `assert_eq(a, b)` 不相等时，**先**向 stdout 打印一行 `assert_eq 失败: left = <a>, right = <b>\n`，**再**走 panic（`#[panic_handler]` / `lanc test` 自动注入的 exit(9)）；之后行为与第 203 轮完全一致（exit 9）；
- 支持同类型标量：整数（按符号性打印：`3`/`250u8`）、浮点（`1.5`/`-2.25`）、bool（`true`/`false`）；`char` 按码位十进制显示（`'a'` → `97`，与 `@` 插值不同；未做字符字形输出）；
- 相等时**不打印**任何东西；`lanc test` 失败时该 stdout 行随失败详情显示（`    stdout:` 下），通过的测试不刷屏；
- **freestanding 目标维持原行为**：不打印（不引 libc `fwrite`/`__man_print_str`），只 panic；避免内核/裸机链接被主机 stdout 拖累；
- 未改 `assert`、`assert_eq` 的类型/参数/非标量诊断；未给 `assert` 加消息；未支持自定义失败消息/格式化参数。

## 2. 实现（`crates/l-mir/src/lower.rs`）

- `HirCallee::AssertEq`：失败分支不再直接复用共享 trap 块，改为新建 fail 块：
  - 先 `Rvalue::Binary Ne` + `SwitchInt`（相等 → `next`，不等 → `fail`）；
  - `fail` 块（仅当 `!self.types.target().freestanding` 且参数类型可格式化）：构造 `Vec<FormatPart>`（`Lit "assert_eq 失败: left = "`、值、`Lit ", right = "`、值、`Lit "\n"`，复用 `FormatPart::{Int,Float,Bool}` 与 `Mir::strings`），用 `Rvalue::Print` 打印；随后 `Statement::Panic` + `Terminator::Unreachable`；
  - `fail` 块里的 Print 临时值用 `new_temp` + 显式 `StorageLive`（不标 live、不补 StorageDead——失败块不可达，避免跨块配平触发 `E-MIR-DEAD-NOT-LIVE`）；
  - freestanding 或类型不可格式化：fail 块仅 `Panic`（与旧行为一致）；
- 新增 `push_assert_lit`/`assert_eq_value_part`/`assert_eq_failure_parts` 三个 helper；`FnBuilder` 增 `unit_ty` 字段（在 `lower_with_opts` 里注入），避免 `&TypeTable` 上调 `types.unit()` 的借用冲突；
- 不新增诊断码（99 不变）；不改 MIR 结构/后端指令（复用既有 `Rvalue::Print`）。

## 3. 回归（test_cmd 13→14；全仓 1283→1284）

- `crates/lanc/tests/test_cmd.rs::lanc_test_assert_eq_failure_prints_both_values`（新）：
  - 源文件 6 个测试：`same`（3==3）、`int_diff`（3 vs 4）、`bool_diff`（true vs false）、`float_diff`（1.5 vs 2.5）、`u8_diff`（250 vs 3）、`char_diff`（'a' vs 'b'）；无 panic handler（`lanc test` 自动注入）；
  - `lanc test --jobs 1`：exit 非 0；`test same ... ok`；`test int_diff ... FAILED (exit 9)`；stdout 含 `assert_eq 失败: left = 3, right = 4`、`left = true, right = false`、`left = 1.5, right = 2.5`、`left = 250, right = 3`、`left = 97, right = 98`；`test result: FAILED. 1 passed; 5 failed`；
  - `--filter same`：exit 0 且 stdout 不含 `assert_eq 失败`（通过不打印）；
- `crates/lanc/tests/checks.rs::assert_eq_builtin_passes_equal_panics_unequal_and_checks_types`：补断言 `--run` 的 stdout 含 `assert_eq 失败: left = 7, right = 8`（非 `lanc test` 路径也生效）；
- 既有 test_cmd 13 / checks 326 测试全过；test_cmd 13→**14**、全仓 1283→**1284**；诊断码 99 不变。

## 4. 文档

- 证据 `docs/l6/lanc-test-assert-eq-message-2026-12-17.md`、21 §205；手册 `lanc test` 行与 BI-27 行更新（失败消息已做）；待修/HANDOFF/manifest/滚动交接/AGENTS 更新（第 219 轮 = 77/80；目标 7/10）。

## 5. 仍没做（不假装）

- `assert(cond)` 仍无自定义消息；`assert_eq` 不支持自定义消息/格式串/字符串/聚合/枚举比较（后者明确报错）；
- `lanc test` 剩余：参数化、跨文件 fixture、`--fail-fast`（未列）；用户自写 `loop {}` 仍等 `--timeout`；
- DAP 剩余（`Vec<&String>`、聚合 pointee 真实 DIE/`*pp`、`*p` 复合表达式、`Vec` 各层前 8 项、>32 数组后段等）；`Vec` 下标、`vec_get` 等；聚合 `==` 语义；`&mut str` 目标；
- P0 GAP-03/07/25；GAP-25 收尾；GL-11；Windows 资产/Linux 全量；Gate-L 未过、无发布。
