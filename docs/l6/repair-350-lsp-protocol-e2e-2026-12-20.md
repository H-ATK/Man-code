# 待修专项第 350 轮：新增 `lanc lsp` 端到端协议测试（新测试目标 `lsp`；+1）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 350 轮 = 项目 **208/240**（窗口 9/40）。
> 来源：待修 §3.2 支线（LSP）——`lanc lsp --help` 声明已实现 `initialize/initialized/shutdown/exit`、`textDocument/didOpen`/`didChange`/`hover`/`inlayHint`、`textDocument/publishDiagnostics`（323 轮帮助补全），但此前**只有 `cli.rs` 的 doctor 握手一帧 + 死 PID 目录清扫**覆盖；**hover/inlayHint/diagnostics/未知方法/shutdown 协议路径无端到端**（协议回归会静默坏掉）。
> 范围：新增 `crates/lanc/tests/lsp.rs`（新测试目标 `lsp`，+1 测试；不改产品代码）；提交 `db617e3`（基于 `f49793a`）。

## 1. 新增端到端（`lsp` 目标 +1）

`lsp_protocol_hover_inlay_diagnostics_and_shutdown`（自建 LSP 帧读写：`Content-Length` header + body）：
1. `initialize` → 能力位 `hoverProvider:true`、`inlayHintProvider:true`、`textDocumentSync:1`（全量）+ `serverInfo.name=lanc-lsp`（与已实现能力一致）；
2. `didOpen` 好源码 → `textDocument/publishDiagnostics`（空 `diagnostics:[]`）；
3. `hover`：`let y = x + 3i64` 的 `x`（0 基行 5、UTF-16 列 12）→ `contents.value` 含 `i64`；
4. `inlayHint`：推断类型 `let y` → 至少一条 `: i64`、`kind:2`（类型提示）；
5. `didChange` 类型错误（`let z: i64 = true`）→ 非空诊断含 `E-TYPE`；
6. 未知方法 `textDocument/definition`（带 id）→ JSON-RPC error `-32601`「不支持的方法」（不崩）；
7. `shutdown` → `result:null`；`exit` → 进程 exit 0；退出后 `%TEMP%/man_lsp-<pid>` 临时文档目录已回收（304/310）。

## 2. 验证（快照 `C:\tmp\man-origin-350` = `f49793a` + 1 新文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- 当前代码 **PASS（0.16s）** → 本轮**纯补覆盖、无产品代码改动、不声称 FAILED**；无残留 `man_lsp-*` 目录。
- `cargo fmt --all --check` 0；`cargo clippy -p lanc --tests -- -D warnings` 0；`cargo test -p lanc --test lsp` 1/1。
- 落盘 `db617e3`（`crates/lanc/tests/lsp.rs` 新文件 203 行；新测试目标 `lsp`；仅 own 1 新文件；base=`f49793a`）。

## 3. 主线 / CI / 发布（09:07 认证查询）

- **主线 R3 进行中**：mainline 08:53:54 取锁（至今 ≥13min，未释放）；WIP：`KNOWN_PITFALLS.md`、`crates/lanc/tests/conformance.rs`、`scripts/conformance-report.ps1`、`docs/l9.5/conformance-report.json`、`docs/l9.5/mainline-40-rounds-2026-12-20.md`、`规划清单/Man三环Gate清单.md`、`设计文档/17,21`（**未触碰**）；无新提交。
- **dev-latest 一致**（updated `00:57:33Z`：5/5+3/3）= **346 `0e41072` release success**；348 `d46be08` release in_progress；349/350 CI 触发；`9906d77`/`9716411` release cancelled；345–350 CI in_progress（windows runner 慢）→ 下轮核。
- `docs/l7/acceptance-18.8.md` §0.4 追加「09:07 复核」；§1 结论/开放项不变。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 4. 计数 / 边界 / 下一步

- **计数**：**当前 1528**（主线 R2 官方门 @`e29e424`；最终 1530）；+346/347/348 `dap` 3 + 349 `cli` 1 + 350 新测试目标 `lsp` 1 → **下一门预期 1533**（=1528+5；主线 R3 另计）；`dap` **99**、`cli` **24**、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2、`user_rw_checked` 2、**`lsp` 1**。
- 边界：LSP 未做 definition/completion/documentSymbol/rename/formatting（`capabilities` 未声明）；`documentFormattingProvider:false` 准确；`stepOut` 显式守护仍未加（347 可达场景已验证只停一次）；多线程/CFI/内联/行表回跳等长期边界；§18.8 外部开放项不变。
- 下一步（351）：核 CI/release 与 dev-latest；**取锁**：更正待修 347（R2 已落/计数）+ 回填 348/349/350/351；继续待修；观察主线 R3 提交/新待修项。
