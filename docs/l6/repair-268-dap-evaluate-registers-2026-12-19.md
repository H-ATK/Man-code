# 待修专项第 268 轮：DAP `evaluate` 寄存器求值（`$rax` 等）（2026-12-19）

> 修复 AI 待修专项（用户 2026-12-19：只修待修清单/支线；主线交另一 AI；桌面 `Man双AI协作规则.md` + 待修清单顶部“双 AI 简化规则”）。
> 轮次：第 268 轮 = 项目 **126/130**；目标 **26/30**；剩 4 轮（269–272）。
> 待修来源：`Man语言开发\规划清单\Man语言-待修清单.md` §3.2 “`lanc dap` 当前剩余边界 → 更复杂表达式：…寄存器求值（`$rax` 等）…”。
> **隔离说明**：主线 AI 正在 `crates/l-mir/src/lower.rs` 等做 GL-11a §6.2 后续（const 浮点转换等，WIP 未提交）；按协作规则本轮只改 `crates/lanc/src/dap.rs` + `crates/lanc/tests/dap.rs`，未碰主线文件。

## 1. 语义

DAP 已有 **Registers 作用域**（`variablesReference=1`，显示 17 个通用寄存器 `0x…`/u64），但 `evaluate` 无法读取寄存器。本轮补 **`$寄存器` 求值**，与 Registers 面板**同一数据源/同一显示**：

- **寄存器集合**（与面板一致，17 个）：`rip`、`rsp`、`rbp`、`rax`、`rbx`、`rcx`、`rdx`、`rsi`、`rdi`、`r8`、`r9`、`r10`、`r11`、`r12`、`r13`、`r14`、`r15`（Windows x64 `GetThreadContext` → `Debugger::register_values`，与 `register_variables` 共用，保证两处永不漂移）；名字**大小写不敏感**（`$RAX`/`$Rax` = `$rax`），规范成小写；
- **顶层 `$reg`**（无 `as`）：按 Registers 面板同格式输出 `0x` + 16 位十六进制（如 `0x000000000000002a`），`type` 报 `u64`；
- **表达式内**：寄存器按无符号 64 位整数值（`u64 → i128`）参与运算与 `as`：
  - `$rax + 1`、`1 + $rax`、`$rax * 2`、`$rax + x`（局部变量）、`$rbx - $rax`、`$rsp - $rsp`、`$rax == $rax`、`$rip - $rsp`；
  - `$rsp as u64`/`$rsp as i64`/`$rip as u64`/`$r8 as u64`/`$r8 as i64`（`u64::MAX as i64` = -1）/`$r8 as u8`（255）/`$rax as i64`/`$rax as u8`/`$rax as f64`/`$rax as f32`；
  - 顶层是 `as` 时按目标类型报告（`$rsp as u64` → 十进制 u64；`$rsp as i64` → 有符号十进制 i64）；其余组合按第 176/254/267 轮既有报告规则（i64/u64 按幅值、bool 等）；
- **报错**：未知寄存器 → 「未知寄存器：`$foo`（可用：rip/rsp/rbp/rax/rbx/rcx/rdx/rsi/rdi/r8..r15）」；`$` 后无名字（`$`/`$ + 1`/`$$rax`）→ 「`$` 后需要寄存器名（如 `$rax`/`$rip`/`$rsp`）」；`$rax as char`/`as bool` 等 → 沿用第 267 轮目标白名单错误；`$rax +` 语法错误；`.` 等非支持字符照旧；
- **不做**：寄存器写入、`setVariable` 写寄存器、`$eflags`/`xmm` 等其它寄存器、内存/表达式历史、在非 evaluate 路径（如 `eval_path`/dataBreakpoint）解析 `$reg`（旧 `eval_expression` 包装无寄存器上下文 → 报未知寄存器）。

## 2. 实现（`crates/lanc/src/dap.rs`，隔离于主线 WIP）
- `EvalExpr::Reg(String)`；`EvalTok::Reg(String)`；tokenizer 在标识符前处理 `$` + ASCII 字母数字/下划线（`$` 后为空 → 明确错误；名字 `to_ascii_lowercase`）；
- `parse_primary` 支持 `$reg`；`eval_ast(ast, locals, regs)` 增加 `regs: &BTreeMap<String, u64>` 参数；`EvalExpr::Reg` → 查表 → `EvalValue::Int(v as i128)`（未知 → 报错）；
- `eval_expression` 保持旧签名（无寄存器上下文，供非 evaluate 路径/旧单测；`$reg` → 未知寄存器）；新增 `eval_expression_regs(expr, locals, regs)`：
  - 顶层 `EvalExpr::Reg` → 直接返回 (`0x{:016x}`, "u64")（与面板一致）；
  - 其余走既有 `Cast` 类型提示/值格式化逻辑（`$r8 as i64` → `-1`, i64；`$rsp as u64` → 十进制 u64）；
