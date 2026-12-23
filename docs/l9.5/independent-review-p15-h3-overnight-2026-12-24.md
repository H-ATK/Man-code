# 独立评审 P15：H3 8h overnight 独立复核与 E02 / IR-24 / 29FI / 39 发现意见（2026-12-24 06:0x–06:3x）

> 角色：独立评审 AI `independent-review`（task-6；本任务 task-23，L2 只读）。触发：Lead 06:0x “请立即领取并执行 task-23：H3 8h overnight 独立复核”。依据：H3 归档 `C:\Users\20823\Desktop\Man大文件\h3-2026-12-23\`（全量 JSON、UTF-16/UTF-8 日志、失败启动日志、SHA256SUMS）；Lead 摘要 `docs/l9.5/h3-soak-night-c2-2026-12-23-summary.{json,md}`；D136/D138/D139（19 §4.59/§4.61/§4.62）；`scripts/stress-h3-soak.ps1`/`scripts/stress-h3.ps1`/`crates/lanc/tests/stress_h3.rs`；C+2 worktree/归档；29FI 计划。
> **结论（P15 定稿；不代签/不写 29/29/全过/发布；P0 不 waiver；L2）**：
> - **H3 独立核对通过**：归档 SHA256 与 `SHA256SUMS` 全匹配（JSON **8d71f211…**/19,905,568B；UTF-8 日志 **30aa0fcb…**/606,149B；UTF-16 日志 536e0f4f…/594,863B；两份失败启动日志 15baf21b…/09f4dfd6…）；JSON schema `man-h3-soak/1`；`started 2026-12-23T22:02:07.908+08:00 → ended 2026-12-24T06:02:10.986+08:00`；**28803.08s（8h+3.08s）**；**iterations_run=5639 / passed=5639 / failed=0**；全部 5639 轮 `ok=true`、iteration `exit=0`；每轮 5 指标（28195 次指标运行）；日志含逐轮 `ok=True exit=0 wall=… metrics=5`、`H3 SOAK: iterations=5639 passed=5639 failed=0 total=28803.1s`、**`H3 SOAK PASSED`**、**`H3_EXIT=0`**。
> - **200-deep-nesting metric exit=1 = 预期负例**：`stress_h3.rs` 仅允许指标 `exit=Some(0)|Some(1)`（“只允许 0/1，禁止 101/超时”），200 层嵌套为递归深度拒绝负例（历史 H3 报告均记“200-deep 0.24s exit1；H3 STRESS PASSED”）；5639 轮该指标均 exit=1，其余 4 指标均 exit=0；无 101/超时/崩溃；soak 的 `ok` 由 cargo test exit 0 + `H3 STRESS PASSED` 判定，metric exit=1 不构成失败。
> - **启动失败/重启如实**：22:00 执行策略失败（186B 日志；无迭代）、22:01 `pwsh` 不存在（279B 日志；无迭代）、22:02:06 用 `powershell.exe -ExecutionPolicy Bypass`（仅本次进程）启动成功（D136）；实际运行 22:02:06→06:02:11（8h+3s）；失败日志保留归档；未改机器策略。
> - **并发/非静默边界如实**：H3 期间主线 B6-R2（22:10）→ B6-R14（06:01）共 **29 次提交**+门/CI；H3 在 C+2 独立 worktree（`be292d70`，跑后 clean），主线提交不进 H3；但 CPU/磁盘竞争→elapsed/峰值 RSS 带并发噪声；**非静默主机基准**；稳定性仅按 exit/`H3 SOAK PASSED`/失败数判定；**不拿 drift/峰值当性能结论**。
> - **E02 意见**：E02 的 H3 部分现已满足（H3 8h PASS；其余：cargo 1747/0/6、H1 120、H2 30、fuzz smoke 2000/1000/500 已有）→ **E02 → `EXECUTED_VERIFY`**；**29FI → 23 EXECUTED / 6 PARTIAL / 0 / 0**（剩余 PARTIAL：B01/B02/B03/B04/D01/E03；**非 29/29**）；E01/E02 P0 用例已执行，但 **P0 整体未关**（Gate-L P0 IR-01/02/03、6 项 PARTIAL、物理/arm64/真实断电等仍 OPEN；**P0 不 waiver**）。
> - **IR-24 意见**：**→ `CLOSED_BY_REVIEW`**（H3-overnight 缺失项已满足：EV-H3 8h 证据完整、计数/退出/日志/哈希/脚本预期/启动失败/并发噪声均核；限制逐项随证据记录：单次 8h、宿主并发非静默/噪声、22:00/22:01 失败启动、200-deep 预期负例、非 clean VM、不作性能基准；H3 不关 IR-29；F-03/F-02/F-04 不变）。
> - **39 发现计数（v15）**：`CLOSED_BY_REVIEW` **22**（P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 14：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/**24**）；`CLOSED_WITH_LIMITATIONS` 1（IR-06）；`FIXED` 4（IR-04/08/16/22）；`PARTIAL` 4（IR-09/10/11/12）；**`OPEN` 8**（**P0 3**：IR-01/02/03；**P2 5**：IR-28/29/35/38/39；P1 0）。
> - **总判定**：**Gate-L NOT PASSED；1.0 未完成；C+3 内部冻结候选（D119/D120；非 release-ready/未发布）；发布冻结（D121–D126）；无发布；P0 不 waiver；L2**。H3 通过不改变 C+2/C+3、F-03/F-02/F-04、IR-29/35/38/39；IR-39（dev-latest R27 仍公开）仍待用户删除/决定（P15 复核 API 仍存在）。

## 1. 输入/方法/边界

- **输入**：`Man大文件\h3-2026-12-23\`（`h3-soak-night-c2-2026-12-23.json`、`h3-overnight-c2.log`、`h3-overnight-c2.log.txt`、两份失败启动日志、`SHA256SUMS`）；`docs/l9.5/h3-soak-night-c2-2026-12-23-summary.{json,md}`；`scripts/stress-h3-soak.ps1`、`scripts/stress-h3.ps1`、`crates/lanc/tests/stress_h3.rs`；D136/D138/D139；C+2 worktree/归档、C+3 归档；`verify-29fi-execution-plan-2026-12-23`；GitHub Releases API（IR-39 现状）。
- **独立动作（只读）**：SHA256 复算（归档 5 文件与 `SHA256SUMS`）；Python 解析 20MB JSON（schema/计数/时间/iteration ok/exit/metrics）；读 soak/stress 脚本与 `stress_h3.rs` 预期逻辑；读日志头尾/逐轮/`H3 SOAK`/`H3_EXIT`；读失败启动日志；核 worktree/归档状态；git log 夜间窗口；API 查 dev-latest。
- **边界**：未重跑 H3、未跑 cargo/check/QEMU/构建/VM；未改被审/归档/清单/共享；未抢/未释锁；仅写 `docs/l9.5/independent-review-*`。

## 2. 归档/SHA256 独立复算

| 文件 | 大小 | P15 复算 SHA256 | 与 `SHA256SUMS` |
|---|---|---|---|
| `h3-soak-night-c2-2026-12-23.json` | 19,905,568 B | `8d71f211bbb9635b91c603c26a73c25875b24cc4a4684da65e3cd715d8d415ad` | ✓ |
| `h3-overnight-c2.log.txt`（UTF-8） | 606,149 B | `30aa0fcbd8df28f934715bc4b3186c24253b0058d940b69983672528696343dd` | ✓ |
| `h3-overnight-c2.log`（UTF-16） | 594,863 B | `536e0f4f1d9719ba45dcef7648c3389c7da49b80a15821c85d4ba679094db506` | ✓ |
| `h3-overnight-c2-failed-execpolicy-2026-12-23.log` | 186 B | `15baf21b99a84d8ef82da4185d3442b1fb074118750676aef061edca19db3db3` | ✓ |
| `h3-overnight-c2-failed-pwsh-notfound-2026-12-23.log` | 279 B | `09f4dfd64ac6c2e0087cef40df5a7acadbe6a6d56efbe3049843cc7965b165a3` | ✓ |

- 摘要 `artifacts` 记录的 JSON/log UTF-16/log UTF-8 字节与 SHA 与实测一致；**20MB JSON 未入库**（`docs/l9.5/h3-soak-night-c2-2026-12-23.json` 不存在；仅摘要入库）；归档在 `Man大文件\h3-2026-12-23\`。

## 3. JSON/运行事实独立核（5639/5639/0；8h）

- **schema**：`man-h3-soak/1`；`label=H3 overnight C+2 2026-12-23`；`generated_at=2026-12-24T06:02:11.4758+08:00`；`os=Microsoft Windows NT 10.0.26300.0`；`host=GUMENG`；环境 rustc/cargo 1.100.1、clang 23.1.7；`scale=1`；`hours_requested=8`；`max_iterations=0`；`iterations_requested=5`（soak 默认 `-Iterations=5` 参数；Hours 模式下由时限控制，实际跑 5639 轮；**非限制/非矛盾**，记录口径）。
- **时间/总量**：`started_at=2026-12-23T22:02:07.9081573+08:00`；`ended_at=2026-12-24T06:02:10.9859178+08:00`；`total_elapsed_s=28803.08`（8h+3.08s；由 `-Hours 8` 时限+收尾决定）；日志 `START 2026-12-23 22:02:06`、`H3_EXIT=0 END 2026-12-24 06:02:11`。
- **计数**：`iterations` 数组长 **5639**（iter 1..5639，无缺号）；`passed=5639`；`failed=0`；**全部 `ok=true`、`exit=0`**；每轮 `elapsed_s` 4.6–12.99s、和 28,794.99s（总 28,803.08s，差 8.09s 为收尾/开销）；每轮 5 指标（共 28,195 次指标运行）。
- **指标聚合（8h；并发噪声，仅作记录，不作性能结论）**：100k-lines-fn median 1.67s/max 4.95s、peak WS 251.1/283.3MB；10k-fields-struct 0.24/1.2s、4.7/11.2MB；10k-functions 1.2/3.86s、152.9/158.9MB；many-blocks-4k 0.47/1.89s、4.7/47.9MB；200-deep-nesting 0.24/1.19s、4.7/5.3MB（exit=1 预期负例）。
- **日志**：UTF-8 `.txt` 逐轮 `soak iter N: ok=True exit=0 wall=… metrics=5`（5639 行）；末段 `H3 SOAK: iterations=5639 passed=5639 failed=0 total=28803.1s`；`H3 SOAK PASSED`；`H3_EXIT=0 END 2026-12-24 06:02:11`；与 JSON 一致（UTF-16 原件 hash 在 SHA256SUMS；`.txt` 为同一日志 UTF-8 转存）。
- **结论**：JSON/日志/摘要/哈希/脚本判定链一致；**5639/5639 通过、0 失败、8h、exit 0**。

## 4. 200-deep-nesting metric exit=1（预期负例核）

- **脚本/测试语义**：`scripts/stress-h3.ps1` 运行 `cargo test -p lanc --test stress_h3 -- --ignored --nocapture`，仅当 cargo test 整个通过才输出 `H3 STRESS PASSED`；`scripts/stress-h3-soak.ps1` 的 `ok = ($code -eq 0) -and (输出匹配 H3 STRESS PASSED)`；metric `exit` 仅解析入统计，不决定 ok。
- **`stress_h3.rs`**：5 指标含“200 层嵌套——递归深度，不允许栈溢出”；断言 `matches!(m.exit, Some(0) | Some(1))` → 错误信息“崩溃或超时（只允许 0/1，禁止 101/超时）”；即指标只允许正常（0）或受控拒绝（1），禁止 101/超时/崩溃。
- **历史口径**：多份 gap-03 记录均写“200-deep 0.24–0.32s exit1；…H3 STRESS PASSED”（如 `gap-03-box-auto-deref-methods-2026-12-22.md:60`、`gap-03-by-value-self-move-2026-12-22.md:69` 等）→ **exit=1 是该负例的预期结果**（深嵌套被拒绝，不崩溃/不超时）。
- **P15 核**：5639 轮中该指标 5639 次 exit=1；其余 4 指标全部 exit=0；无 101/超时；cargo test 通过（soak ok=true）→ **预期负例成立，不是失败/不是缺陷**。
- 备注：若未来 H3 改变该负例期望或加新负例，应在 soak 摘要/metric 注释显式列“expected exit=1”集合（当前由测试+历史口径即可判定；建议改进记录可读性，非阻断）。

## 5. 启动失败/重启与并发（如实核）

- **启动失败**：22:00 首启执行策略阻止（`failed-execpolicy` 186B；START 22:00:00 / 无迭代 / H3_EXIT 空）；22:01 `pwsh` 不存在（`failed-pwsh-notfound` 279B；START 22:01:44 / 无迭代）；22:02:06 用 `powershell.exe -NoProfile -ExecutionPolicy Bypass`（仅本次进程，不改机器策略）重启成功；D136 记录与日志/归档一致。
- **并发**：H3 期间主线 B6-R2（22:10）→ B6-R14（06:01）持续推送+门/CI（P15 核夜间窗口 29 提交）；H3 在 `Man大文件\candidate-c2-work` @`be292d70` 独立 worktree，跑后 `git status` 空、HEAD 未变；主线提交不进 H3；但同机 CPU/磁盘竞争 → elapsed/峰值 RSS 带噪声；**非静默主机基准**（D138）；P15 坚持：**稳定性看 exit/`H3 SOAK PASSED`/失败数；不拿 drift/峰值当性能结论**。
- **隔离/未改对象**：C+2 sums `88ff6f05…`/514B；C+2 `ARCHIVE-SHA256` 9/9 bad=0；C+3 `ARCHIVE-SHA256` 10/10 bad=0；C+2/C+3 归档未改；H3 JSON 移出 worktree 归档（worktree clean）；C+3/C+2 冻结不变。

## 6. 独立意见：E02 / IR-24 / 29FI / 39 发现

### 6.1 E02 → `EXECUTED_VERIFY`
- E02（数据损坏/内存安全回归；P0 用例）已有：cargo **1747/0/6**、H1 120、H2 30、fuzz smoke 2000/1000/500（B5-R25 候选 C+2 证据）；H3 8h 部分现满足（P15 核）。
- **意见：E02 → EXECUTED_VERIFY**；E01 已 EXECUTED；**P0 用例执行不等于 P0 整体关闭**：Gate-L P0（IR-01/02/03；GAP-03/07/25）、6 项 PARTIAL（B01/B02/B03/B04/D01/E03）、物理/arm64/真实断电等仍 OPEN；**P0 不 waiver**；**不写 29/29**。
- 29FI：**23 EXECUTED / 6 PARTIAL / 0 / 0**（E02 PARTIAL→EXECUTED；剩余 PARTIAL：B01/B02/B03/B04/D01/E03）。

### 6.2 IR-24 → `CLOSED_BY_REVIEW`
- H3-overnight 缺失项已满足：8h、5639/5639、0 失败、H3_EXIT=0、H3 SOAK PASSED、哈希/日志/脚本预期/启动失败/并发噪声均核；EV-H3 证据完整（20MB 本地归档+摘要入库）。
- **限制随证据记录（不改变关闭；不作全过/性能基准）**：单次 8h（非多夜/非 24h）；宿主并发非静默（B6 29 提交+门/CI）→ elapsed/RSS 噪声、非静默基线；22:00/22:01 两次启动失败（D136；未跑/已留日志）；200-deep-nesting 为预期负例；宿主 Windows（非 clean VM/物理边界）；指标仅 5 例；H3 不关闭 IR-29（D16/smoke 口径，另一 P2）；F-03/F-02/F-04 不变（F-04 带限制关闭）。
- 选择 `CLOSED_BY_REVIEW`（非 CLOSED_WITH_LIMITATIONS）：证据已补齐并独立核验；限制为证据口径/环境边界而非用户签核豁免；不涉及 P0 waiver。

### 6.3 39 发现计数（v15）
- **39 发现**：`CLOSED_BY_REVIEW` **22**（P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 14：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/**24**）；`CLOSED_WITH_LIMITATIONS` 1（IR-06）；`FIXED` 4（IR-04/08/16/22）；`PARTIAL` 4（IR-09/10/11/12）；**`OPEN` 8**（**P0 3**：IR-01/02/03；**P2 5**：IR-28/29/35/38/39；P1 0）。
- **29FI**：**23/6/0/0**；**非 29/29**。
- **其他不变**：IR-35 OPEN（本地重打边界）；IR-38 OPEN（D03 诊断缺口）；IR-39 OPEN（dev-latest R27 **仍公开**——P15 复核 API 仍存在；待用户删除/决定；未删前按历史存在、不新增、不宣传；C+3 未上传）；IR-28/29 OPEN；F-03/F-02 OPEN；F-04 不变；C+3 内部冻结候选；发布冻结（D121–D126）；无 release；**Gate-L NOT PASSED；1.0 未完成；P0 不 waiver；L2**。

## 7. 证据索引

- **H3 归档**：`C:\Users\20823\Desktop\Man大文件\h3-2026-12-23\{h3-soak-night-c2-2026-12-23.json,h3-overnight-c2.log,h3-overnight-c2.log.txt,h3-overnight-c2-failed-execpolicy-2026-12-23.log,h3-overnight-c2-failed-pwsh-notfound-2026-12-23.log,SHA256SUMS}`；摘要 `docs/l9.5/h3-soak-night-c2-2026-12-23-summary.{json,md}`。
- **脚本/测试**：`scripts/stress-h3-soak.ps1`、`scripts/stress-h3.ps1`、`crates/lanc/tests/stress_h3.rs`（`matches!(m.exit, Some(0)|Some(1))`；200-deep 负例）。
- **决策/记录**：D136（19 §4.59）、D138（§4.61）、D139（§4.62）、D137（§4.60）；`docs/l9.5/verify-29fi-execution-plan-2026-12-23`（22/7/0/0 现状；E02 PARTIAL/H3）；verify task-22（在途）。
- **P15 独立复算（摘要）**：5 文件 hash 全匹配；JSON 5639 iter/全 ok/exit0；metrics 5639×5；200-deep exit=1×5639；worktree `be292d70` clean；C+2 9/9、C+3 10/10；夜间 29 提交；API dev-latest 仍存在（R27）。

## 8. Housekeeping / 需 Lead/verify 项

- verify task-22（在途）与 P15 意见合并：29FI 22/7→**23/6/0/0**；E02→EXECUTED；IR-24→CLOSED_BY_REVIEW；readiness（E02/H3）回填；Lead 更新 manifest/HANDOFF/19（**待 verify+independent 复核后**）与 F-04/总览。
- H3 摘要/JSON 未入库（20MB 本地归档）；`iterations_requested=5` 为 soak 默认参数（Hours 模式下不限制；建议摘要注明，非阻断）；`200-deep expected exit=1` 建议在摘要/metric 注释显式列（非阻断）。
- 未变：IR-39（dev-latest R27 仍公开；D128 待用户删/决定；未删前按历史存在）；IR-38/35；C+3 内部冻结/发布冻结；F-03/F-02/F-04；P0 不 waiver；L2。

## 9. 签署与限制

- 本意见为独立评审 L2 只读复核（task-23）：确认 H3 8h 真实性与计数（5639/5639/0；28803.08s；H3_EXIT=0；H3 SOAK PASSED）、200-deep 预期负例、启动失败/重启、并发/非静默限制；**E02 → EXECUTED_VERIFY；IR-24 → CLOSED_BY_REVIEW；29FI → 23/6/0/0；39 发现 → CLOSED_BY_REVIEW 22 + CLOSED_WITH_LIMITATIONS 1 + FIXED 4 + PARTIAL 4 + OPEN 8（P0 3、P2 5）**；**不代签** Lead/用户发布/验收、不宣告 29/29/F-04 全过/F-03/F-02 关闭/C+3 release-ready/发布/Gate-L 通过/1.0 完成；P0 不 waiver；L2。
- 本报告仅写 `docs/l9.5/independent-review-*`；未改被审对象/归档/清单/共享；未重跑 H3；未跑 cargo/check/QEMU/构建/VM；未抢/未释锁。
