# 待修专项证据索引（修复 AI · 窗口 342–381，2026-12-20）

> 本文件是 `docs/l6/repair-*.md` 的**导航索引**（每轮一条：轮次 → 证据文件 → 一句话内容），由修复 AI 第 378 轮补建。
> 权威状态仍以 `规划清单/Man语言-待修清单.md`（轮次/计数/主线状态）与 `docs/l7/acceptance-18.8.md` §0.4（逐轮复核）为准；本索引只做导航，不替代证据正文。
> 计数口径：R4 最终 **1542** → R5 落盘/门 1552 @`6dcdf6f`、最终 **1554** → 本窗口 367–377 新增 11 个测试 → 下一门预期 **1565**（+ R6 2 个测试，R6 门/收口待主线确认）。

## 1. 读法

- 每轮证据文件含：来源/动机 → 修复（或「纯补覆盖」声明）→ 新增端到端 → 验证（快照/旧代码 FAILED 对照/计数）→ 主线/发布/计数快照。
- 「旧代码实测 FAILED → 新代码 PASS」= 真 bug 修复（有回归抓取力）；「当前代码通过（纯补覆盖）」= 只加测试、不改产品代码（诚实标注，不声称 FAILED）。
- 快照目录 `C:\tmp\man-origin-3xx`（工作区外临时）；复跑命令与 `CARGO_TARGET_DIR` 见各文件「验证」节。

## 2. 逐轮索引

