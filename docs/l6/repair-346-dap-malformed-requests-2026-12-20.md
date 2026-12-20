# 待修专项第 346 轮：畸形/未知 DAP 请求健壮性端到端（不 panic/不挂起；`dap` 96→97）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 346 轮 = 项目 **204/240**（窗口 5/40）。
> 来源：待修 §3.2「`lanc dap` 当前剩余边界」——错误/畸形请求路径此前只零散覆盖（缺 program、compile 失败、exceptionInfo 错误、运行中失败）；**未知命令/缺字段/类型错/`evaluate` 语法错·空串·未知变量/`scopes` 越界/`stackTrace` 负 `startFrame`** 无统一健壮性端到端（DAP 服务端若在畸形输入上 panic/挂起会拖垮整个会话）。
> 范围：`crates/lanc/tests/dap.rs`（+1 端到端；不改产品代码）；提交 `0e41072`（基于 `6b1af90`）。

## 1. 新增端到端（`dap` 96→**97**）

`dap_malformed_requests_report_errors_without_crashing`（全程不得 panic/挂起，逐项 failure + 可读 message，会话仍可用）：
1. 未知命令 `bogusRequest` → failure「不支持的 DAP 请求」；
2. `setBreakpoints {}` → failure「setBreakpoints 缺少 source.path」；
3. `launch {"program":123}`（类型错）→ failure「launch 缺少 program」；
4. **`launch` 前纯表达式 `evaluate "1 + 2"` → success `result:"3"`**（既有行为：纯表达式不依赖会话/停点；记录并固化）；
5. 停点后 `evaluate "1 +"`（语法错）→ failure、无 `result`；
6. `evaluate ""`（空串）→ failure；
7. `evaluate "undefined_xyz"` → failure 且点名 `undefined_xyz`；
8. `scopes {"frameId":99}` → failure 含「越界」；
9. `stackTrace {"startFrame":-1}` → success、`totalFrames=1`（负值按 0 处理，不 panic）；
10. 最后 `continue` → `exited exitCode=7`（会话未被畸形请求破坏）。

## 2. 验证（快照 `C:\tmp\man-origin-346` = `6b1af90` + 1 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- 当前代码 **PASS（0.98s）** → 本轮**纯补覆盖、无产品代码改动、不声称 FAILED**；唯一「意外」是 ④ 的既有行为（launch 前纯表达式可求值）被测试固化（非缺陷，DAP 无会话时无变量可读、常量求值仍成立）。
- 全量 `cargo test -p lanc --test dap` → **96→97（22.54s）**；`bin` 63/63；fmt/clippy 0；无 `mf` 残留与 `man-dap-*` 目录。
- 落盘 `0e41072`（`tests/dap.rs` +159；仅 own 1 文件；base=`6b1af90`）。

## 3. 主线 / CI / 发布（08:45 认证查询）

- **主线 R2 进行中**：mainline 08:37:41 取锁（至今 ≥8min，未释放）；WIP 含 `l-borrow`/`l-codegen-llvm`/`l-hir`/`l-mir`/`lanc/src/audit.rs`/`KNOWN_PITFALLS.md` 等（**未触碰**）；无新主线提交。
- CI：343 `e3ca80b` CI `50560547742` in_progress、release `50560547674` pending；344 `98bee1c` CI `50560292921` in_progress、release `50560292858` cancelled；`6b1af90` CI `50560593159` in_progress；`499d75f`/`bdac8e8`/`e1890e1`/`67119c9` CI in_progress（windows runner 慢）→ 下轮核。
- **dev-latest 发布中间态**（updated `00:41:18Z`：linux/`SHA256SUMS-linux` 已更新 00:41:18；windows/`SHA256SUMS` 仍 00:31:41/45 = 342）→ 下轮核最终（应为 343/344 release 之一）。
- `docs/l7/acceptance-18.8.md` §0.4 追加「08:45 复核」；§1 结论/开放项不变。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 4. 计数 / 边界 / 下一步

- **计数**：**当前 1523**（主线 R1 官方门）；R1 门后 +343/344/345/346 各 `dap` +1 → **下一门预期 1527**（=1523+4；主线 R2 另计）；`dap` **97**、`cli` 23、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2。
- 边界：`stepOut` 返回地址已有用户断点守护仍未加（未复现危害）；`stepIn` 进入外部/运行时函数仍停 `0x...`；`evaluate` 纯表达式在无会话时仍可求值（既有行为）；多线程/CFI/内联/行表回跳等长期边界；§18.8 外部开放项不变。
- 下一步（347）：核 dev-latest 最终（343/344 release）与 CI；**补回填待修 345+346**（345 因主线 R2 持锁顺延；锁释放后合并补填，不丢不重）；继续待修；观察主线 R2 提交/新待修项。
