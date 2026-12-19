# 待修专项第 308 轮：`lanc doctor` D11 冒烟目录按 pid 隔离——修复 304 引入的并发竞态（2026-12-19）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339）。
> 轮次：第 308 轮 = 项目 **166/200**（窗口 9/40）。
> 来源：**主线 R34 发现并登记在待修 §3.2「临时目录卫生」**（R34 门第 2 次 `checks::doctor_is_green_on_a_working_machine` 偶发失败；R34 收口 commit 说明「固定 `%TEMP%\lanc-doctor-smoke` 与修复 AI 并发 doctor 互踩；建议 pid 隔离」）；根因是**修复 AI 304 轮**把 D11 冒烟目录改为「用完删共享目录」。
> 范围：`crates/lanc/src/cli.rs`、`crates/lanc/tests/cli.rs`、`crates/lanc/tests/checks.rs`；提交 `44c04ae`（基于 `c18b8db`；R35 WIP 未触碰）。

## 1. 问题与复现（修前实测）

- 304 轮：`cli.rs::check_smoke`（D11）使用固定 `%TEMP%\lanc-doctor-smoke`，并把「用完即删」加进 `check_smoke`（此前只是常驻残留）。**两个 `lanc doctor` 并发时**：一方 `remove_dir_all` 会删掉另一方正在用的 `smoke.man`/目录 → 另一方 D11 失败：`[FAIL] D11 (E-DOCTOR-SMOKE) --check 冒烟源失败：错误：读不到 ...\lanc-doctor-smoke\smoke.man`（或 `写不了冒烟源`）。
- **修前复现**（当前二进制 `lanc.exe`，10 轮 × 6 个并发 `lanc doctor`）：**60 次中 20 次 D11 失败**（40 次 0 errors）；样本：`r10_2.out` → `[FAIL] D11 (E-DOCTOR-SMOKE) ... 读不到 C:\Users\...\Temp\lanc-doctor-smoke\smoke.man`。
- 影响：R34 官方门第 2 次因 `doctor_is_green_on_a_working_machine` 偶发（与 R34 改动无关）作废、重跑第 3 次；修复 AI 306 全量 `checks` 与主线门并行时触发；任何并行跑 `lanc doctor` 的场景（CI/门/测试）都可能踩。

## 2. 修复（`cli.rs` + 测试卫生）

- `check_smoke`：目录改 **`lanc-doctor-smoke-<pid>`**（每进程唯一）；结果算出后只 `remove_dir_all` 自己的目录；注释记录 304→308 因果。
- `tests/checks.rs`：`doctor_fails_when_man_home_is_unwritable` 的阻塞文件 `lanc-doctor-not-a-dir` → `lanc-doctor-not-a-dir-<pid>`（并行复跑不互删）。
- 不再产生共享 `%TEMP%\lanc-doctor-smoke`（旧目录已清；dead-PID 收尾时可纳入 `lanc-doctor-smoke-<pid>`）。

## 3. 新增回归测试（`tests/cli.rs`，`cli` 15→**16**）

`doctor_concurrent_runs_use_isolated_temp_dirs`：
- 起 **6 个并发 `lanc doctor`**；同时一个「同伴」线程反复 `create_dir_all`/`remove_dir_all` 共享 `%TEMP%\lanc-doctor-smoke`（模拟旧版并发互踩）；
- 断言每个 doctor **exit 0 / `0 errors`**；每个子进程的 `lanc-doctor-smoke-<pid>` **用后已删**；共享 `lanc-doctor-smoke` 不存在。
- **旧代码实测**（换回未修 `cli.rs` + touch 重建）：**FAILED**——`doctor(pid …) 应退出 0：… [FAIL] D11 (E-DOCTOR-SMOKE) 写不了冒烟源（临时目录不可写）`（2.31s）；
- **修复后**：1 passed（1.06s）；**并发探针 10 轮 × 6：60/60 `0 errors`、D11 失败 0、无 `lanc-doctor-smoke*` 残留**（修前 20/60 失败）。

## 4. 验证汇总（快照 `C:\tmp\man-origin-308` = `c18b8db` + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- `cargo test -p lanc --test cli` → **16 passed / 0 failed（2.29s）**；
- `cargo test -p lanc --test checks doctor` → **3 passed / 0 failed（1.96s）**（`doctor_is_green_on_a_working_machine`、`doctor_fails_when_man_home_is_unwritable`、`doctor_detects_a_tampered_portable_package`）；
- `cargo test -p lanc --bin lanc` → **63 passed**；
- `cargo fmt --all --check` 0；`cargo clippy -p lanc --tests -- -D warnings` 0；
- 并发探针（见 §3）；未跑全量 `checks`/官方门（避免与 R35 并行抢全量门；R35 当时跑定向 conformance）；全量由主线门复跑确认。
- 落盘 `44c04ae`（`cli.rs` +8/−?、`tests/cli.rs` +72、`tests/checks.rs` +5/−?；3 文件 **+81/−4**）；提交前 3 文件在 repo clean；base=HEAD=`c18b8db`；只 `git add` 自己的 3 文件；R35 的 WIP（`KNOWN_PITFALLS.md`、`tests/conformance.rs`、`scripts/conformance-report.ps1`、`Man三环Gate清单.md`、`设计文档/17`、`21`）未触碰。

## 5. 计数 / CI / 发布

- **计数**：**R34 官方门（`98ac9f4`）已含 306/307**：**1485 passed / 0 failed / 6 ignored（526.1s）**（= 1478 + cap_lifecycle 3 + cap_qemu 1 + 306 dap 1 + 307 dap 2）；**更正**：307 回填里「下一门预期 1481」有误（已被 R34 门 1485 取代）；308 新增 cli 1 → **下一门预期 1486**。当前：`dap` 74、`cli` **16**、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **CI/发布（22:50，token 认证查询）**：**dev-latest 一致**（updated 14:49:15Z：`SHA256SUMS` 514 B/5 行 **5/5 OK**、`SHA256SUMS-linux` 291 B/3 行 **3/3 OK**；`1620f41`（307）release success）；`1c88454`（306）CI/release success；`98ac9f4`/`0c480bc`/`ab0c97c` CI success；`c18b8db` CI in_progress；`8b3e472`（R34 收口）CI in_progress / release in_progress（完成将再覆盖 dev-latest → 下轮核对）；`44c04ae` CI queued / release pending。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 6. 边界 / 仍未做

- `lanc-doctor-smoke-<pid>` 若 doctor 被强杀会残留 pid 目录（可由 dead-PID 收尾清；正常/失败路径都会删）；`lanc-doctor-not-a-dir-<pid>` 同理。
- 未改其它共享静态目录：`lanc-tests`（`tests/cli.rs` 小目录）、`lanc-checks`（`tests/checks.rs` 18MB 共享）；`man_lsp-<pid>` 强杀残留可 dead-PID 清。
- R34 的 `doctor` 发现已在待修 §3.2 记录并标记 308 已修；R34/R35 主线文档（HANDOFF/21/17/manifest/KNOWN_PITFALLS 等）未触碰。
- 其余 DAP/`lanc test`/§18.8 边界不变；`GAP-07` 仍 🟡（R34 Cap 生命周期已落，R35 继续 GAP-07 第五刀/GAP-25/GL-11c）。