| 轮 | 证据文件 | 内容 |
|---|---|---|
| 342 | [`repair-342-dap-exception-info-capability-2026-12-20.md`](repair-342-dap-exception-info-capability-2026-12-20.md) | 待修专项第 342 轮（新窗口 342–381 首轮）：DAP 能力位 `supportsExceptionInfoRequest` 与已实现请求一致（`dap` 92→93） |
| 343 | [`repair-343-dap-unsupported-breakpoints-rejected-2026-12-20.md`](repair-343-dap-unsupported-breakpoints-rejected-2026-12-20.md) | 条件断点/命中次数/日志点不支持时不得静默当普通断点（`dap` 93→94） |
| 344 | [`repair-344-dap-stepin-indirect-return-2026-12-20.md`](repair-344-dap-stepin-indirect-return-2026-12-20.md) | `stepIn` 在间接调用返回行端到端（补 307/304 边界；`dap` 94→95） |
| 345 | [`repair-345-dap-stacktrace-paging-2026-12-20.md`](repair-345-dap-stacktrace-paging-2026-12-20.md) | `stackTrace` 按 DAP `startFrame`/`levels` 分页（`dap` 95→96） |
| 346 | [`repair-346-dap-malformed-requests-2026-12-20.md`](repair-346-dap-malformed-requests-2026-12-20.md) | 畸形/未知 DAP 请求健壮性端到端（不 panic/不挂起；`dap` 96→97） |
| 347 | [`repair-347-dap-stepout-return-bp-2026-12-20.md`](repair-347-dap-stepout-return-bp-2026-12-20.md) | `stepOut` 返回地址恰有用户断点的可达场景端到端（`dap` 97→98） |
| 348 | [`repair-348-dap-running-scopes-variables-2026-12-20.md`](repair-348-dap-running-scopes-variables-2026-12-20.md) | 运行中 `scopes`/`variables` 立即 failure 端到端（333 分支补齐回归；`dap` 98→99） |
| 349 | [`repair-349-env-json-version-contract-2026-12-20.md`](repair-349-env-json-version-contract-2026-12-20.md) | `lanc env --json` / `lanc env` / `lanc --version` 契约一致性端到端（`cli` 23→24） |
| 350 | [`repair-350-lsp-protocol-e2e-2026-12-20.md`](repair-350-lsp-protocol-e2e-2026-12-20.md) | 新增 `lanc lsp` 端到端协议测试（新测试目标 `lsp`；+1） |
| 351 | [`repair-351-doctor-d8-missing-and-json-contract-2026-12-20.md`](repair-351-doctor-d8-missing-and-json-contract-2026-12-20.md) | `doctor` 无 `--target` 时 D8 整项消失（漏 `checks.push`）修复 + `--json`/文本契约端到端（`cli` 24→25） |
| 352 | [`repair-352-doctor-target-missing-value-2026-12-20.md`](repair-352-doctor-target-missing-value-2026-12-20.md) | `doctor --target` 缺值/后接选项静默忽略修复（`cli` 25→26） |
| 353 | [`repair-353-cli-bad-args-new-env-lsp-2026-12-20.md`](repair-353-cli-bad-args-new-env-lsp-2026-12-20.md) | 选项形/空名参数校验——`new` / `env` / `lsp` 三处静默吞坏参数（`cli` 26→27） |
| 354 | [`repair-354-dap-invalid-variables-reference-2026-12-20.md`](repair-354-dap-invalid-variables-reference-2026-12-20.md) | 无效 `variablesReference` 不得静默回寄存器（`dap` 99→100） |
| 355 | [`repair-355-lsp-inlayhint-range-2026-12-20.md`](repair-355-lsp-inlayhint-range-2026-12-20.md) | `textDocument/inlayHint` 按请求 `range` 过滤（`lsp` 1→2） |
| 356 | [`repair-356-lsp-didclose-2026-12-20.md`](repair-356-lsp-didclose-2026-12-20.md) | 支持 `textDocument/didClose`（清该文件诊断 + 释放映射；`lsp` 2→3） |
| 357 | [`repair-357-target-pkg-extra-args-2026-12-20.md`](repair-357-target-pkg-extra-args-2026-12-20.md) | `target` / `pkg` 多余参数校验（`cli` 27→28） |
| 358 | [`repair-358-cli-pkg-order-and-dup-file-2026-12-20.md`](repair-358-cli-pkg-order-and-dup-file-2026-12-20.md) | CLI 校验收尾——`pkg` 错误优先级 + `target add --file` 重复选项（`cli` 28→29） |
| 359 | [`repair-359-dap-foreign-file-breakpoints-2026-12-20.md`](repair-359-dap-foreign-file-breakpoints-2026-12-20.md) | 别的文件的断点不得按主源行表验证/安装（`setBreakpoints` 校验主源；`dap` 100→101） |
| 360 | [`repair-360-doctor-portable-manifest-hardening-2026-12-20.md`](repair-360-doctor-portable-manifest-hardening-2026-12-20.md) | 便携包 D16 清单条目硬化 + doctor 状态词表更正（`cli` 29→30） |
| 361 | [`repair-361-doctor-portable-empty-files-2026-12-20.md`](repair-361-doctor-portable-empty-files-2026-12-20.md) | D16 空 `files` 清单不得报「便携包完整」（`cli` 30→31） |
| 362 | [`repair-362-lsp-hover-null-and-freshness-2026-12-20.md`](repair-362-lsp-hover-null-and-freshness-2026-12-20.md) | LSP `hover` 的「没有可 hover」路径与编辑后新鲜度（`lsp` 3→4）+ dev-latest 中间态核清 |
| 363 | [`repair-363-doctor-warning-status-contract-2026-12-20.md`](repair-363-doctor-warning-status-contract-2026-12-20.md) | doctor warning 状态契约（360 词表更正的 warning 场景闭环；`cli` 31→32）+ dev-latest 358 release 终核 |
| 364 | [`repair-364-fmt-crlf-and-linux-cfg-fix-2026-12-20.md`](repair-364-fmt-crlf-and-linux-cfg-fix-2026-12-20.md) | `fmt` CRLF 覆盖（`fmt` 6→7）+ **P0 回归修复：359 漏 `#[cfg(windows)]` 致 Linux 构建失败**（release linux-full 失败；`dap.rs` 修复） |
| 365 | [`repair-365-lsp-syntax-diag-and-sweep-flake-2026-12-20.md`](repair-365-lsp-syntax-diag-and-sweep-flake-2026-12-20.md) | LSP 语法错误诊断映射与恢复（`lsp` 4→5）+ 消除 `lsp_sweeps_dead_man_lsp_dirs_on_start` 的 PID 复用 flake |
| 366 | [`repair-366-doctor-d12-in-package-2026-12-20.md`](repair-366-doctor-d12-in-package-2026-12-20.md) | doctor D12 包内自检正/负路径（`cli` 32→33） |
| 367 | [`repair-367-dap-frameid-default-and-r5-notes-2026-12-20.md`](repair-367-dap-frameid-default-and-r5-notes-2026-12-20.md) | DAP `frameId` 0/负数/缺省 → 当前帧默认语义（`dap` 101→102）+ R5 落盘见闻 + 全量 dap 后 16 个临时目录泄漏清理 |
| 368 | [`repair-368-dap-tempdir-leak-fix-2026-12-20.md`](repair-368-dap-tempdir-leak-fix-2026-12-20.md) | 消除全量 dap 后的 `man-dap-*` 临时目录泄漏（测试稳健）+ dev-latest 364 修复版一致 |
| 369 | [`repair-369-new-project-build-run-e2e-2026-12-20.md`](repair-369-new-project-build-run-e2e-2026-12-20.md) | `lanc new` 脚手架 → `lanc build` → `lanc run` 端到端（`cli` 33→34） |
| 370 | [`repair-370-target-file-tar-traversal-2026-12-20.md`](repair-370-target-file-tar-traversal-2026-12-20.md) | `target add --file` 装包路径穿越修复 + `.tar` 安装正路径（`checks` 365→366） |
| 371 | [`repair-371-target-remove-traversal-2026-12-20.md`](repair-371-target-remove-traversal-2026-12-20.md) | `target remove` 的 triple 路径穿越修复（删 targets 之外任意目录）+ 回归（`checks` 366→367） |
| 372 | [`repair-372-utf8-bom-toml-2026-12-20.md`](repair-372-utf8-bom-toml-2026-12-20.md) | UTF-8 BOM 容忍（`mans.toml` / `mans.lock` / `target.toml`）+ 端到端（`checks` 367→369） |
| 373 | [`repair-373-single-file-multi-input-2026-12-20.md`](repair-373-single-file-multi-input-2026-12-20.md) | 单文件命令不再静默「后者赢」（多输入文件一律 exit 2）（`cli` 34→35） |
| 374 | [`repair-374-lsp-inlayhint-char-boundary-2026-12-20.md`](repair-374-lsp-inlayhint-char-boundary-2026-12-20.md) | LSP `inlayHint` 字符级 range 边界（start 含 / end 排他）（`lsp` 5→6） |
| 375 | [`repair-375-help-single-file-flags-2026-12-20.md`](repair-375-help-single-file-flags-2026-12-20.md) | 顶层 `lanc --help` 补齐单文件编译选项（文档准确性）（`cli` 35→36） |
| 376 | [`repair-376-d16-manifest-bytes-2026-12-20.md`](repair-376-d16-manifest-bytes-2026-12-20.md) | D16 校验 manifest 的 `bytes` 字段（此前只校 sha256）+ 回归（`checks` 369→370） |
| 377 | [`repair-377-target-tar-garbage-and-error-paths-2026-12-20.md`](repair-377-target-tar-garbage-and-error-paths-2026-12-20.md) | 空/过短 `.tar` 不再误报「缺 target.toml」+ `--file` 负路径闭环（`checks` 370→371） |

