# 待修专项第 323 轮：`lanc lsp --help` / `lanc dap --help` 补全真实能力 + 主帮助指向（2026-12-20）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339；跨 12-19→12-20）。
> 轮次：第 323 轮 = 项目 **181/200**（窗口 24/40）。
> 来源：待修 §3.2 CLI 帮助（309 统一子命令 `--help`、314 任意位置、315/319 `lanc test` 帮助后，**`lsp`/`dap` 帮助仍只有一句**：「LSP/DAP 服务端（stdio）」）。实际已实现的能力（LSP 6 方法 + 诊断推送；DAP 16 请求 + pause/断点/单步/变量/保活脱离语义）在 `--help` 里完全看不到；主帮助 lsp/dap 行也未指向 `--help`。
> 范围：`crates/lanc/src/cli.rs`（`subcommand_help("lsp"/"dap")` + `usage_text` lsp/dap 行）、`crates/lanc/tests/cli.rs`（扩展子命令帮助测试）；提交 `0b73a78`（基于 `80aeb1b`）。

## 1. 改动

- **`lanc lsp --help`**：列出已实现方法——`initialize` / `initialized` / `shutdown` / `exit`；`textDocument/didOpen`、`textDocument/didChange`、`textDocument/hover`、`textDocument/inlayHint`；服务端推送 `textDocument/publishDiagnostics`（源码 `lsp.rs` 实际分发为准）。
- **`lanc dap --help`**：列出 16 个已实现请求——`initialize` / `launch` / `configurationDone` / `setBreakpoints` / `threads` / `stackTrace` / `scopes` / `variables` / `evaluate` / `next` / `stepIn` / `stepOut` / `continue` / `pause` / `terminate` / `disconnect`（源码 `dap.rs` 实际 match 分支为准）；
  语义：断点（`setBreakpoints` 按源码行）；单步（`stepIn` 进调用；`next`/`stepOut` 越过调用，返回地址临时断点）；运行中 `pause`（`reason=pause`；暂停时清理未决步进）；`scopes`/`variables`/`evaluate`（需 `-g`）；`terminate` 结束目标；`disconnect(terminateDebuggee=false)` 保活脱离（含 pause/断点/单步停住时解冻放行）。
- **主帮助**：`lanc lsp` 行 → 「LSP 服务端（stdio JSON-RPC；详见 `lanc lsp --help`）」；`lanc dap` 行 → 「DAP 服务端（stdio；Windows x64 断点/单步/pause/变量；详见 `lanc dap --help`）」。
- 测试（`tests/cli.rs::subcommand_help_flags_print_usage_without_side_effects` 扩展，不增测试数）：`lsp --help` 5 needles（`textDocument/hover`、`inlayHint`、`publishDiagnostics`、`shutdown`、`didChange`）；`dap --help` 6 needles（`setBreakpoints`、`stepOut`、`pause`、`evaluate`、`terminate`、`disconnect(terminateDebuggee=false)`）；主帮助 `lanc lsp --help` / `lanc dap --help` 指针。
- 过程：首版 lsp 帮助写「didOpen、didChange、hover、inlayHint」→ 测试按完整方法名 `textDocument/hover` 失败 → 帮助改为完整方法名后通过（说明测试在查真实文本）。

## 2. 验证（快照 `C:\tmp\man-origin-323` = `80aeb1b` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧帮助实测 FAILED**：`lanc lsp --help 应含 'textDocument/hover'`（旧帮助仅「用法：lanc lsp\n LSP 服务端…」，1.45s）；修复后通过（1.06s）。
- `cargo test -p lanc --test cli` → **21 passed / 0 failed（2.01s）**；`--test checks help` → 2/2；`--bin lanc` → 63/63；fmt/clippy 0。
- 落盘 `0b73a78`（`cli.rs` +4/−4、`tests/cli.rs` +42；2 文件 **+46/−4**；仅 own 2 文件；base=`80aeb1b`）。

## 3. CI / 发布（01:37 认证查询）

- **dev-latest 一致**（updated `17:34:12Z`）：`SHA256SUMS` 5/5 **OK**、`SHA256SUMS-linux` 3/3 **OK**；= **318 `68a793a` release success**（deb 172,601,874 B @17:29:19Z；linux sums @17:29:21Z；windows full 153,195,761 B @17:34:04Z；`SHA256SUMS` @17:34:12Z）。
- 319/320/321 release 均 **cancelled**（并发取消≠失败）；322 `a31b77d` release `50517752231` in_progress；323 `0b73a78` CI/release 触发；`e2240f7` CI success；`80aeb1b`/`43a1ae0`/`a31b77d`/`ddac1fa`/`d1abdf9`/`1c96cf2`/`2a7883ec` CI 仍在 windows runner 排队/in_progress → **下轮（324）核 322/323 CI 与 release 后 dev-latest**（更新则 §0.4 追加）。
- `docs/l7/acceptance-18.8.md` §0.4 追加「01:37 最终核对」；§1 结论/开放项不变。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 4. 计数 / 主线 / 边界

- **计数**：当前 1497（R40 稳定树门）；317–320 各 `dap` +1、321/322 各 `test_cmd` +1；323 不增测试（扩展帮助测试）→ **下一门预期 1503**（=1497+6；主线新轮另计）；`dap` 78、`cli` 21、`test_cmd` 24、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **主线**：R1–R40 收口；`e96c0b6` 回填；当前无新主线轮/无锁。
- 边界：`lanc dap --help` 如实列「Windows x64」；DAP 未实现请求（如 `source`/`setVariable`/`setExceptionBreakpoints`）不列；LSP 未实现方法（definition/references/rename/completion 等）不列；其余 DAP/`lanc test`/静态目录/§18.8 边界不变。
