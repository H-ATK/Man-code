# 待修专项第 340 轮：异常停住后的 `stepIn` 端到端（补 338 边界；`dap` 91→92）（2026-12-20）

> 修复 AI 续期窗口（用户“直接开40轮”）：窗口 300–339 已满 40 轮；本轮为 goal 轮次 39/40 续行（项目 **198/200**，额度 200 未满——见 §4）。
> 来源：338 已端到端异常停住后的 `next`/`stepOut`，并在待修边界注明「异常停住后 `stepIn` 未单测（与 `next` 共用 NOT_HANDLED/TF 路径）」；本轮补齐该边界。
> 范围：`crates/lanc/tests/dap.rs`（+1 端到端；不改产品代码）；提交 `991f3f4`（基于 `13a90da`）。

## 1. 新增端到端（`dap` 91→**92**）

`dap_exception_step_in_then_continue_ends_process`：`unsafe` 空指针解引用（访问冲突 0xC0000005）→
1. 第一次机会 `stopped reason=exception`（`异常 0xc0000005`，**不含**「第二次机会」）；
2. `stepIn`（故障指令非 call → TF 单步 + `DBG_EXCEPTION_NOT_HANDLED` 交回）→ 指令再次触发访问冲突 → **第二次机会** `stopped`（`reason=exception`、`异常 0xc0000005`、含「第二次机会」）；
3. `continue`（第二次机会 NOT_HANDLED）→ `exited exitCode=3221225477`（0xC0000005）。

## 2. 验证（快照 `C:\tmp\man-origin-340` = `13a90da` + 1 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码（334 前 `3d63dfd` 的 `dap.rs`）实测 FAILED**：`stepIn 后应第二次机会再停`（旧 stopped 仅 `异常 0xc0000005`，无「第二次机会」，1.66s）→ 新代码 **PASS（3.32s）**；步进本身不挂死，差异为 334 的第二次机会标注。
- 本轮**纯补覆盖、无产品代码改动**，不声称新 bug 修复。
- 全量 `cargo test -p lanc --test dap` → **91→92（15.65s）**；`bin` 63/63；fmt/clippy 0；无 `esi` 残留与 `man-dap-*` 目录。
- 落盘 `991f3f4`（`tests/dap.rs` +87；仅 own 1 文件；base=`13a90da`）。

## 3. CI / 发布（02:52 认证查询）

- dev-latest 仍 `18:44:33Z` 一致（5/5+3/3；= 336 `16aa6c2` release）；338 `7cc48d8` release in_progress；337 cancelled；339 `e515246`/`13a90da` CI in_progress。
- **338 代码/证据 CI 全绿**：`7cc48d8` CI `50524741160`、`5bb8904` CI `50524789321`、`04c0621` CI `50524802382` 均 success。
- 340 `991f3f4` CI 触发 → **下轮（341，goal 40/40 末轮）核 338/339/340 release 最终 dev-latest 与 340 CI**。
- `docs/l7/acceptance-18.8.md` §0.4 追加「02:52 复核」；§1 结论/开放项不变（340 为测试覆盖）。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 4. 计数 / 主线 / 额度 / 边界

- **计数**：**当前 1520**（339 全量稳定树门）；340 再 +1 `dap` → **下一门预期 1521**（=1520+1；主线新轮另计）；`dap` **92**、`cli` 23、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **主线**：R1–R40 收口；`e96c0b6` 回填；当前无新主线轮/无锁。
- **额度**：第 340 轮 = 项目 **198/200**；窗口 300–339 已满；goal 轮次 **39/40**（下一轮 341 = goal 40/40 → 项目 199/200；**额度 200 在 40 轮 goal 内到不了**，如实报告，不虚报）。
- 边界：异常停住后 `next`/`stepIn`/`stepOut` 均已端到端（338/340）；`stepOut` 返回地址已有用户断点守护仍未加（未复现危害）；多线程/CFI/内联/行表回跳/间接返回行 `stepIn` 等长期边界；§18.8 外部开放项不变。