## 3. 本窗口（342–377）成果摘要

- **真 bug 修复（旧代码实测 FAILED → 新 PASS）**：351（doctor 无 `--target` 时 D8 整项消失）、352（`doctor --target` 缺值静默忽略）、353（`new`/`env`/`lsp` 吞坏参数）、354（无效 `variablesReference` 静默回寄存器）、355（`inlayHint` 忽略 range）、356（`didClose` 未清诊断）、357/358（`target`/`pkg` 多余参数、`--file` 重复、错误优先级）、359（别的文件断点按主源行表验证）、360（D16 畸形条目/`../` 路径静默跳过）、361（D16 空 `files` 报完整）、**364（P0：359 漏 `#[cfg(windows)]` 致 Linux 构建失败 / release linux-full 失败；6ad8b2c 修后 release Linux 段 success；后续 dev-latest：358→6ad8b2c→31108e3→0107cd8）**、**370（`target add --file` tar 条目路径穿越 → 写出 targets 之外）**、**371（`target remove ../x` 删 targets 之外任意目录）**、**372（UTF-8 BOM TOML：mans.toml/mans.lock/target.toml 被记事本/PowerShell 保存后 build/lock/verify/add 失败/误报）**、**373（单文件命令多输入静默「后者赢」：`--check a b` 只查 b）**、**376（D16 不校 manifest `bytes` 字段）**、**377（空/过短 `.tar` 误报「缺 target.toml」）**。
- **纯补覆盖 / 测试稳健（当前代码通过，诚实标注、不声称 FAILED）**：342–350（DAP exceptionInfo/拒绝不支持断点/stepIn 间接返回/stackTrace 分页/畸形请求/stepOut 返回断点/运行中 scopes+variables；env/version 契约；LSP 协议 e2e）、362（hover null 路径与新鲜度）、363（doctor warning 契约）、365（LSP 语法错误诊断映射+恢复；**并修 `lsp_sweeps_dead_man_lsp_dirs_on_start` PID 复用 flake**）、366（doctor D12 包内自检正/负路径）、367（DAP frameId 0/负数/缺省默认语义）、368（**修全量 dap 后 `man-dap-*` 目录泄漏 16→0**）、369（`new`→`build`→`run` 端到端）、374（inlayHint 字符级 range 边界）、375（顶层 `--help` 补齐单文件选项）。
- **窗口计数**：R4 最终 **1542** → R5 最终 **1554**（R5 门 1552 @`6dcdf6f` + 365 lsp 1 + 366 cli 1；R5 自身 3 测试含在门内）→ 367–377 再 **+11**（367 dap、369 cli、370/371 checks 1+1、372 checks 2、373 cli、374 lsp、375 cli、376/377 checks 1+1）→ 下一门预期 **1565**；R6 另有 2 个测试（`ref_container_borrow.rs`），R6 门/收口后按主线口径对齐（预计 1567，以 R6 收口为准）。
- **口径**：Gate-L 未过、无发布；dev-latest 仅滚动预发布（当前一致 `0107cd8` = 370 修复版）；D90 后完成度约 60–65%（主线口径）。

## 4. 历史缺口/说明

- 272/294 轮未单独建 `repair-*.md`（272 已在 `repair-final-audit-2026-12-19.md` 说明；属 306 前历史窗口，不影响本索引 342–377 完整性）。
- 引用一致性自检（378 轮）：待修清单引用 108 个 `repair-*.md`、acceptance 引用 8 个 → **均存在、0 断链**；342–377 连续无缺。
- 主线证据在 `docs/l9.5/`（`gap-03-*.md`、`mainline-40-rounds-2026-12-20.md` 等）；本索引只覆盖修复 AI 的 `docs/l6/repair-*`。

