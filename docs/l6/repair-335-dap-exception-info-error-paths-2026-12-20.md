# 待修专项第 335 轮：`exceptionInfo` 错误路径端到端（未启动 / 停在非异常停点 → 明确 failure）（`dap` 89→90）（2026-12-20）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339；跨 12-19→12-20）。
> 轮次：第 335 轮 = 项目 **193/200**（窗口 36/40）。
> 来源：待修 §3.2「`lanc dap` 当前剩余边界」——334 新增 `exceptionInfo`（正常路径：异常停住时 success）；**错误路径**（launch 前无会话 / 停在普通断点非异常）未端到端；旧代码（334 前）两种情况都回「不支持的 DAP 请求：exceptionInfo」。
> 范围：`crates/lanc/tests/dap.rs`（+1 测试；不改产品代码）；提交 `a570de5`（基于 `56c449e`）。

## 1. 新增端到端（`dap` 89→**90**）

`dap_exception_info_error_paths`：
1. `initialize` 后、`launch` 前发 `exceptionInfo` → **failure**「尚未开始调试」；
2. `launch` → bp 停在普通行 → `stopped reason=breakpoint` → `exceptionInfo` → **failure**「当前未停在异常上」；
3. 随后 `continue` 正常跑完 `exitCode=42`（证明错误请求不影响会话状态/调试器状态）。

## 2. 验证（快照 `C:\tmp\man-origin-335` = `56c449e` + 1 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码（334 前 `3d63dfd` 的 `dap.rs`）实测 FAILED**：`未 launch 时 exceptionInfo 应 failure「尚未开始调试」` 实际回 `不支持的 DAP 请求：exceptionInfo`（1.03s）。
- 新代码：**PASS（1.65s）**；本轮纯补覆盖、无产品代码改动。
- 全量 `cargo test -p lanc --test dap` → **89→90（14.44s）**；`bin` 63/63；fmt/clippy 0；无 `ee` 残留与 `man-dap-*` 目录。
- 落盘 `a570de5`（`tests/dap.rs` +104；仅 own 1 文件；base=`56c449e`）。

## 3. CI / 发布（02:26 认证查询）

- dev-latest 仍 `18:22:08Z` 一致（5/5+3/3；= 329 `68b7dbc` release）；333 `a79991f` release in_progress；334 `4149dbf` release pending；`56c449e`/`7ccb5db`/`4149dbf`/`3d63dfd`/`f6098cb`/`a79991f`/`90af26c`/`fc3357f` CI 仍在 windows runner 排队；335 `a570de5` CI 触发 → **下轮（336）核 333/334 release 最终 dev-latest**。
- `docs/l7/acceptance-18.8.md` §0.4 追加「02:26 复核」；§1 结论/开放项不变（335 为测试覆盖）。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 4. 计数 / 主线 / 边界

- **计数**：当前 1497（R40 稳定树门）；317–320 各 `dap` +1、321/322 各 `test_cmd` +1、325 `checks`/`cli` 各 +1、326 `dap` +1、327 `dap` +2、328 `dap` +2、329 `dap` +2、330 `checks` +1、331 `dap` +1、332 `dap` +1、333 `dap` +1、334 `dap` +1、335 `dap` +1 → **下一门预期 1518**（=1497+21；主线新轮另计）；`dap` **90**、`cli` 22、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **主线**：R1–R40 收口；`e96c0b6` 回填；当前无新主线轮/无锁。
- 边界：`exceptionInfo` 错误信息为中文固定文本；`stepOut` 返回地址已有用户断点守护仍未加（未复现危害）；运行中请求全部即时应答（329/331/333）；多线程/CFI/内联/行表回跳/间接返回行 `stepIn` 等不变；§18.8 开放项不变。
