# D533：绑定关键字 `let`/`let mut` → `val`/`var`（用户 2027-01-02 20:22 提议；**20:29 已取消，不实施**）

> **状态：已取消（用户 2027-01-02 20:29：“算了不改了。太麻烦了。”）** 本文件只留作讨论/扫描记录，**不得作为后续任务执行**。当前语言关键字保持 `let`/`mut` 及其余 25 个，共 **27 个**；没有任何关键字/代码被改动；下一次交接不再包含 D533。

> **用户决定**：只让 `val`/`var` 管绑定，保留 `&mut`、`*mut`、`static mut`；**等当前 40 轮推完再交接，让新主线改**。当前主线不打断、不改关键字。
> 本文件是新会话的第 1 个任务说明；完成后再继续第二轮清单计划未完成项。当前最终状态以边界时的新交接为准。

## 1. 目标语法（语义不变）

- `let x = e` → `val x = e`（不可变绑定）
- `let mut x = e` → `var x = e`（可变绑定）
- 解构：`let Pat = e` → `val Pat = e`；`let mut Pat = e` → `var Pat = e`
- `let ... else` → `val ... else`（不可变；若需可变另定）
- **条件模式待定（用户 2027-01-02 20:27 指出）**：`if let`/`while let` 不是变量声明，`if val` 没有对应的 `if var` 会显得别扭。需在三种自洽方案中定：A 保留 `if let`/`while let`（`let` 仅作条件模式词，val/var 只管声明）；B 成对支持 `if val`/`if var`、`while val`/`while var`；C 给条件模式另设独立关键字（如 `if case`/`while case`）或改用 `match`/`loop`，彻底去掉 `let`。**未定前不得按 `if val`/`while val` 实施。**
- `let` 不再作为关键字；旧写法不接受（一次性硬切，不保留旧词别名）
- **保留不动**：`&mut T`、`&mut self`、`&mut x`、`*mut T`、`static mut`、模式内部逐元素 `mut`（如 `let (mut a, b)` → `val (mut a, b)`）
- **关键字计数**：删 `let`，加 `val`/`var`，保留 `mut` → 27→**28**；更新 03/contract 冻结口径。
- `val`/`var` 必须清理标识符冲突（见 §3）；`val`/`var` 成为保留字。

## 2. 扫描结果（2027-01-02 20:00 左右）

- 当前 live `.man`（docs/manual/examples/dogfood）：65 个文件；`val`/`var` 作标识符 1 文件 2 处（`docs/manual/examples/qemu/timer_irq.man` 的 `val` 参数）。
- 历史探针（docs/l9.5 等）：92 个 `.man`、511 处 `val`/`var`；共 8966 个历史 `.man`，若全部按新语法重跑，迁移量很大（`let` 约 11.5 万处、`mut` 约 5.4 万处）；**历史探针迁移/封存策略在最终验证前定**。
- `lanc` 测试中真实 Man 片段把 `val` 用作函数/方法/字段/参数/局部变量：至少 `conformance.rs`（`fn val`/`.val()`）、`dap.rs`（`Node { val }`）、`const_generic_fn.rs`、`const_isize_params.rs`、`const_signed_params.rs`、`const_generics.rs`（`let val`）等 12 个测试文件出现相关模式（其中夹有 Rust 宿主代码，需逐处辨别）。
- 标准库：`std::env::var` 是已实现的 host std API（`crates/l-hir/src/resolve.rs`、check、24 章、`std_runtime.rs`）；`var` 成为关键字后该函数名/路径必撞，需改名。建议 `std::env::get`（待用户确认，或 Lead 指定）。
- 其他：`docs/manual` 目前只有说明性 `std::env::var` 提及；`val`/`var` 目前不是关键字。

## 3. 必改范围

1. `crates/l-frontend/src/token.rs`：`KEYWORDS` 删除 `let`、加入 `val`/`var`，保留 `mut`；`TokenKind` 的显示映射（`symbol()`）同步（若内部沿用 `TokenKind::Let`/`Mut` 枚举名，可不改内部枚举名，但 `val`/`var` 必须映射到对应 token）。
2. Parser/文法：`LetStmt`、`LetElseStmt`、`IfLetStmt`、`WhileLetStmt`、模式 `mut`（保留）；`if let`/`while let` 的 `let` → `val`；声明 `let`/`let mut` → `val`/`var`。注意 `var` 不再允许作为 `val` 后的修饰词；`&mut`/`*mut`/`static mut`/receiver 解析保持原样。
3. 契约/测试：`l-frontend/tests/contract.rs`（27 名单/计数 → 28）、`lexer.rs`、`grammar_contract.rs`、`docs/spec/man-grammar.ebnf`、grammar samples；所有嵌入 Man 源码的测试。
4. 文档/手册/示例/教程：03/04/05/06/18/22 等相关章、所有 live `.man`、手册和教程中的语法示例；`val` 冲突标识符改名。
5. `std::env::var` 改名（新名待定，默认建议 `std::env::get`）及 24 章/测试/调用点同步。
6. 历史探针：若最终验证需重跑，迁语法；若按旧语法封存，需在最终验证前明确边界，不能让它们误当当前可运行证据。
7. 验收：由于是全局语法迁移，至少跑 `l-frontend` + `lanc` 全测试/契约/示例验证；D91 全量门/QEMU/CI/性能仍按 D514 留到最终验证；不得称 clean/Gate-L 通过。

## 4. 执行要求

- **必须在 40 轮边界交接后由新会话执行，当前主线不动**。新会话第一轮做本任务，完成并提交后再继续第二轮计划的未完成 R 项；保持 40 轮自动续跑和 D528 大归类。
- 一次性硬切；不留 `let`/`let mut` 旧别名；不改 `&mut`/`*mut`/`static mut`/模式 `mut` 语义；不关 Gate/GL/IR、不称 clean、不发布。
- 每轮只更新计划一行状态；不要把本迁移的长日志堆进计划；详细写 commit message。
