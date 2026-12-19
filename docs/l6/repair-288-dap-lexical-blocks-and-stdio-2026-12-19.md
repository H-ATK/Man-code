# 待修专项第 288 轮：DAP 词法块结束隐藏 + 调试目标 stdio 修复（2026-12-19）

> 修复 AI 续期窗口（用户 2026-12-19：“继续。每轮结束后自动下一轮。先修能修的”；项目额度 130→160）。
> 轮次：第 288 轮 = 项目 **146/160**（续期窗口 16/30）。
> 来源：待修清单 DAP 剩余项“**词法块结束隐藏**”（`dap` 51 测试；仍没做：CFI/多帧、pause、跨平台/裸机、词法块结束隐藏）。
> 范围：`crates/lanc/src/dap.rs`、`crates/lanc/tests/dap.rs`、本证据、待修清单；不改编译器/其他 crate（主线 R23 在 l-borrow/l-mir 的 WIP 未触碰）。

## 1. 交付

**① 词法块结束隐藏（DAP Locals / `evaluate`）**
- 新增 `block_ends(src) -> Vec<u32>`：轻量扫描源码 `{}`（跳过 `"..."`/`'...'` 字面量与 `//`、`/* */`（可嵌套）注释），括号配对得 `(open_line, close_line)`；对每个声明行 L 取“声明所在最内层块”的结束行，优先级：① 更早行打开且本行之后仍开着（`open < L < close`，最内层）→ ② 本行打开且之后仍开着（`open == L < close`，函数体行参数）→ ③ 恰在本行结束（`close == L`）→ 0（无块，退回旧规则）。
  - 该优先级保证 `let g = |x| { ... }`（声明行同时打开闭包块）仍按**外层块**（函数体）算，不会被闭包块吞掉——首版未区分时 `dap_closure_dyn_and_fat_refs` 回归（`g` 出闭包后消失），已修。
- `Debugger::source_text()`：读 `self.source`；若是 `.exe`（无断点/`program=.exe` 启动）回退同名 `.man`；读不到则不做隐藏（旧行为）。
- `visible_locals()`：在原有“声明行过滤（`line > decl_line`；参数 `line >= fn_line`）”之外，若 `block_end > 0 && line > block_end` 则跳过该变量；同名遮蔽仍选最近声明行（块内遮蔽出块后，外层同名变量自动恢复可见）；Locals 与 `evaluate` 共用同一过滤（`evaluate tmp` 出块后报未知变量）。
- 已知启发式边界（源码花括号、无 DWARF 作用域表/列号）：一行内开/闭块（`if c { let x = 1 }`）、`} else { let z = ...` 等“声明行同时开块”的写法可能按外层块；`let g = |x| {` 一类已由优先级①覆盖；写进 `dap.rs` 头注释。

**② 调试目标 stdout/stderr 不再污染 DAP 协议管道（测试时发现的真 bug）**
- 现象：调试目标里执行 `print("in=@{extra}")` 时，程序的 stdout 继承了 `lanc dap` 的 stdout（DAP 协议管道），输出 `in=31` 直接插到协议帧前 → 客户端读帧错位（手工驱动抓包：`in=31Content-Length: 126...`）→ 测试端 `Disconnected`/会话中断。
- 修复：`Debugger::new` 启动调试目标时 `cmd.stdout(Stdio::null())`、`cmd.stderr(Stdio::null())`（第 288 轮；DAP 会话暂不转发程序输出——已知边界，写入头注释）。
- 该修复是新的块隐藏测试能在块内使用 `print` 的前提；现有 51 条 DAP 测试无回归。

**③ 文档**：`dap.rs` 头注释：完成项加“第 288 轮：词法块结束隐藏 + 调试目标 stdout/stderr 丢弃”；“明确没做”移除“词法块隐藏”，改为启发式边界与“不转发 `output`”；`pause`/多帧 CFI/跨平台/裸机仍列未做。

**④ 新测试** `crates/lanc/tests/dap.rs::dap_hides_block_locals_after_block`（51→**52**）
- 源码：`outer=10`、`inner=100`；`if outer > 5 { let inner=20; let tmp=outer+inner; let extra=tmp+1; print("in=@{extra}") }`；`after=30`；`result=outer+inner+after`；返回 140。断点：`let extra`（块内）与 `let result`（块后）。
- 块内停：Locals = `outer=10`、`inner=20`（块内遮蔽）；`extra`/`after` 尚未声明不可见。
- 继续到块后停：Locals = `outer=10`、`inner=100`（外层恢复）、`after=30`；**`extra` 隐藏**；`evaluate inner`=100；**`evaluate extra` 失败（不可见）**；继续退出码 140。
- 说明：`let tmp = outer + inner` 被编译器折叠，DWARF 无该变量（实测 `llvm-dwarfdump --debug-info`：`outer/inner/inner/extra/after/result`）——测试不依赖它；这也是“DAP 只显示 DWARF 发布的局部变量”的既有边界。
- 测试程序在块内 `print`：同时验证 ② 的 stdio 修复（否则协议帧被 `in=31` 破坏）。

## 2. 验证（快照 `C:\tmp\man-origin-288` = `git archive HEAD` @ `55493fe` + 本轮 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`；避开主线 R23 WIP）

- `cargo test -p lanc --test dap` → **52 passed; 0 failed; 0 ignored; 15.86s**（`dap` 51→52；新增 1）。
- 回归发现与修复：首版块结束启发式 → `dap_closure_dyn_and_fat_refs` 失败（`g` 在 `let g = |x| {` 出闭包后消失）；改为上述优先级后该测试与全量 52 通过。
- `cargo clippy -p lanc --tests -- -D warnings` → **exit 0**（5.47s）。
- `cargo fmt --all --check` → exit 0（`fa411ed` 后；见 288b）。
- 未跑全量门（协作规则：主线 R23 在跑；本轮定向 DAP 套件 + clippy；全仓计数以 R23 门为准；修复 AI 新增 DAP 测试 1 条）。
- 过程：本地手工 DAP 驱动定位 `print` 污染帧（`in=31Content-Length:...`）；`dap_hides_block_locals_after_block` 单独 6.08s、全量 15.86s 通过。
- **CI 首推失败与修复（288b）**：`aa2d02b` 的 CI `50469835197` 在 **Format** 步骤失败——新测试 1 处 `assert!(done.contains(...), "configurationDone: {done}")` 未按 rustfmt 折行（本地工作树被 fmt 过、提交版本未格式化，`cargo fmt --all --check` 漏检）；`fa411ed` 仅格式化该 assert（纯格式、行为不变）后重推。release `aa2d02b`（`50469835199`）与 `fa411ed`（`50470408101`）均 success。

## 3. 仍没做（DAP）

- 运行中 `pause`（适配器同步等调试事件，跑到断点/退出前不读新请求）；多帧/CFI 回溯；跨平台/裸机 DAP；`jmp` 链/优化尾调（`-g -O0` 下无尾调）；已知调试信息限制（行表回跳，第 273 轮）；更复杂表达式（函数/方法调用 `*p.f()`，明确不做）；DAP 不转发程序 `output`（新边界）；词法块启发式的单行块边界；`let tmp` 被折叠时无 DWARF（不显示）。

## 4. 待修更新

- 待修：轮次 288 = 146/160（窗口 16/30）；DAP 段 `51 测试` → `52 测试`、补第 288 轮条目、“仍没做”移除“词法块结束隐藏”；待修专项 ㉗；最近更新 25。
- 证据：本文件；相关 `docs/l6/dap-*.md`、`docs/l6/repair-282-verify-r14-field-move-dap-2026-12-19.md`。
