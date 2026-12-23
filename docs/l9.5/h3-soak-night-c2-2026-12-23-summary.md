# H3 8h overnight soak — C+2 worktree（2026-12-23 22:02:06 → 2026-12-24 06:02:11）

> **结论：H3 SOAK PASSED；H3_EXIT=0；5639/5639 轮通过、0 失败、总 28803.08s。** 这是 Lead 初步核对；**E02/IR-24/29FI 需 verify + independent 复核后才更新**。不是发布/不是 Gate-L/1.0 通过；C+2/C+3 未改；不发布；P0 不 waiver；L2。

## 运行事实

- 命令：`powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts\stress-h3-soak.ps1 -Hours 8 -Scale 1.0`（仅本次进程 Bypass；不改机器策略）
- 开始/结束：`2026-12-23T22:02:07.9081573+08:00` → `2026-12-24T06:02:10.9859178+08:00`；总 28803.08s；hours=8；scale=1
- 迭代：**5639**；passed **5639**；failed **0**；all ok=True；iteration exit codes=[0]
- host `GUMENG` / `Microsoft Windows NT 10.0.26300.0`；rustc/cargo/clang 见 JSON；worktree C+2 `be292d70`（H3 不改代码）
- 失败启动：22:00 执行策略阻止（未跑）；22:01 `pwsh` 不存在；22:02:06 重启成功（D136）；失败日志留档。

## 5 项压测指标（5639 轮）

| 指标 | elapsed 中位/最大 (s) | peak WS 中位/最大 (MB) | 指标 exit |
|---|---|---|---|
| 100k-lines-fn | 1.67 / 4.95 | 251.1 / 283.3 | [0] |
| 10k-fields-struct | 0.24 / 1.2 | 4.7 / 11.2 | [0] |
| 10k-functions | 1.2 / 3.86 | 152.9 / 158.9 | [0] |
| 200-deep-nesting | 0.24 / 1.19 | 4.7 / 5.3 | [1] |
| many-blocks-4k | 0.47 / 1.89 | 4.7 / 47.9 | [0] |

> 注意：`200-deep-nesting` 指标 exit=1（H3 脚本仍判定迭代通过；verify 复核其是否为预期负例）；H3 迭代级 exit 全 0。

## 并发噪声（D138）

- H3 运行期间主线 B6-R2（22:10）→ B6-R14（06:01）持续推送并跑全量门/CI；H3 在 **C+2 独立 worktree**，主线提交不进 H3；但 CPU/磁盘竞争使 elapsed/峰值 RSS 带并发噪声。
- **非静默主机基准**；稳定性看 exit/`H3 STRESS PASSED`/失败数；**不拿 drift/峰值内存当性能结论**。

## 证据

- 全量 JSON：`C:\Users\20823\Desktop\Man大文件\h3-2026-12-23\h3-soak-night-c2-2026-12-23.json`；19,905,568 B；SHA256 `8d71f211bbb9635b91c603c26a73c25875b24cc4a4684da65e3cd715d8d415ad`（20MB，本地归档不入库）
- 日志（UTF-8）：`C:\Users\20823\Desktop\Man大文件\h3-2026-12-23\h3-overnight-c2.log.txt`；SHA256 `30aa0fcbd8df28f934715bc4b3186c24253b0058d940b69983672528696343dd`
- SHA256SUMS：`C:\Users\20823\Desktop\Man大文件\h3-2026-12-23\SHA256SUMS`
- 失败启动日志：`C:\Users\20823\Desktop\Man大文件\h3-2026-12-23` 下 execpolicy / pwsh-notfound 两份
- 本摘要：`docs/l9.5/h3-soak-night-c2-2026-12-23-summary.json` / `.md`

## 待复核/未更新

- verify-release（task-22）：核对 JSON/计数/日志/指标/并发口径，更新 29FI E02/readiness；建议 E02 是否 EXECUTED、IR-24 是否关闭。
- independent-review（task-23）：独立复核 H3 真实性/计数/并发限制；给出 E02/IR-24 关闭意见，更新 39 发现矩阵/29FI 计数。
- **未复核前**：E02 仍 PARTIAL、IR-24 仍 OPEN、29FI 仍 22/7/0/0；不写 29/29/全关；不发布；C+3 不动；P0 不 waiver；L2。
