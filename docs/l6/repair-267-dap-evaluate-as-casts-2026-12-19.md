# 待修专项第 267 轮：DAP `evaluate` 的 `as` 转换（2026-12-19）

> 修复 AI 待修专项（用户 2026-12-19：只修待修清单/支线；主线交另一 AI；桌面 `Man双AI协作规则.md` + 待修清单顶部“双 AI 简化规则”）。
> 轮次：第 267 轮 = 项目 **125/130**；目标 **25/30**；剩 5 轮（268–272）。
> 待修来源：`Man语言开发\规划清单\Man语言-待修清单.md` §3.2 “`lanc dap` 当前剩余边界 → 更复杂表达式：…`as` 转换…”。
> **隔离说明**：本轮主线 AI 正在 `crates/l-mir/src/lower.rs` 等做 GL-11a §6.2（const 常量算术），WIP 未提交；按协作规则“两个 AI 都需要改 core 时主线优先”，本轮**不碰** `l-hir`/`l-mir`/`l-codegen` 等主线热点，只改 `crates/lanc/src/dap.rs` + `crates/lanc/tests/dap.rs`。

## 1. 语义（与 Man `as` 白名单一致，只做观察用求值）

Man `as` 白名单（`check.rs`）：整数↔整数、整数↔浮点、浮点↔浮点、指针↔整数、指针↔指针、bool/char→整数；`as char`/`as bool` 不允许。DAP `evaluate` 只对**标量**求值，因此支持：

| 源 → 目标 | 行为 |
|---|---|
| 整数 → 整数 | 低 N 位截断 + 符号扩展（`300 as u8`=44、`300 as i8`=44、`-1 as u8`=255、`-1 as u32`=4294967295、`x as u8 as u16`=44） |
| 浮点 → 整数 | 向零截断；越界钳到目标边界；NaN→0（观察用饱和；不复制 Man 精确 IEEE/UB 边界）：`3.9 as u8`=3、`-2.7 as i32`=-2、`1e30 as i32`=2147483647、`-1e30 as i32`=-2147483648、`1e30 as u64`=18446744073709551615 |
| `bool`/`char` → 整数 | `true as i64`=1、`false as i64`=0、`'A' as i64`=65、`'é' as u32`=233、`'😀' as i32`=128512 |
| 整数/浮点 → 浮点 | `1 as f64`=1、`7 as f32`=7、`3.9 as f32`=3.9、`0.1 as f32`=0.1（按 f32 最短表示显示）；类型报 `f32`/`f64` |
| `bool`/`char` → 浮点 | **拒绝**：「`bool`/`char` 不能 `as` 成浮点（Man 的 `as` 白名单只允许 bool/char→整数）」 |
| `as char` / `as bool` / 指针 / 未知类型 | **拒绝**：「DAP evaluate 的 `as` 目标类型 `char` 不支持（仅整数/浮点…；Man 的 `as` 不允许 `as char`/`as bool`）」；指针目标（`as *mut u8`）因 `as` 后不是类型名而报「`as` 后需要目标类型名」 |

- **优先级与 Man parser 一致**（`parse_binary → parse_cast → parse_unary`）：`as` 紧于 `* / %`、松于一元；`-1 as i64` = `(-1) as i64` = -1；`-(c as i64)` = -65；`2 * 3 as i64` = 6；`c as i64 + 1` = `(c as i64) + 1` = 66；可链式 `x as u8 as u16`。
- **结果类型**：顶层是 `as T` 时按目标类型报告（`c as i64` → `i64`；`x as u8` → `u8`；`f as f32` → `f32`）；表达式内部的 cast 不改变整体报告规则（如 `c as i64 + 1` 仍报 `i64`、`x as u8 == 44` 报 `bool`）。
- **不做**：指针转换（`p as usize`/`as *mut T`：DAP 标量求值不接受指针变量）、`as char`/`as bool`（Man 也不允许）、字符串、聚合、函数调用、寄存器；浮点→整数不复制 Man 的精确边界语义（观察用饱和；文档明示）。

## 2. 实现（`crates/lanc/src/dap.rs`，隔离于主线 WIP）
- `EvalExpr::Cast(Box<EvalExpr>, String)`；`EvalTok::As`；tokenizer 把 `as` 识别为关键字（`as` 是 Man 关键字，不会是变量名；`assert`/`asx` 等不受影响）；
- 解析：`parse_mul` 改调 `parse_cast`；`parse_cast` = `parse_unary` + 循环 `as Ident`（目标仅 `i8/i16/i32/i64/isize/u8/u16/u32/u64/usize/f32/f64`，否则明确报错；可链式）；
- 求值：`eval_cast(v, target)`：`int_target_meta`（位宽/符号）、`wrap_int_target`（低 N 位 + 符号扩展）、`float_to_int_target`（饱和截断/NaN→0）；浮点目标 `f32` 经 `f32` 往返；
- `eval_expression`：顶层 `Cast` 的 `cast_to` 用于报告目标类型；`f32` 按 `format!("{}", f as f32)` 最短表示显示（`0.1 as f32` → `0.1`，不显示 f64 展开）；
- 文档：EvalExpr 注释、`parse_cast` 注释；无新诊断码/无关键字/EBNF 变更；`l-codegen-llvm`/`l-hir`/`l-mir` 未改。