- evaluate 命令（`handle`）在表达式兜底分支：从 `self.debugger.as_ref()` 取 `d.register_values()` 转 `BTreeMap<String,u64>` → `eval_expression_regs(&expr, &scalar_locals, &regs)`；`debugger` 不存在（无活动调试）→ 空表（`$reg` 报未知寄存器）；
- `Debugger::register_values(&self) -> Vec<(&'static str, u64)>`（17 个，取 `stop_tid` 的 `context`；无停止/失败 → 空）；`register_variables` 复用它（行为不变）；
- 无新诊断码/关键字/EBNF 变更；`l-hir`/`l-mir`/`l-codegen-llvm`/`l-borrow` 未改。

## 3. 回归（dap 35→**36**；bin 单测 56→**57**；全仓 1353→**1355** 预期）
- 单元测试 `dap.rs::tests::evaluates_registers_and_register_expressions`（约 50 断言）：7 个寄存器顶层 hex/大小写；`$rax as i64/u8/f64/f32`、`$rax + 1`、`1 + $rax`、`$rax + x`、`$rax * 2`、`$rax == 42/$rax`、`$r8 - $r8`、`$rbx - $rax`、`$rsp ± $rax`、`$rsp as u64/i64`、`$rip as u64`、`$r8 as u64/i64/u8`、`$Rax`；旧 `eval_expression` 报未知；`$foo/$x1/$rip2` 未知；`$`/`$ + 1`/`$$rax`/`$rax +`/`$rax as`/`$rax as char|bool`/`$rax.x` 错误；
- 端到端 `crates/lanc/tests/dap.rs::dap_evaluates_registers`（真实 `-g` + DAP 断点第 8 行 + `variables` ref=1 读取 Registers 面板）：**17 个寄存器逐一** `evaluate "$name"` 与面板值 `0x…`/u64 完全一致；`$RAX` 大小写；**14 条**表达式/`as` 动态期望（`$rsp as u64/i64`、`$rip as u64`、`$r8 as u64/i64/u8`、`$rbx - $rax`、`$rsp + 0`、`$rsp - $rsp`、`$rax == $rax`、`$rax + 1`、`$rsp - $rax`、`$rax as i64/u8`）；**5 条**错误（`$foo`/`$rax2`/`$`/`$rax as char`/`$rax +`）；
- 既有 DAP 35 测试全过 → **36**；bin 单测 56 → **57**；`cargo fmt --all --check` 0；`cargo clippy -p lanc --all-targets -- -D warnings` **0**（本轮主线 WIP 未触发 clippy 错误）；未改编译器，`checks` 等不受影响。

## 4. 验证 / 提交 / 协作纪律
- 定向：`cargo test -p lanc --test dap` → **36/36**（10.45s）；`cargo test -p lanc --bin lanc` → **57/57**；`cargo test -p lanc --test dap dap_evaluates_registers` 与 `--bin lanc evaluates_registers_and_register_expressions` 通过；fmt/clippy 0；
- **未并发跑全量 `scripts\check.cmd`**（协作规则；主线/Lead 收口；本轮只影响 DAP 求值，CI 全量覆盖）；
- 协作：写待修清单前抢 `ai-write.lock` → 重读最新 → 改 → 原子写 → 释放；只 `git add` 自己文件（`crates/lanc/src/dap.rs`、`crates/lanc/tests/dap.rs`、本证据、待修镜像）；不运行 `github-sync.ps1`/`sync-workspace.ps1`；未触碰主线 WIP（`crates/l-mir/src/lower.rs`、`crates/lanc/tests/const_eval_ops.rs`/`const_static*.rs`、`?? const_eval_float_cast.rs`）；
- 提交/CI：见收口报告（如实记录；`d1e5128` 之后新提交）。

## 5. 仍待修（下一轮起，待修清单 §3.2）
- DAP：CFI/多帧回溯、运行中 `pause`、跨平台/裸机、词法块结束隐藏；`Vec` 各层仅前 8、>32 数组后段、payload 多层/深路径；`*p.f()` 方法调用、`Vec<*const *const T>` 元素、char 算术/位运算、函数调用；`next` 间接调用识别；切片/闭包元素；payload 字段类型不可表示只显示变体名；
- `lanc test`：`String` 值/聚合/枚举/数组/切片断言（OQ-22 聚合 `==` 禁止，需先定设计）、断言宏/格式化消息模板、参数化、跨文件 fixture/import；
- rpm、CI arm64/Linux 全量、§18.8、UEFI、性能、签名（D48 1.0 不做）；Vec/String/str 小缺口（`vec_iter`/`vec_concat`、`str_split`/`str_replace`、`i as char` 等，待主线 core WIP 提交后再动）；
- 主线 GL-11a §6.2 继续项（const 浮点转换/枚举/字符串/static 地址、const 数组长度、嵌套聚合 const 读、`const fn`/GAP-28 等）；P0 GAP-03/07/25。
- **Gate-L 未过、无发布**。
