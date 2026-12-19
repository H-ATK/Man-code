# 待修专项第 336 轮：`lanc --help` 主帮助与真实行为同步（纠 F-4 撤销后 overflow 默认说明 + build/run/target/edit/audit/new/env 行）（2026-12-20）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339；跨 12-19→12-20）。
> 轮次：第 336 轮 = 项目 **194/200**（窗口 37/40）。
> 来源：待修 §3.2 CLI 文档/帮助（309/314/315/319/323/324/334 改子命令帮助后，**主帮助 `lanc --help` 仍有多处过期/不一致**）：
> ① 最严重：overflow 说明仍写「默认跟随 -O：-O0/-O1 检查、-O2 起回绕，规格 F-4」——**F-4 已撤销（D70）**：默认所有 -O 级别都检查溢出，`--overflow-checks=off` 才显式回绕；
> ② `build` 行只写 `[-O2]`（缺 `-O0..-O3|-Os`/`--freestanding`/`--overflow-checks=on|off`、默认 -O2 未写）；③ `target list|add|remove [--file]` 不准确；④ `edit` 写 `[--script F] [--keys F] —— TUI 编辑器`（实际 `--script <命令文件> | --keys <按键文件>`，且全屏前端未接入）；⑤ `audit` 未提账本列/`E-UNSAFE-REASON`；⑥ `new` 未写名字规则；⑦ `env` 未说明 `--json` 可省/始终输出 JSON。
> 范围：`crates/lanc/src/cli.rs`（`usage_text()` 主帮助 7 处）、`crates/lanc/tests/cli.rs`（主帮助断言 +14 needles +2 反断言）；提交 `16aa6c2`（基于 `8f8ef0f`）。

## 1. 改动（`usage_text()`）

- overflow 说明：`默认跟随 -O：-O0/-O1 检查、-O2 起回绕，规格 F-4` → **`默认所有 -O 级别都检查溢出（D70；F-4 已撤销）；=off 显式回绕；unchecked {} 仍 nsw/nuw`**；
- `new`：`（名字只能含字母/数字/_/-）`；
- `build`：`[--target T] [-O0..-O3|-Os] [--freestanding] [--overflow-checks=on|off]`、`包构建默认 -O2`；`run`：`默认 -O2`；
- `target`：`list | add <triple> | add --file <目录|.tar> | remove <triple>`（离线装目标包含 `target.toml`）；
- `edit`：`[--script <命令文件> | --keys <按键文件>] —— 编辑器核心（脚本驱动/按键记录；全屏前端未接入）`；
- `audit`：`unsafe 账本（unsafe 块/Cap 构造/用户地址/用户拷贝；缺理由 E-UNSAFE-REASON）`；
- `env`：`（--json 可省，始终输出 JSON）`。

## 2. 回归测试（`tests/cli.rs::subcommand_help_flags_print_usage_without_side_effects` 扩展；不增测试数）

- 主帮助 +14 needles：`默认所有 -O 级别都检查溢出`、`F-4 已撤销`、`-O0..-O3|-Os`、`--overflow-checks=on|off`、`包构建默认 -O2`、`add <triple>`、`add --file <目录|.tar>`、`remove <triple>`、`--script <命令文件>`、`--keys <按键文件>`、`全屏前端未接入`、`E-UNSAFE-REASON`、`名字只能含字母/数字/_/-`、`始终输出 JSON`；
- 反断言：主帮助**不得**再含 `TUI 编辑器`、`默认跟随 -O`。
- **旧帮助实测 FAILED**：`主帮助应含 '默认所有 -O 级别都检查溢出'`（1.23s 级）→ 修复后通过（1.30s）。

## 3. 验证（快照 `C:\tmp\man-origin-336` = `8f8ef0f` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- `cargo test -p lanc --test cli` → **22 passed / 0 failed（1.82s）**；`--bin lanc` → 63/63；fmt/clippy 0。
- 落盘 `16aa6c2`（`cli.rs` +13/−8、`tests/cli.rs` +32；2 文件 +44/−9；仅 own 2 文件；base=`8f8ef0f`）。

## 4. CI / 发布（02:27 认证查询）

- dev-latest 仍 `18:22:08Z` 一致（5/5+3/3；= 329 `68b7dbc` release）；333 `a79991f` release in_progress；334 `4149dbf` release **cancelled**（并发）；335 `a570de5` release pending；`56c449e`/`7ccb5db`/`4149dbf`/`3d63dfd`/`f6098cb`/`a79991f`/`fde9464`/`8f8ef0f` CI 仍在 windows runner 排队；336 `16aa6c2` CI 触发 → **下轮（337）核 333/335 release 最终 dev-latest**。
- `docs/l7/acceptance-18.8.md` §0.4 追加「02:27 复核」；§1 结论/开放项不变（336 为帮助文案同步）。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 计数 / 主线 / 边界

- **计数**：当前 1497（R40 稳定树门）；317–320 各 `dap` +1、321/322 各 `test_cmd` +1、325 `checks`/`cli` 各 +1、326 `dap` +1、327 `dap` +2、328 `dap` +2、329 `dap` +2、330 `checks` +1、331 `dap` +1、332 `dap` +1、333 `dap` +1、334 `dap` +1、335 `dap` +1；336 不增测试（扩主帮助断言）→ **下一门预期 1518**（=1497+21；主线新轮另计）；`dap` 90、`cli` 22、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **主线**：R1–R40 收口；`e96c0b6` 回填；当前无新主线轮/无锁。
- 边界：主帮助仍不展开 `lanc test` 各选项全表（指 `lanc test --help`）；`--loop-vec-width` 等顶层选项不在子命令帮助；`stepOut` 返回地址已有用户断点守护仍未加（未复现危害）；多线程/CFI/内联/行表回跳/间接返回行 `stepIn` 等不变；§18.8 开放项不变。
