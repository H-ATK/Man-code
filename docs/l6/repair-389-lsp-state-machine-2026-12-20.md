# 待修专项第 389 轮：LSP 状态机（initialize 前/重复 initialize/shutdown 后/非法 params）（`lsp` 7→8）（2026-12-20）

> 修复 AI 新窗口（383–422）第 7 轮；项目 **247/280**；goal 轮次头 6/40。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/lsp.rs`（+68）、`crates/lanc/tests/lsp.rs`（+1 端到端，+113）；提交 `b79fa16`（基于 `ce5360b`）。

## 1. 旧行为（协议实测，LSP 规范 3.x）

| 场景 | 旧行为 | 规范 |
|---|---|---|
| initialize 前 `hover` | `{"result":null}` | error `-32002` ServerNotInitialized |
| initialize 前 `shutdown` | `{"result":null}` | error `-32002` |
| initialize 前 `didOpen` 通知 | 照常处理并推诊断 | 忽略（initialize 前不得发通知） |
| initialize 前未知方法 | `-32601` | `-32002` |
| 重复 `initialize` | 接受并再次回 capabilities | error `-32600` InvalidRequest |
| `shutdown` 后 `hover`/重复 `shutdown` | 仍回 `result:null` | error `-32600` InvalidRequest |
| `initialize` 缺 params / params 非对象 | 照常回 capabilities | error `-32602` InvalidParams |
| 未 shutdown 直接 `exit` | exit 1（已符合） | exit 1 ✓ |
| shutdown 后 `exit` | exit 0（已符合） | exit 0 ✓ |

## 2. 修（`lsp.rs`）

- `State` 加 `initialized: bool`；`reply_error(out, id, code, message)` 助手。
- 循环入口状态机（`method != "exit"` 时）：
  1. `!initialized && method != "initialize"` → 有 id 回 `-32002`「Server not initialized（请先发 initialize）」；通知忽略；`exit` 仍走原退出码逻辑；
  2. `initialized && !shutdown && method == "initialize"` → `-32600`「initialize 只能发一次」；
  3. `shutdown` → 有 id 回 `-32600`「server 已 shutdown，不再处理请求」；通知忽略；`exit` 仍按 shutdown 状态给 0/1。
- `initialize` 分支：`params` 必须为对象（缺/非对象 → `-32602`「initialize 需要 params 对象（含 capabilities）」）；`params:{}` 仍接受（`lanc doctor` D10 握手兼容）；成功后 `initialized = true` 再回 capabilities。
- 未改正常路径：didOpen/didChange/hover/inlayHint/didClose、未知方法 `-32601`、坏帧忽略、`exit` 退出码；`shutdown` 二次现在 `-32600`。

## 3. 新增端到端（`lsp` 7→**8**）

`lsp_state_machine_before_init_duplicate_init_and_after_shutdown`：
- 会话 A：init 前 `hover`/`shutdown` → **-32002**（无 result）；init 前 `didOpen` 被忽略（不推诊断——后读 `-32602` 帧证明）；`initialize` params=123 → **-32602**；缺 params → **-32602**；`params:{}` → 成功（serverInfo）；重复 initialize → **-32600**；shutdown → null；再 shutdown/hover → **-32600**；`exit` → **0**；
- 会话 B：未 shutdown 直接 `exit` → **1**（既有行为保持）；
- 会话 C：initialize 后 didOpen 空诊断 + hover 命中 `i64` + shutdown（正常路径不误伤）。

## 4. 验证（快照 `C:\tmp\man-origin-389` = `ce5360b` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：initialize 前 hover 旧回 `{"result":null}`（2.00s；touch mtime 重编）→ 新代码 PASS。
- 全量 `lsp` **7→8（2.95s）**；`cli` **44/44（6.90s）**（含 doctor LSP 握手/D10、`lsp --help` 等不回归）；`bin` 63/63；`checks doctor` 4/4；fmt/clippy 0；`musl` 跨目标 check 0；清 `man_lsp-*`。
- 落盘 `b79fa16`（`lsp.rs` +68、`tests/lsp.rs` +113；仅 own 2 文件；base=`ce5360b`）。

## 5. 主线 / 发布 / 计数（11:31）

- **主线**：R4/R5/R6/R7 已落/收口（R7 门 1572/最终 1577；诊断码 102）；**R8 WIP 已开始**：`crates/l-mir/src/lower.rs` 有未提交改动（**未触碰**；无锁）。
- **dev-latest 一致**（`03:27:56Z`）= `d9bcd27`（384）release success；`7eec093`（387）release **in_progress**、`96f4ae2`（388）**pending**、`b79fa16` 将触发；`0cbbe15`/`97f0853`/`ecadc15` cancelled → 下轮核终态。
- **计数**：当前 **1577**（R7 最终）；387 `cli`+2、388 `cli`+1、389 `lsp`+1 → **下一门预期 1581**；`lsp` **8**、`cli` 44、`dap` 102、`fmt` 7、`checks` 372（373 含 1 ignored）、`test_cmd` 25、`replace_drop` 2、bin 63；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（389=247/280；计数 1581；本轮 389 说明）；保持 ~42 KB。
- 下一步（390）：核 dev-latest（`7eec093`/`96f4ae2`/`b79fa16` release）与 **R8 动向**；继续发现型修复/待修（避开 R8 WIP）；修完即删。
