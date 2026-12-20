# 待修专项第 345 轮：`stackTrace` 按 DAP `startFrame`/`levels` 分页（`dap` 95→96）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 345 轮 = 项目 **203/240**（窗口 4/40）。
> 来源：待修 §3.2「`lanc dap` 当前剩余边界」——`stackTrace` 此前忽略 DAP 标准参数 `startFrame`/`levels`：客户端请求 `startFrame:1, levels:1` 仍回全部帧（与协议不符；大栈时客户端分页失效）。
> 范围：`crates/lanc/src/dap.rs`（`stackTrace` 分页，+13）、`crates/lanc/tests/dap.rs`（+1 端到端）、`crates/lanc/src/cli.rs`（`dap --help` 语义同步）、`crates/lanc/tests/cli.rs`（dap 帮助 needles +3）；提交 `e3ca80b`（基于 `499d75f`）。

## 1. 修复（`dap.rs::stackTrace`）

- 解析 `startFrame`（默认 0）、`levels`（默认 0 = 从 `startFrame` 起全部）；
- 返回 `frames[start .. min(start+levels, len)]`（`levels=0` 取到末尾；`startFrame` 越界 → 空列表）；
- **`totalFrames` 始终为完整帧数**；帧 `id` 仍是完整栈的 1-based 序号（`scopes`/`variables`/`evaluate` 的 `frameId` 语义不变）；
- `cli.rs` `dap --help` 语义行加：`stackTrace（startFrame/levels 分页；totalFrames=完整帧数；帧 id 仍为完整栈序号）`。

## 2. 回归（`tests/dap.rs` +1；`dap` 95→**96**）

`dap_stack_trace_honors_start_frame_and_levels`：3 帧 `deep←mid←main` 停 `deep`：
- 完整 `stackTrace` → `totalFrames=3`、id 1/2/3（deep/mid/main）；
- `startFrame=1, levels=1` → `totalFrames=3`、只回 1 帧 `id=2`（mid；不得回 id=1/3；`"id":` 计数 1）；
- `startFrame=2, levels=0` → `totalFrames=3`、只回 `id=3`（main）；
- `startFrame=9` → `totalFrames=3`、`stackFrames:[]`；
- `scopes {frameId:2}` 仍 success（id 语义不变）；`continue` → `exited exitCode=2`。
`tests/cli.rs` dap needles +3：`startFrame/levels`、`totalFrames=完整帧数`、`帧 id 仍为完整栈序号`。

## 3. 验证（快照 `C:\tmp\man-origin-345` = `499d75f` + 4 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：`startFrame=1,levels=1 应只回 id=2（mid），不得回 id=1/3`（旧返回全部 3 帧；1.85s）→ 新代码 **PASS（0.88s）**。
- **旧帮助 FAILED**：`lanc dap --help 应含 'startFrame/levels'` → 修复后通过（`cli` 23/23）。
- 全量 `cargo test -p lanc --test dap` → **95→96（21.16s）**；`cli` 23/23（1.58s）；`bin` 63/63；fmt/clippy 0；无 `sp` 残留与 `man-dap-*` 目录。
- 落盘 `e3ca80b`（`dap.rs` +13、`tests/dap.rs` +156、`cli.rs` +1/−1、`tests/cli.rs` +4；4 文件 +174/−1；仅 own 4 文件；base=`499d75f`；**未触碰主线 R2 WIP**）。

## 4. 主线 / CI / 发布（08:40 认证查询）

- **主线 R2 进行中**：mainline 08:37:41 取锁（owner「mainline R2 08:37:41」）；WIP 含 `l-borrow`/`l-codegen-llvm`/`l-hir`/`l-mir`/`lanc/src/audit.rs`/`KNOWN_PITFALLS.md` 等（未触碰）。无新主线提交。
- CI：343 `dcf800f` CI `50560027776` in_progress、release `50560027780` cancelled；344 `98bee1c` CI `50560292921` in_progress、release `50560292858` cancelled；`1b6694b` release `50560013442` in_progress；345 `e3ca80b` CI queued/release pending；`67119c9`/`e1890e1`/`bdac8e8`/`499d75f` CI in_progress（windows runner 慢）→ 下轮核。
- **dev-latest 仍 `00:31:45Z` 一致（5/5+3/3）= 342 release**（linux 00:26:36；windows 00:31:41）。
- `docs/l7/acceptance-18.8.md` §0.4 追加「08:40 复核」；§1 结论/开放项不变。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 计数 / 边界 / 下一步

- **计数**：**当前 1523**（主线 R1 官方门）；R1 门后 +343/344/345 各 `dap` +1 → **下一门预期 1526**（=1523+3；主线 R2 另计）；`dap` **96**、`cli` 23、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2。
- 边界：`stepOut` 返回地址已有用户断点守护仍未加（未复现危害）；`stepIn` 进入外部/运行时函数仍停 `0x...`；多线程/CFI/内联/行表回跳等长期边界；§18.8 外部开放项不变。
- 下一步（346）：核 CI/release 与 dev-latest；待修回填 346（=204/240、窗口 5/40、最近更新 83；若主线仍持锁则 345+346 合并补填）；继续待修；观察主线 R2 动向。
