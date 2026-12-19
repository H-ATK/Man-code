# GL-11a / GAP-28 主线 R19（2026-12-19）：`const fn` 有界递归

> **R20 后续更新（2026-12-19）**：`const fn` 局部/`const` 数组下标读与数组 `for-each` 已自 R20 起支持（见 `gl-11a-const-fn-arrays-2026-12-19.md`、21 §270、P-36）；本文「`for-each`/局部数组·索引仍拒」以 R20 为准；切片/Vec for-each、下标赋值、字段读、长度位置仍拒。

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R19/40**（台账 R19 = GL-11a 剩余；GL-11a 优先于 P0 的剩余可验证增量）。R11 `const fn` 最小可用、R12 循环/赋值；R11/R12 明确「递归显式拒绝」。R19 取消一刀切拒绝，改为**有界递归**（深度 + 调用预算封顶），让 `fact`/`fib`/互递归等有界递归可在编译期求值，同时死递归/失控递归仍显式失败。

## 1. 问题（R19 前实测）

- `const fn fact(n) { ... fact(n-1) }` + `const F: i64 = fact(10)` → `E-UNSUPPORTED`「`const fn fact` 递归调用暂不支持（R12 支持循环/赋值，递归仍显式拒绝）」；`fact`/`fib`/互递归（解析已可前向/互调，见 R12 深度链测试）全部不可用。
- 已有封顶机制其实足以保证求值终止：`CONST_FN_MAX_DEPTH=32`（调用嵌套）、`CONST_FN_BUDGET=1024`（调用次数）、循环迭代 4096（R12）。递归被 `fn_stack.contains` 额外一律拒绝，属于保守限制而非安全必需。

## 2. R19 语义

- **允许 `const fn` 递归**（直接自递归 + 互递归）；不再用 `fn_stack.contains` 一律报错。
- **有界**：调用嵌套仍 ≤ **32 层**（每层递归调用压 `fn_stack`/`frames`；超限 → `E-UNSUPPORTED`「const fn 调用嵌套过深（上限 32 层）」）；调用预算仍 **1024 次**（递归调用同样计入 `fuel`；用尽 → 「超出 fuel 上限（const fn 调用预算 1024 次；递归也计入该预算）」）；循环迭代预算 4096 不变。因此 `fact(10)`（11 次调用/11 层）、`fib(10)`（~177 次调用/11 层）、`is_even(10)`/`is_odd(7)`（互递归 11/8 层）可求值；`down(40)`、无基例 `rec` 在第 33 层报「嵌套过深」。
- **语义与运行期一致**：`const fn` 运行期仍是普通函数（`fact(6)` 运行期 = 720）；编译期结果可作 `const`/`static` 初值、`const _: () = assert(...)`；求值仍纯编译期（零运行期成本）。
- **仍拒绝**：非 `const fn` 调用（「函数调用不是常量」）；`for-each`（切片/Vec）；字段/下标/解引用赋值；`unsafe`/`unchecked`；`const fn` 结果进数组长度/重复次数（resolve 层未接，R19 不做）；`const fn` 里的 `break`/`continue` 只能在循环内。
- **无新诊断码（仍 100）/关键字/EBNF（65）/样本**；只改 `l-mir/src/lower.rs` 常量求值器（删递归拒绝 + 文案/注释）；lower 的 MIR/代码生成、checker/HIR/codegen 未改。
- **实现落点**：`crates/l-mir/src/lower.rs::eval_const_call` 删除 `ctx.fn_stack.contains(&id.0)` 拒绝块；保留 `fn_stack.len() >= CONST_FN_MAX_DEPTH` 与 `fuel == 0` 检查；fuel 文案改「递归也计入该预算」；`ConstEvalCtx.fn_stack` 注释改「R19 起允许递归，但仍限嵌套 ≤32 + 预算 1024」；`eval_const_call` 注释说明有界递归。
- **测试**：
  - `crates/lanc/tests/const_fn.rs` 新增 `const_fn_recursion_is_bounded_and_runs`（`RECURSION_SRC`：`fact`/`fib`/`is_even`/`is_odd` 互递归；`const F10/FIB10/EV/OD` + 4 条 `assert`；`--check` + `--run` 返回 0，含运行期 `fact(6)==720`）；
  - 负例 `recursion.man`（无基例）由「递归调用暂不支持」改「嵌套过深」；新增 `recursion_depth.man`（`down(40)` 深度 41 > 32）→「嵌套过深」；`depth.man`（40 层链）/`fuel.man`（2047 次调用满二叉树）/`loop_fuel` 等保持；
  - 文件头注释更新（R19 边界）。
