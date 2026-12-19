# 待修专项第 333 轮：运行中查询请求（`threads`/`stackTrace`/`evaluate`）立即应答（旧代码排队 → 挂起/Disconnected）（`dap` 87→88）（2026-12-20）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339；跨 12-19→12-20）。
> 轮次：第 333 轮 = 项目 **191/200**（窗口 34/40）。
> 来源：待修 §3.2「`lanc dap` 当前剩余边界」——运行中请求：329 已把 `terminate`/`disconnect` 立即处理、331 已把 `setBreakpoints` 立即处理；**运行中查询（`threads`/`stackTrace`/`scopes`/`variables`/`evaluate`）仍排队到「停下后」**——死循环/长跑目标时客户端（如 VS Code 刷新线程/变量）请求永不回应而挂起；目标自然退出时请求丢失 → `Disconnected`。
> 范围：`crates/lanc/src/dap.rs`（`PreemptRequest::RunningRequest`、`drain_pending_requests`、`Adapter::resume` 新分支，+66 行）、`crates/lanc/tests/dap.rs`（+1 端到端）；提交 `a79991f`（基于 `90af26c`）。

## 1. 复现（旧代码，端到端）

`dap_running_queries_respond_immediately`：死循环程序；launch + `process` + 200ms（在跑）→ `threads`。
- 旧代码：请求进 `deferred`，`resume` 期间无应答 → `等 DAP 消息超时`（**21.77s FAILED**）；客户端挂起。

## 2. 修复（`dap.rs`）

- `PreemptRequest` 增 `RunningRequest { seq, command, args }`；`drain_pending_requests`：运行中收到 `threads`/`stackTrace`/`scopes`/`variables`/`evaluate` → 记 preempt 并 `break`（剩余请求留通道下一轮；preempt 占用时入 deferred）。
- `Adapter::resume` 循环新增分支：
  - `threads` → 立即调用 handler（`Debugger::thread_ids()` 运行中也可用）→ **success + 当前线程列表**；
  - `stackTrace`/`scopes`/`variables`/`evaluate` → 立即 **failure**「目标正在运行：请先 pause（或等停下）再查询」（**不读上次停点的陈旧数据**）；
  - 随后 `Debugger::wait_more` 继续等调试事件（不重发 `ContinueDebugEvent`）。
- 语义：运行中 `pause`/`terminate`/`disconnect`/`setBreakpoints`/`threads` 立即应答；`stackTrace`/`scopes`/`variables`/`evaluate` 立即明确报错（不再无限挂起/丢失）。

## 3. 验证（快照 `C:\tmp\man-origin-333` = `90af26c` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码 FAILED**：`等 DAP 消息超时`（21.77s）→ 修复后 **PASS（2.12s）**：运行中 `threads` 5s 内 success+线程列表；`evaluate`/`stackTrace` 5s 内 failure 含「目标正在运行」；随后运行中 `terminate`（329 preempt）成功、DAP 退出、`rq.exe` 结束、目录可删。
- 全量 `cargo test -p lanc --test dap` → **87→88（13.14s）**；`cli` 22/22（0.86s）；`bin` 63/63；fmt/clippy 0；无 `rq` 残留与 `man-dap-*` 目录。
- 落盘 `a79991f`（`dap.rs` +66、`tests/dap.rs` +144；2 文件 +210；仅 own 2 文件；base=`90af26c`）。

## 4. CI / 发布（02:19 认证查询）

- dev-latest 处于**发布中间态**（updated `18:17:03Z`：linux/`SHA256SUMS-linux` 18:17:03 已更新 3/3 OK；windows/`SHA256SUMS` 仍 18:09:37/41 = 326 `3c63efe` release）；327 `c366899` release pending；329 `68b7dbc` release 进行中；330 `a8f70ed` cancelled（并发）；`90af26c`/`fc3357f`/`54d5eb2`/`295bd29`/`7c054ce`/`f405298` CI 仍在 windows runner 排队；333 `a79991f` CI 触发 → **下轮（334）核 327/329 release 最终 5/5、3/3**。
- `docs/l7/acceptance-18.8.md` §0.4 追加「02:19 复核」；§1 结论/开放项不变（333 为 DAP 支线 bug 修复）。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 计数 / 主线 / 边界

- **计数**：当前 1497（R40 稳定树门）；317–320 各 `dap` +1、321/322 各 `test_cmd` +1、325 `checks`/`cli` 各 +1、326 `dap` +1、327 `dap` +2、328 `dap` +2、329 `dap` +2、330 `checks` +1、331 `dap` +1、332 `dap` +1、333 `dap` +1 → **下一门预期 1516**（=1497+19；主线新轮另计）；`dap` **88**、`cli` 22、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **主线**：R1–R40 收口；`e96c0b6` 回填；当前无新主线轮/无锁。
- 边界：运行中请求现全部有即时应答（`pause`/`terminate`/`disconnect`/`setBreakpoints`/`threads` 成功；`stackTrace`/`scopes`/`variables`/`evaluate` 明确 failure）；`threads` 返回的线程列表为当前已知目标线程（运行时所有线程都算 running，无 per-thread 状态）；`stepOut` 返回地址已有用户断点守护仍未加（未复现危害）；多线程/CFI/内联/行表回跳/间接返回行 `stepIn` 等不变；§18.8 开放项不变。
