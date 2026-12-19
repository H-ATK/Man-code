# 待修专项第 332 轮：DAP `launch` 错误路径端到端（缺 program / exe 不存在 / `.man` 编译失败 → failure 应答 + 合法 launch 恢复）（`dap` 86→87）（2026-12-20）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339；跨 12-19→12-20）。
> 轮次：第 332 轮 = 项目 **190/200**（窗口 33/40）。
> 来源：待修 §3.2「`lanc dap` 当前剩余边界」——`launch` 失败路径此前无端到端：缺 `program`、`program` 指向不存在的 exe、`program` 为 `.man` 且编译失败。验证「failure 应答 success=false + 可行动 message、不崩溃、不留半初始化状态；随后合法 launch 仍成功；299 编译失败临时目录回收」。
> 范围：`crates/lanc/tests/dap.rs`（+1 测试；不改产品代码）；提交 `54d5eb2`（基于 `295bd29`）。

## 1. 新增端到端（`dap` 86→**87**）

`dap_launch_errors_then_valid_launch_recovers`（同一会话内依次）：
1. `launch {}` → **failure**，message 含 `launch 缺少 program`；
2. `launch {"program": <不存在的 exe>}` → **failure**，message 含 `找不到可执行文件`；
3. `launch {"program": <有类型错误的 .man>}` → **failure**，message 含 `编译失败`（299：`compile_source` 失败应回收 `%TEMP%\\lanc-dap-<pid>`）；
4. 随后合法 `launch`（`.exe`）→ **success**（证明失败路径未留下半初始化状态）；`configurationDone` → `process` 事件；运行中 `terminate`（329 preempt）→ success、DAP 退出。
- 旧代码（当前 HEAD 产品代码）**通过**（1.93s）→ 本轮**纯补覆盖、无产品代码改动、不声称 FAILED**（与 322/327 同类）。

## 2. 验证（快照 `C:\tmp\man-origin-332` = `295bd29` + 1 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- 新测试 PASS（1.93s）；全量 `cargo test -p lanc --test dap` → **86→87（13.65s）**；`bin` 63/63；fmt/clippy 0；无 `ok`/`bad` 残留进程、无 `man-dap-*` 目录。
- 落盘 `54d5eb2`（`tests/dap.rs` +119；仅 own 1 文件；base=`295bd29`）。

## 3. CI / 发布（02:16 认证查询）

- dev-latest 仍 `18:09:41Z` 一致（5/5+3/3；= 326 `3c63efe` release success）；327 `c366899` release pending；329 `68b7dbc` release in_progress；330 `a8f70ed` release **cancelled**（并发）；`295bd29`/`7c054ce`/`f405298`/`0c518c4`/`4629419` CI 仍在 windows runner 排队；332 `54d5eb2` CI 触发 → **下轮（333）核 327/329 release 最终 dev-latest**。
- `docs/l7/acceptance-18.8.md` §0.4 追加「02:16 复核」；§1 结论/开放项不变（332 为 DAP 测试覆盖）。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 4. 计数 / 主线 / 边界

- **计数**：当前 1497（R40 稳定树门）；317–320 各 `dap` +1、321/322 各 `test_cmd` +1、325 `checks`/`cli` 各 +1、326 `dap` +1、327 `dap` +2、328 `dap` +2、329 `dap` +2、330 `checks` +1、331 `dap` +1、332 `dap` +1 → **下一门预期 1515**（=1497+18；主线新轮另计）；`dap` **87**、`cli` 22、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **主线**：R1–R40 收口；`e96c0b6` 回填；当前无新主线轮/无锁。
- 边界：`launch` 失败应答由 serve 主循环统一 `respond(success=false, message)`；`configurationDone` 在无 launch 时行为未测（客户端不会发）；运行中 `threads`/`stackTrace`/`evaluate` 仍排队到下次停下；`stepOut` 返回地址已有用户断点守护仍未加（未复现危害）；多线程/CFI/内联/行表回跳/间接返回行 `stepIn` 等不变；§18.8 开放项不变。
