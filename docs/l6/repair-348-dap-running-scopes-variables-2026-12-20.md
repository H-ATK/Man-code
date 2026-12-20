# 待修专项第 348 轮：运行中 `scopes`/`variables` 立即 failure 端到端（333 分支补齐回归；`dap` 98→99）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 348 轮 = 项目 **206/240**（窗口 7/40）。
> 来源：待修 §3.2「`lanc dap` 当前剩余边界」——333 运行中查询立即处理覆盖 `threads`/`stackTrace`/`scopes`/`variables`/`evaluate`，但 333 端到端只测了 `threads`/`evaluate`/`stackTrace`；**运行中 `scopes`/`variables` 未单测**（旧代码在 resume 期间排队到停下 → 死循环目标永不回应）。
> 范围：`crates/lanc/tests/dap.rs`（+1 端到端；不改产品代码）；提交 `d46be08`（基于 `7912918`）。

## 1. 新增端到端（`dap` 98→**99**）

`dap_running_scopes_and_variables_fail_immediately`：死循环程序 `launch` + `process` + 200ms（在跑）→
1. `scopes {"frameId":1}` → **5s 内 failure** 含「目标正在运行」（不读陈旧停点数据、不排队挂起）；
2. `variables {"variablesReference":1}` → **5s 内 failure** 含「目标正在运行」；
3. 运行中 `terminate`（329 preempt）仍立即结束、DAP 退出。

## 2. 验证（快照 `C:\tmp\man-origin-348` = `7912918` + 1 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码（333 前 `90af26c` 的 `dap.rs`）实测 FAILED**：运行中 `scopes` 无应答 → `等 DAP 消息超时: Timeout`（22.24s）→ 新代码 **PASS（2.11s）**。
- 性质：**333 修复的 `scopes`/`variables` 分支回归补齐**（旧代码 FAILED 属 333 已修问题；当前代码通过，本轮无产品改动、不声称新 bug 修复）。
- 全量 `cargo test -p lanc --test dap` → **98→99（21.59s）**；`bin` 63/63；fmt/clippy 0；无 `sv` 残留与 `man-dap-*` 目录。
- 落盘 `d46be08`（`tests/dap.rs` +95；仅 own 1 文件；base=`7912918`）。

## 3. 主线 / CI / 发布（08:57 认证查询）

- **主线 R3 进行中**：mainline 08:53:54 取锁；WIP 含 `KNOWN_PITFALLS.md`、`crates/lanc/tests/conformance.rs`、`scripts/conformance-report.ps1`、新 `docs/l9.5/gap-25-o1-o3-diff-2026-12-20.md`（GAP-25 方向；**未触碰**）；无新提交。
- CI：346 `0e41072` release `50561102694` in_progress；`9906d77`（R2 收口）release `50561833312` pending；347 `9716411` release `50561605133` cancelled；343/344 release cancelled；`0e41072`/`2d30d69`/`e29e424`/`9716411`/`62e3b9b`/`7912918`/`d46be08` CI in_progress（windows runner 慢）→ 下轮核。
- **dev-latest 发布中间态**（updated `00:52:39Z`：linux/`SHA256SUMS-linux` 已更新 00:52:39；windows/`SHA256SUMS` 仍 00:46:07/11 = `1b6694b` R1 收口 release）→ 下轮核最终（应为 346 `0e41072` release）。
- `docs/l7/acceptance-18.8.md` §0.4 追加「08:57 复核」；§1 结论/开放项不变。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 4. 计数 / 边界 / 下一步

- **计数**：**当前 1528**（主线 R2 官方门 @`e29e424`；最终 1530）；R2 门后 +346/347/348 各 `dap` +1 → **下一门预期 1531**（最终 1530 + 348 dap 1；主线 R3 另计）；`dap` **99**、`cli` 23、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2、`user_rw_checked` 2。
- 边界：`stepOut` 显式守护仍未加（347 可达场景已验证只停一次）；`stepIn` 进入外部/运行时函数仍停 `0x...`；`evaluate` 纯表达式无会话仍可求值（既有行为）；多线程/CFI/内联/行表回跳等长期边界；§18.8 外部开放项不变。
- 下一步（349）：核 dev-latest 最终（346 release）与 CI；**取锁**：更正待修 347（R2 已落/计数 1528→1530/R3 状态）+ 回填 348+349；继续待修；观察主线 R3 提交/新待修项。