- 定向（2026-12-19 15:4x）：`const_fn` **5/5**（1.96s）。
- precheck（2026-12-19 15:38–15:43，257.1s）：`l-frontend` **66**；`l-hir` + `l-borrow` **143** 全过；`checks` 364 passed + 1 ignored + 18 个 const/shared/enum/foreach/field/layout 系 = **418 passed / 0 failed / 1 ignored**；合计 **627 passed / 1 ignored**（44 result 行）；`clippy -p l-frontend -p l-hir -p l-mir -p l-borrow -p lanc --all-targets -- -D warnings` → **0**。
- **官方本地全量门**（2026-12-19 15:43–15:56；main `54e6d48`（修复 AI 286 二改：Inno 脚本/文档，无 Cargo）+ R19 改动；默认 target、串行、无并发全量门）：**exit 0 / 1425 passed / 0 failed / 6 ignored / 111 result 行 / 747.2s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 + H1 fuzz 1（2.00s）；**门后孤儿 0**（候选进程仅 DSH 自身；未杀任何测试进程；本轮探针临时目录 `man_r19_probe` 已清理）。
  - **并发/窗口如实记录**：门启动于 `54e6d48` + R19；**门期间无任何提交**（`git log 54e6d48..HEAD` 为空；Lead/修复 AI 的 `dist/windows/inno-*` WIP 未提交、不碰）；R19 提交在 `54e6d48` 之上，**代码/测试树与门树完全一致**；**1425 = 1424（R18 门）+ `const_fn` 新测试 1**。
- **CI**：R11–R18 success（R17 `9b3f3ec` ci `50458627326`/release `50458627325`、`f3b0dc5` `50458641960`；**R18 `45c5e43` ci `50460550989` success**/release `50460551029` failure）；280–285 success；**286 域 release 仍 failure**（`f480ce7` ci success/release `50459401938` failure；二改 `54e6d48` ci `50460752344` success/release `50460752386` failure — 修复 AI 域，R20 观察）；`12d2978` ci success；**R19 推送后触发**（HEAD 为本轮状态提交；写稿时 pending；R20 核对回填）。
- **孤儿清理/提交**：**门后孤儿 0**（候选进程仅 DSH 自身；未杀任何测试进程；临时 `a.out` 文件为历史测试目录产物、无存活进程）；提交 **`5cecd2c`**（feature/docs：`l-mir/src/lower.rs` + `const_fn.rs` + 本证据 + R11/R12 证据注 + 手册 + P-35；7 文件 +131/−16；在 `54e6d48` 之上）；状态提交（05/17/22/21/三环/交接/台账/HANDOFF/manifest + hash 回填）见 `git log`。

## 3. GL-11a / GAP-28 现状（R19 后）与下一步

- 已落：const 读取/运算/浮点/`as`/静态聚合/枚举/数组长度/断言/布局内建/寄存器布局/内建泛型长度/`const fn`（最小 + 循环/赋值 + **R19 有界递归**）。
- **仍缺（GAP-28 🟡）**：位域（**OQ-U-05** 待设计）、const 泛型（**OQ-U-06** 待设计/依赖 GL-04b 用户泛型）、`const fn` **长度位置**（resolve 层未接函数调用）、`const fn` `for-each`、字符串/非零指针静态初值、长度位置比较/逻辑/浮点求值、`const fn` 局部数组/索引（R19 探测：`const fn` 里 `let a=[..]` + `a[i]` 仍「必须是常量」）。
- **R20 候选**：`const fn` 局部数组/索引 + `for-each`（常量求值器支持数组值迭代/索引，可复用 `for 整数范围` + 索引；与「长度位置」解耦）；或 `static`/`const` 字符串初值（`&str` 落 rodata + fat 指针）；或位域/const 泛型设计稿（OQ-U-05/06）；或按计划转 GAP-07/GAP-25。
- **Gate-L 未过、无发布**；GAP-28 🟡；P0 = GAP-03/07/25。
- 文档：本文件、`设计文档/05`（const fn 行）、17/22/三环 R19 注、21 §269、手册（const fn 限制）、R11/R12 证据 R19 注、`KNOWN_PITFALLS` P-35（+P-27/P-28 注）、台账、HANDOFF、manifest、交接。