## 3. 回归（dap 34→**35**；bin 单测 55→**56**；全仓 1348→**1350** 预期）
- 单元测试 `dap.rs::tests::evaluates_as_casts`（约 60 断言）：整数截断/符号扩展/无符号宽值/链式、char/bool→整数、浮点↔整数（含饱和/负值）、整数/浮点→f32/f64、优先级与算术/比较组合、错误路径（`as char`/`as bool`/未知目标/`char→float`/`bool→float`/缺目标/`as 1`/`as *mut u8`/`as i64` 缺左值）；
- 端到端 `crates/lanc/tests/dap.rs::dap_evaluates_as_casts`（Windows x64，真实编译 `-g` + DAP stdio 断点 + evaluate）：`x=300`、`neg=-1`、`c='A'`、`e='é'`、`flag/off`、`f=3.9`；27 条成功用例（`x as u8`/`x as i8`/`x as u8 as u16`/`neg as u8`/`neg as u32`/`c as i64`/`e as u32`/`'😀' as i32`/`flag as i64`/`off as i64`/`f as i64`/`f as f32`/`x as f32`/`0.1 as f32`/`1e30 as i32`/`-1e30 as i32`/`c as i64 + 1`/`1 + c as i64`/`-(c as i64)`/`-1 as i64`/`2 * 3 as i64`/`(c as i64) * 2`/`flag as i64 + off as i64`/`x as u8 == 44` 等）+ 7 条错误路径；`c as i64` 的 65 同时验证了真实 Man 字面量/局部变量经 `as` 后的观察一致性。
- 既有 DAP 34 测试全过 → **35**；bin 单测 55 → **56**（新单测）；`checks` 等未受影响（未改编译器）。
- `cargo fmt --all --check` 0；`cargo clippy -p lanc --all-targets -- -D warnings -A clippy::too-many-arguments` 0（`-A` 仅因主线 WIP `l-mir` 的 `too_many_arguments`；我改的 `lanc` 代码在 `-D warnings` 下干净；全仓 clippy 待主线修复后由其门复核）。

## 4. 验证 / 提交 / 协作纪律
- 定向：`cargo test -p lanc --test dap` → 35/35；`cargo test -p lanc --bin lanc` → 56/56；`cargo test -p lanc --test dap dap_evaluates_as_casts` 与 `cargo test -p lanc --bin lanc evaluates_as_casts` 通过；
- **未并发跑全量 `scripts\check.cmd`**（协作规则；主线/Lead 收口；改动只影响 DAP 求值，CI 全量覆盖）；
- 协作：写待修清单前抢 `ai-write.lock` → 重读最新 → 改 → 原子写 → 释放；只 `git add` 自己文件（`crates/lanc/src/dap.rs`、`crates/lanc/tests/dap.rs`、本证据、待修镜像）；不运行 `github-sync.ps1`/`sync-workspace.ps1`；未触碰主线 WIP（`crates/l-mir/src/lower.rs`、`crates/lanc/tests/const_static*.rs`、`docs/l9.5/gl-11a-*`、`docs/manual` 等）；
- 提交/CI：见收口报告（如实记录；`94f56a6` 之后新提交）。

## 5. 仍待修（下一轮起，待修清单 §3.2）
- DAP：CFI/多帧回溯、运行中 `pause`、跨平台/裸机、词法块结束隐藏；`Vec` 各层仅前 8、>32 数组后段、payload 多层/深路径；`*p.f()` 方法调用、`Vec<*const *const T>` 元素、寄存器求值（`$rax` 等）、char 算术/位运算、函数调用；`next` 间接调用识别；切片/闭包元素；payload 字段类型不可表示只显示变体名；
- `lanc test`：`String` 值/聚合/枚举/数组/切片断言（OQ-22 聚合 `==` 禁止，需先定设计）、断言宏/格式化消息模板、参数化、跨文件 fixture/import；
- rpm、CI arm64/Linux 全量、§18.8、UEFI、性能、签名（D48 1.0 不做）；Vec/String/str 小缺口（`vec_iter`/`vec_concat`、`str_split`/`str_replace`、`i as char` 等，需等主线 core WIP 提交后再动）；
- 主线 GL-11a §6.2（const 算术/负号/转换/比较、const 数组长度、嵌套聚合 const 读、`const fn`/GAP-28 等）；P0 GAP-03/07/25。
- **Gate-L 未过、无发布**。
