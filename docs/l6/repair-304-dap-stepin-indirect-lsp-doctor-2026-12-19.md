# 待修专项第 304 轮：DAP `stepIn` 间接调用端到端 + `threads` 断言强化 + LSP/doctor 临时目录卫生（2026-12-19）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339）。
> 轮次：第 304 轮 = 项目 **162/200**（窗口 5/40）。
> 来源：待修 §3.2 —— DAP 边界「间接调用 `stepIn` 未单独测试」「`threads` 仅弱断言」；临时目录卫生剩余（`man_lsp`、`lanc-doctor-smoke`）；300/303 修复效果实测验证。
> 范围：`crates/lanc/tests/dap.rs`（+1 测试、1 处断言强化）、`crates/lanc/src/lsp.rs`、`crates/lanc/src/cli.rs`（doctor D11 清理）；提交 `f91a1f2`（基于 `c0ab0e6`；R32 GAP-25 WIP 未触碰）。

## 1. DAP（`tests/dap.rs`，`dap` 68→**69**）

- **`dap_step_in_indirect_call_enters_target`**（新）：`fn double(x)` + `let f: fn(i64) -> i64 = double` + `let a = f(5i64)`；断点调用行 → `stepIn` → `reason=step`、停在 `double`（fn/`let y = x * 2i64` 行）、`stackTrace` **2 帧**（`l.double`←`main`）→ `stepOut` 回 main 调用行 → `continue` → `exitCode=10`。验证 302 的 `StepState.step_in` 修复对**间接调用**（`FF /2`）同样生效（不再被 `call_return` 的「越过调用」拦截）。
- **`threads` 断言强化**（既有 `dap_pause_while_running_stops_with_pause_reason`，不增计数）：停住后 `threads` 必须 `success=true`、`threads:[{`、**恰 1 个**目标线程（`"name":"thread "` 计数=1，不列 `DebugBreakProcess` 注入辅助线程）、`id>0` 且 `name == "thread <id>"`。
- 验证：快照 `C:\tmp\man-origin-304`（`c0ab0e6`+改动）：新测试 1/1（2.44s）；全量 `dap` **69 passed / 0 failed（8.21s）**。

## 2. 临时目录卫生（第二阶段）

### ① `lanc lsp` 的 `%TEMP%\man_lsp`（`lsp.rs`）
- 旧行为：固定 `man_lsp` 目录、从不清理；`check_document` 按 URI 哈希写 `<hash>.man` 持久保留（实测残留 4 个 `.man`；多 LSP 实例共享同一目录，同一 URI 跨实例互相覆盖）。
- 修复：目录改按进程隔离 `man_lsp-<pid>`；在 `exit` 与「stdin 关闭自然退出」两处 `remove_dir_all`；模块注释说明。
- 实测（帧协议 `Content-Length` 驱动 `lanc lsp`：initialize → initialized → shutdown → exit）：**exit 0**、会话中 `man_lsp-<pid>` 存在、退出后**已删除**（`exists=False`）；清理历史 `man_lsp` 与探针残留（`man_lsp*` 剩 0）。

### ② `lanc doctor` D11 冒烟目录（`cli.rs`）
- 旧行为：`%TEMP%\lanc-doctor-smoke\smoke.man` 常驻残留。
- 修复：`check_smoke` 结果算出后 `remove_dir_all(&dir)` 再返回（成功/失败都清）。
- 实测：`lanc doctor` → `0 errors, 0 warnings`；运行后 `lanc-doctor-smoke` 已不存在。

### ③ 死 PID 再清 & 300 修复生效实测
- 再删 `lanc-\d+`/`lanc-boot-image-\d+`/`lanc-dap-\d+`/`man-dap-*`/`man_lsp-\d+` 死 PID 目录 **324 个 / 32.5 MB**（跳过 337 个「PID 仍存活」——多为旧目录 PID 复用）。
- **300 修复实测生效**：`lanc-<pid>` 总数 215、**近 5 分钟新增 0**（修复前 8,267 个）；主线的并发测试在新二进制下不再产生该类目录。
- 说明：`lanc-tests`（`tests/cli.rs` 静态小目录 22 文件/135KB）与 `lanc-checks`（`tests/checks.rs` 静态 18MB 共享目录，363 测试复用、非每轮新增）未改（低收益/大改）；已记边界。

## 3. 验证汇总

- 快照 `C:\tmp\man-origin-304` = `git archive HEAD`@`c0ab0e6` + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`：
  - `cargo test -p lanc --test dap` → **69 passed / 0 failed（8.21s）**；
  - `cargo test -p lanc --bin lanc` → **63 passed / 0 failed（0.08s）**（含 LSP/CLI 单测）；
  - `cargo test -p lanc --test cli` → **15 passed**（未受 doctor 清理影响）；
  - `cargo fmt --all --check` 0；`cargo clippy -p lanc --tests -- -D warnings` 0；
  - LSP 帧协议实测（exit 0 + 目录回收）、`lanc doctor` 实测（0 errors + 目录清理）。
- 落盘 `f91a1f2`（`tests/dap.rs` +149/−、`lsp.rs` +8/−、`cli.rs` +7/−；3 文件 +158/−6）；提交前 4 目标文件在 repo clean；base=HEAD=`c0ab0e6`；只 `git add` 自己的文件；R32 的 GAP-25 WIP 未触碰。

## 4. 计数 / CI / 发布

- **计数**：`dap` 68→**69**；`cli` 15、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2；下一门预期 **1476**（1467 + 299 dap 1 + 300 cli 4 + 302 dap 2 + 303 dap 1 + 304 dap 1；301 不增）。
- **CI/发布（22:06）**：300 `a39c73c` CI success；**dev-latest 已回到一致态**（updated 14:02:35Z：`SHA256SUMS` 514 B/5 行 **5/5 OK**、`SHA256SUMS-linux` 291 B/3 行 **3/3 OK**；21:58 中间态已消解）；301/302 release cancelled（被后续发布取代）；303 `27dd2f1` release `50496300434` in_progress（将覆盖 dev-latest，下轮核对）；CI 仍有排队（`c0ab0e6`/`27dd2f1`/`ee709f4`/`606a862`/`f7f5034`/`398e3c6`/`6d47254` in_progress）；304 `f91a1f2` CI 触发。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 边界 / 仍未做

- `lanc-tests`（`tests/cli.rs` 静态）、`lanc-checks`（`tests/checks.rs` 静态 18MB）未清（非新增泄漏）；`lsp` 的 `man_lsp-<pid>` 目录若 LSP 进程被强杀（非 exit/stdin 关闭）仍可能残留（PID 目录，可由后续 dead-PID 清理收；实测强杀探针残留已手工清）。
- DAP 其余边界不变：`stepIn` 进入长调用期间 `pause` 竞态、`disconnect(false)` 运行中/源码启动保留 `lanc-dap` 目录、多线程目标暂不可测（无线程原语）、`pending_reinsert` 竞态、CFI/内联帧、跨平台/裸机、行表回跳、`jmp`/尾调、词法块启发式、`evaluate` 调用限制、CRT 帧。
- R32 的 GAP-25 WIP（`conformance.rs`/报告/脚本/docs）仍在进行，未触碰；`main.rs` 自 300 起保持 clean（R32 若改需基于最新 HEAD）。
