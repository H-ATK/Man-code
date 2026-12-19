# 待修专项第 334 轮：异常停住完善——`exceptionInfo` 请求 + 第一次/第二次机会区分 + `lanc dap --help` 同步（`dap` 88→89）（2026-12-20）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339；跨 12-19→12-20）。
> 轮次：第 334 轮 = 项目 **192/200**（窗口 35/40）。
> 来源：待修 §3.2「`lanc dap` 当前剩余边界」——异常停住（`reason=exception`）此前**无端到端测试**、`exceptionInfo` 请求**未实现**（客户端在异常停住后发 `exceptionInfo` 会收到「不支持的 DAP 请求：exceptionInfo」）；且 continue 以 `DBG_EXCEPTION_NOT_HANDLED` 交回程序后，未处理异常会再次以同一 message「异常 0x...」停住，**不区分第一次/第二次机会**。
> 范围：`crates/lanc/src/dap.rs`（`last_exception`/`exception_passed`、`exceptionInfo` handler、第二次机会 message）、`crates/lanc/tests/dap.rs`（+1 端到端）、`crates/lanc/src/cli.rs`（`dap --help` 请求表 + 运行中请求/第二次机会说明）、`crates/lanc/tests/cli.rs`（dap 帮助 needles +3）；提交 `4149dbf`（基于 `3d63dfd`）。

## 1. 复现（旧代码，端到端）

`dap_exception_stop_and_exception_info`：程序在 `unsafe` 里解引用空指针（`let p: *const i64 = 0i64 as *const i64; unsafe { v = *p }`）→ 运行期访问冲突 0xC0000005。
- 旧代码：异常停住正常（`stopped reason=exception`，message 含 `异常 0x`）；但 `exceptionInfo` → `success=false, message="不支持的 DAP 请求：exceptionInfo"`（1.76s FAILED）；且 continue 后第二次机会停住 message 与第一次相同。

## 2. 修复（`dap.rs` + `cli.rs`）

- `Debugger` 增 `last_exception: Option<u32>`（异常停住分支写入；任何 `resume` 开始清空）与 `exception_passed: bool`（`resume` 以 `DBG_EXCEPTION_NOT_HANDLED` 交回时置 true → 下一个异常事件为**第二次机会**，message 标「第二次机会：程序未处理」；`resume` 开始清零）。
- `Adapter::handle` 新增 **`exceptionInfo`**：仅在 `reason=exception` 停住时 success；返回 `exceptionId`（`0x{code:08x}`）、`description`（0xC0000005 访问冲突 / 0xC0000094 整数除零 / 0xC00000FD 栈溢出 / 0x80000003 断点 / 其它 Win32 异常）、`breakMode: "always"`、`details { message, typeName: Win32Exception, fullTypeName }`；未开始调试 / 未停在异常上 → 明确报错。
- `cli.rs` `lanc dap --help`：请求表 + **`exceptionInfo`**；新增「运行中请求：pause / terminate / disconnect / setBreakpoints / threads 即时应答；stackTrace / scopes / variables / evaluate 返回『目标正在运行』；异常停住（reason=exception，含第二次机会）可用 exceptionInfo」。

## 3. 验证（快照 `C:\tmp\man-origin-334` = `3d63dfd` + 4 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码 FAILED**：`exceptionInfo` →「不支持的 DAP 请求：exceptionInfo」（1.76s）→ 修复后 **PASS（3.15s）**：`stopped reason=exception`（message `异常 0x`）→ `exceptionInfo` success（`0xc0000005`/`访问冲突`/`always`）→ `continue` → **第二次机会** `stopped reason=exception`（message 含 `第二次机会`）→ 再 `continue` → `exited exitCode=3221225477`（0xC0000005）。
- **旧帮助 FAILED**：`lanc dap --help 应含 'exceptionInfo'`（1.23s）；修复后通过（1.77s）。
- 全量 `cargo test -p lanc --test dap` → **88→89（13.63s）**；`cli` 22/22（0.80s）；`bin` 63/63；fmt/clippy 0；无 `exc` 残留与 `man-dap-*` 目录。
- 落盘 `4149dbf`（`dap.rs` +68/−1、`tests/dap.rs` +101、`cli.rs` +1/−1、`tests/cli.rs` +4；4 文件 +174/−2；仅 own 4 文件；base=`3d63dfd`）。

## 4. CI / 发布（02:23 认证查询）

- **dev-latest 一致**（updated `18:22:08Z`）：`SHA256SUMS` 5/5 **OK**、`SHA256SUMS-linux` 3/3 **OK**；= **329 `68b7dbc` release `50521179244` success**（linux sums 18:17:03；windows full 18:22:04；`SHA256SUMS` 18:22:08；release 更新 18:22:15）。
- 330/331/332 release 均 **cancelled**（并发）；333 `a79991f` release `50522681513` in_progress；334 `4149dbf` release `50523077557` pending；`3d63dfd`/`f6098cb`/`a79991f`/`90af26c`/`fc3357f` CI 仍在 windows runner 排队 → 下轮（335）核 333/334 release 最终。
- `docs/l7/acceptance-18.8.md` §0.4 追加「02:23 最终核对」；§1 结论/开放项不变（334 为 DAP 支线完善）。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 计数 / 主线 / 边界

- **计数**：当前 1497（R40 稳定树门）；317–320 各 `dap` +1、321/322 各 `test_cmd` +1、325 `checks`/`cli` 各 +1、326 `dap` +1、327 `dap` +2、328 `dap` +2、329 `dap` +2、330 `checks` +1、331 `dap` +1、332 `dap` +1、333 `dap` +1、334 `dap` +1 → **下一门预期 1517**（=1497+20；主线新轮另计）；`dap` **89**、`cli` 22、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **主线**：R1–R40 收口；`e96c0b6` 回填；当前无新主线轮/无锁。
- 边界：`exceptionInfo` 的 `breakMode` 固定 `always`；`details.stackTrace` 未给（DAP 可选）；异常停住后 `continue`（NOT_HANDLED）→ 第二次机会停住；第二次机会再 `continue` → 进程终止；`stepOut` 返回地址已有用户断点守护仍未加（未复现危害）；多线程/CFI/内联/行表回跳/间接返回行 `stepIn` 等不变；§18.8 开放项不变。
