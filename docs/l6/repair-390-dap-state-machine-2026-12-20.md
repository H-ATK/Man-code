# 待修专项第 390 轮：DAP 状态机（initialize 前/重复 initialize/未 launch 的 continue·单步/重复 launch）（`dap` 102→103）（2026-12-20）

> 修复 AI 新窗口（383–422）第 8 轮；项目 **248/280**；goal 轮次头 7/40。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/dap.rs`（+31）、`crates/lanc/tests/dap.rs`（+1 端到端，+130）；提交 `85bda92`（基于 `cab4de9`）。

## 1. 旧行为（DAP 协议实测，stdin 关闭后即退）

| 场景 | 旧行为 |
|---|---|
| initialize 前 `threads`/`continue`/`setBreakpoints`/`launch` | 照常回 `success:true`（`threads:[]`；`continue` 假报已继续；`launch x.exe` 报「找不到可执行文件」而非状态错误） |
| 重复 `initialize` | 被接受，并**再发一次** `initialized` 事件 |
| 未 launch+configurationDone 时 `continue`/`next`/`stepIn`/`stepOut` | 回 `success:true` 后空转（`resume` 无 debugger 直接返回）——客户端以为已继续 |
| 成功 `launch` 后再 `launch` | 静默覆盖 `cfg`/重建 |
| `configurationDone` 无 launch | 已正确报「configurationDone 之前没有 launch」（既有 ✓） |
| `disconnect` 提前发 | 已允许（保持） |
| launch 前 `evaluate` 纯表达式 `1+2` → 3 | 既有行为（346 测试显式断言），**保持** |
| 无 debugger 的 `threads`/`scopes`/`variables` 空结果 | 既有行为，**保持** |

## 2. 修（`dap.rs`）

- `Adapter.initialized: bool`（`new()` 置 false）。
- `handle()` 入口状态机：
  - `!initialized && command != "initialize" && command != "disconnect"` → Err「DAP 会话尚未 initialize（先发 initialize）」；
  - `debugger.is_none() && matches!(command, "continue"|"next"|"stepIn"|"stepOut")` → Err「尚未 launch（没有调试目标）；先 launch + configurationDone 再继续/单步」。
- `initialize` 分支：`if self.initialized` → Err「initialize 只能发一次（DAP 会话已初始化）」；成功后置 `initialized = true` 再回 capabilities + `initialized` 事件。
- `launch` 分支：`if self.launch.is_some() || self.debugger.is_some()` → Err「已经 launch 过（一次会话只能 launch 一次；重启用 disconnect 后新会话）」；**失败 launch 不占位可重试**（346 行为保持）。
- 未改：`configurationDone` 既有「之前没有 launch」、`disconnect` 提前/随意、`terminate`、`pause`（已停/无目标回 success 的既有设计）、`evaluate` 纯表达式、`threads`/`scopes`/`variables` 无 debugger 空结果、未知命令「不支持的 DAP 请求」。

## 3. 新增端到端（`dap` 102→**103**）

`dap_state_machine_before_init_duplicate_init_and_launch_once`：
- 会话 A：initialize 前 `threads`/`continue`/`setBreakpoints`/`launch` → 均失败「尚未 initialize」；initialize 成功 + `initialized` 事件；重复 initialize 失败「只能发一次」，且**下一条消息是 threads 响应**（无第二个 `initialized` 事件）；未 launch 的 `continue`/`next`/`stepIn`/`stepOut` → 失败「尚未 launch」；合法 `launch` 成功、再 `launch` 失败「已经 launch 过」、`disconnect` 成功退出；
- 会话 B：initialize 前 `disconnect` 允许（成功并退出）。

## 4. 验证（快照 `C:\tmp\man-origin-390` = `cab4de9` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：initialize 前 `threads` 旧回 `success:true, threads:[]`（1.67s；touch mtime 重编）→ 新 PASS。
- 全量 `dap` **102→103（26.01s）**；`cli` 44/44（6.84s）；`lsp` 8/8；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清 `man-dap-*`。
- 落盘 `85bda92`（`dap.rs` +31、`tests/dap.rs` +130；仅 own 2 文件；base=`cab4de9`）。

## 5. 主线 / 发布 / 计数（11:36）

- **主线**：R4/R5/R6/R7 已落/收口（R7 门 1572/最终 1577；诊断码 102）；**R8 WIP 进行中**：`crates/l-mir/src/lower.rs` 改动 + 新 `crates/lanc/tests/init_flow.rs`（未提交/无锁；**未触碰**）。
- **dev-latest 中间态**（`03:35:04Z`：linux 已更新；`SHA256SUMS`/win 仍 `03:27:56/53`=`d9bcd27`）；`7eec093` release **in_progress**、`b79fa16` **pending**、`96f4ae2` cancelled、`85bda92` 将触发 → 下轮核终态。
- **计数**：当前 **1577**（R7 最终）；387 `cli`+2、388 `cli`+1、389 `lsp`+1、390 `dap`+1 → **下一门预期 1582**；`dap` **103**、`lsp` 8、`cli` 44、`fmt` 7、`checks` 372（373 含 1 ignored）、`test_cmd` 25、`replace_drop` 2、bin 63；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（390=248/280；计数 1582；本轮 390 说明）；保持 ~42 KB。
- 下一步（391）：核 dev-latest 终态与 **R8 动向/收口**（新码/计数/待修项）；继续发现型修复/待修（避开 R8 WIP）；修完即删。
