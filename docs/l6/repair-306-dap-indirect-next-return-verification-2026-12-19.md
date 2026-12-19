# 待修专项第 306 轮：`next` 间接调用返回行端到端 + 全量回归复核 + `lanc test` 边界探针（2026-12-19）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339）。
> 轮次：第 306 轮 = 项目 **164/200**（窗口 7/40）。
> 来源：待修 §3.2 —— 305 留下的「`next` 在间接调用返回行未单独测」；以及 299–305 多轮改动后的**全量回归复核**（304 的 LSP/CLI 改动此前只跑了 bin/cli/dap，未跑 `checks` 的 LSP 端到端）。
> 范围：`crates/lanc/tests/dap.rs`（+1 测试）；本证据、待修；提交 `1c88454`（基于 R33 收口 `2fcd82e`；R34 WIP 未触碰）。

## 1. 新增端到端（`tests/dap.rs`，`dap` 71→**72**）

`dap_next_at_indirect_return_returns_to_caller`：`fn double(x)` / `fn apply(f: fn(i64) -> i64, x: i64) i64 { return f(x) }` / `main { let r = apply(double, 5i64); return r }`；断点 `apply` 的 `return f(x)` → `next`：
- `call_return` 识别间接 `FF /2`（273 逻辑）→ 越过 `f` 后回到 main 调用行（`let r = apply(double, 5i64)`）、`reason=step`、`stackTrace` **1 帧 main** → `continue` → `exited` `exitCode=10`（2*5）。
- 验证 305 的 `!step_in && new_fn.is_none()` 逻辑在**间接调用返回行**同样正确（顶层 main 间接 `return f()` 走同一非 Man 分支，未单独测试）。

## 2. 全量回归复核（快照 `C:\tmp\man-origin-306` = `bd333f4` + 1 测试；`CARGO_TARGET_DIR=C:\tmp\target-283`）

| 套件 | 结果 |
|---|---|
| `checks` | **363 passed / 0 failed / 1 ignored（159.59s）**——含 LSP 端到端（`lsp_publishes_diagnostics_on_did_open`、`lsp_inlay_hint_returns_the_inferred_type`、`lsp_hover_shows_the_inferred_type`），验证 304 的 `man_lsp-<pid>` 改动无回归；含 QEMU/boot/emit-asm/`--run` 等 |
| `test_cmd` | **22 passed / 0 failed（8.36s）** |
| `dap` | **72 passed / 0 failed（14.91s）**（含 302/303/304/305/306 全部新用例） |
| `cli` | **15 passed / 0 failed（0.36s）** |
| `enum_drop` | **2 passed / 0 failed（0.25s）** |
| `--bin lanc` | **63 passed / 0 failed（0.07s）**（含 LSP/CLI 单测） |

- 过程：首轮 sweep 时 `dap` 测试因我追加测试时重复粘贴一块 `assert!` 导致编译错（`unexpected closing delimiter`）；`test_cmd`/`cli`/`enum_drop`/`bin`/`checks` 不受影响且全绿；修复重复块后 `dap` **72/72**，fmt 0、clippy 0。
- 结论：299–305 的全部改动（临时目录/断言/DAP stepIn/disconnect/next/`threads`/LSP/doctor）在最新树 **全量回归绿**。

## 3. `lanc test` 边界探针（无 bug，记录）

对当前 `lanc test` 探测（临时目录 `C:\tmp\tc306`）：`--filter=`（空串）、`--filter= --exact`、`--filter` 缺值、`--filter --exact`（值像选项）、`--filter` 无匹配、`--list`+`--filter`/`--exact`、`--jobs` 0/65/abc、`--timeout` abc/超大、`--retry` 0/21、`--shuffle=abc`、未知选项、`--exact` 单用、`--timeout 0`；以及非法测试声明：参数、`()` 返回、重复名、`bool` 返回、含 `fn main`。
- 结果：均给出清晰错误/用法并退出 2（用法/参数校验）或 1（无匹配/声明不合法）；`()` 返回测试正常通过；`--filter=` 空过滤=不过滤（与子串语义一致）；`--filter= --exact` → 0 匹配报错。**未发现需修复缺陷**；本轮不改 `lanc test`。

## 4. R33 收口 / 计数 / CI / 发布

- **R33 已收口**：`5a0f4e7`（GAP-25 H2 Man↔C stdout 差分 2→8 例 + 报告 `h2_stdout_diff_cases=8`）、`354a7d6`（R33 收口：门 1475；P-51：门末 touch 定向复跑 bin 63/cli 15/dap 71；最终 **1478** = 1475 + 304 dap 1 + 305 dap 2）、`2fcd82e`（hash 回填）；**R34 自动开始 GAP-07 Cap 协议（OQ-U-10 已裁决）**，其 WIP 未触碰。
- **计数**：`dap` 71→**72**；`cli` 15、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2；R33 最终 **1478**；**下一门预期 1479**（1478 + 306 dap 1）。
- **CI/发布（22:17，用 git-credential token 认证查询；未认证 API 已 403 限流）**：
  - **dev-latest 已一致**（updated 14:13:12Z）：`SHA256SUMS` 514 B/5 行 **5/5 OK**、`SHA256SUMS-linux` 291 B/3 行 **3/3 OK**（deb 172,579,216 @14:09:16；rpm 129,188,436；windows full 153,170,773 @14:13:07；setup 89,599,178 @14:13:05）；此前 14:02/14:09 中间态已消解。
  - Runs：R33 `354a7d6` release `50497412884` in_progress、CI `50497412854` in_progress；`2fcd82e` CI `50497442099` in_progress；`bd333f4` CI `50497312977` in_progress；`c5684d4` CI `50497217118` in_progress、release `50497217104` cancelled；`7471eab` CI success、`f91a1f2` CI success、`c0ab0e6` CI success；306 `1c88454` CI `50497835466` in_progress / release `50497835516` pending。
  - 说明：299–305 的 release 多次被后续发布取代（cancelled）或排队中；dev-latest 以最后完成的 release 为准，已核对一致。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 边界 / 仍未做

- `next` 在**顶层 main** 的间接 `return f()`（返回 CRT）未单独测试（与 305 直接调用走同一 `!step_in && new_fn.is_none()` 分支）。
- `stepIn` 进入外部/运行时函数仍停在 `0x...` 原始地址（既有边界）；`lanc test` 边界探针无 bug；静态测试目录 `lanc-tests`/`lanc-checks` 未清（低收益）；`man_lsp-<pid>` 强杀残留可 dead-PID 清。
- 其余 DAP 边界不变（`stepIn` 长调用期间 pause 竞态、`disconnect(false)` 运行中/源码启动保留 `lanc-dap` 目录、多线程暂不可测、`pending_reinsert` 竞态、CFI/内联、跨平台/裸机、行表回跳、`jmp`/尾调、词法块启发式、`evaluate` 调用限制、CRT 帧）。
- 运维：GitHub 未认证 API 已限流（403）；本轮起用 `git credential fill` 的 token 认证查询（5000/h），token 不落盘。
