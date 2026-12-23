# H3 8h overnight（C+2 `be292d70`）证据复核 —— verify（2026-12-24 06:0x；task-22）

> 角色：并行 AI-2 `verify-release`（task-22）。触发：Lead 2026-12-24 06:0x（D139）：H3 8h 完成；`verify` + `independent` 复核后再更新 E02/IR-24/29FI。本文件 = **verify 独立核对**（只读原始 JSON/日志/SHA/脚本；**不重跑 H3**；不改 C+2/C+3；不改 status/HANDOFF/19/独立评审文件；不发布）。
> **结论（verify 建议；待 independent P15 复核/Lead 采纳）**：H3 证据真实、自洽、符合脚本口径 → **E02 建议 → `EXECUTED_VERIFY`**（C+2 E2；残余限制见 §5）；**IR-24 建议 → `CLOSED_BY_REVIEW`（带残余限制；非 P0/P1；不 waiver）**；**29FI → 23 EXECUTED_VERIFY / 6 PARTIAL / 0 / 0**（**非 29/29**）；readiness c3 计数 **4/24/0/4/1/0 不变**；**H3 不关闭 IR-29**（D16/smoke 口径）；IR-28/35/38/39 等状态不变；C+3 内部冻结不变；不发布；P0 不 waiver；L2。

## 1. 证据/SHA/大小（独立复算；均匹配）

| 证据 | 大小 | SHA256（独立计算 = 归档 SHA256SUMS/Lead 值） |
|---|---|---|
| `h3-soak-night-c2-2026-12-23.json`（本地归档，20MB 不入库） | 19,905,568 B | **`8d71f211bbb9635b91c603c26a73c25875b24cc4a4684da65e3cd715d8d415ad`** |
| `h3-overnight-c2.log.txt`（UTF-8 名；实际混合编码，见 §4） | 606,149 B | **`30aa0fcbd8df28f934715bc4b3186c24253b0058d940b69983672528696343dd`** |
| `h3-overnight-c2.log`（UTF-16） | 594,863 B | `536e0f4f1d9719ba45dcef7648c3389c7da49b80a15821c85d4ba679094db506` |
| 失败启动日志 execpolicy | 小 | `15baf21b99a84d8ef82da4185d3442b1fb074118750676aef061edca19db3db3` |
| 失败启动日志 pwsh-notfound | 小 | `09f4dfd64ac6c2e0087cef40df5a7acadbe6a6d56efbe3049843cc7965b165a3` |
| `SHA256SUMS` | — | 5/5 文件逐项匹配；归档路径 `C:\Users\20823\Desktop\Man大文件\h3-2026-12-23\` |

- 归档与 SHA256SUMS 一致；JSON 20MB 本地（不入库）符合 D54/D55；**verify 未改归档**。
- 时间：`started_at=2026-12-23T22:02:07.9081573+08:00`；`ended_at=2026-12-24T06:02:10.9859178+08:00`；`total_elapsed_s=28803.08`；独立计算 `(ended-started)=28803.08s`（= 8h + 3.08s；`Hours=8` 截止检查在迭代开始前，最后一轮 4.7s → 超出 ~3s 属预期）；`hours_requested=8`；`scale=1`。
- `iterations_requested=5` 为脚本默认参数（`-Hours 8` 时由 hours 驱动）；`max_iterations=0`；实际 `iterations_run=5639`（非 5；符合 hours 循环逻辑）。

## 2. JSON/日志计数核对（独立复算）

- **JSON**（schema `man-h3-soak/1`；label `H3 overnight C+2 2026-12-23`；host `GUMENG`；env rustc/cargo 1.100.1、clang 23.1.7）：
  - `iterations` 数组长度 **5639**；`passed=5639`、`failed=0`；逐轮 `ok=true` **5639/5639**；逐轮 `exit=0` **5639/5639**；`iter` 1..5639 连续；每轮 5 指标齐全。
  - 逐轮耗时 min/median/max = 4.6 / 4.91 / 12.99s；`sum(iter elapsed)=28795.0s`（vs 28803.08s；差 8.1s 为轮间/收尾开销，合理）。
- **日志**（去 NUL 后解码；见 §4 编码说明）：`soak iter` **5639** 行、`ok=True` **5639**、`ok=False` **0**、`OVER-BUDGET` **0**、`panicked` **0**、`H3 SOAK FAILED`/`H3 STRESS FAILED` **0**；`H3 SOAK: iterations=5639 passed=5639 failed=0 total=28803.1s`；**`H3 SOAK PASSED` ×1**；**`H3_EXIT=0`**；`START 2026-12-23 22:02:06`；`H3_EXIT=0 END 2026-12-24 06:02:11`。
- **通过条件（脚本源码核对）**：`stress-h3-soak.ps1`：每轮 `ok = (code==0) && (out -match 'H3 STRESS PASSED')`；`failed>0` 或 `iter==0` → `H3 SOAK FAILED; exit 1`；否则 `H3 SOAK PASSED`（exit 0）。`stress-h3.ps1`：`cargo test -p lanc --test stress_h3 -- --ignored --nocapture --test-threads=1` exit 0 后打印 `H3 STRESS PASSED`。→ JSON/日志自洽（5639/5639、0 失败、PASSED、H3_EXIT=0）。
- **H3 不修改代码**：C+2 worktree `C:\Users\20823\Desktop\Man大文件\candidate-c2-work` = **`be292d70`**（C+2 E2），`git status` 干净（0 变更）；JSON 已移出 worktree 归档（log 显示移动/长度输出；worktree clean 佐证）。

## 3. 5 指标 + `200-deep-nesting` exit=1（预期性核对）

| 指标 | elapsed 中位/最大 (s) | peak WS 中位/最大 (MB) | 逐轮 exit（5639 轮） | 预算（scale=1.0 硬红线） | 判定 |
|---|---|---|---|---|---|
| 100k-lines-fn | 1.67 / 4.95 | 251.1 / 283.3 | 0 ×5639 | 10s / 2048MB | 通过（远低） |
| 10k-fields-struct | 0.24 / 1.2 | 4.7 / 11.2 | 0 ×5639 | 10s / 512MB | 通过 |
| 10k-functions | 1.2 / 3.86 | 152.9 / 158.9 | 0 ×5639 | 10s / 1024MB | 通过 |
| **200-deep-nesting** | 0.24 / 1.19 | 4.7 / 5.3 | **1 ×5639** | 2s / 256MB | **通过（exit 1 被显式允许）** |
| many-blocks-4k | 0.47 / 1.89 | 4.7 / 47.9 | 0 ×5639 | 10s / 1024MB | 通过 |

- **`200-deep-nesting` exit=1 是否预期？→ 是（脚本显式允许的 0|1；非迭代失败）**：
  - `crates/lanc/tests/stress_h3.rs` L200–234：`200-deep-nesting` 生成 200 层嵌套 `if`；红线断言 **`matches!(m.exit, Some(0) | Some(1))`**——**只允许 0/1，禁止 101（panic）/超时/栈溢出**（报错文本："只允许 0/1，禁止 101/超时"）；exit=1 为受控的非零退出（编译器拒绝/诊断路径），不是崩溃（无 101/panic；无超时）。
  - 该指标目标红线 2s/256MB（L236–242 `_ => (2.0, 256.0)`）；实测 0.24s/5.3MB，**未触发 OVER-BUDGET**；5639 轮一致 exit=1；日志无 `panicked`/`OVER-BUDGET`。
  - H3 通过条件是**迭代 exit=0 + `H3 STRESS PASSED`**，指标 exit=1 仅在允许集合内且不影响通过；`stress-h3-soak.ps1` 不把 0|1 指标失败化（与 stress_h3 一致）。→ **预期/允许行为；不是 H3 缺陷/失败**（建议未来在摘要/基线表注明 "200-deep exit=1 为允许负例路径" 以免误读——本复核已记）。
- **其他**：无 OVER-BUDGET（若 scale=1.0 超预算 stress_h3 会 panic → 迭代失败；实测 5639/5639 通过）；无 101/超时；峰值 WS 于 100k-lines-fn 最大 283.3MB（预算 2048MB）。

## 4. 启动失败/重启 + 日志编码 + 并发口径（核对）

- **启动失败/重启（D136）**：`execpolicy` 失败日志：`START 2026-12-23 22:00:00`、`H3_EXIT=`（空）、`END 22:00:00`；`pwsh-notfound`：`START 2026-12-23 22:01:44`、`H3_EXIT=`（空）；成功 run 日志：`START 2026-12-23 22:02:06`、JSON started `22:02:07.908`、`H3_EXIT=0 END 2026-12-24 06:02:11`。失败日志本身仅记 START/END/空 H3_EXIT（未含具体错误文本；原因=Lead/D136 记录的执行策略/pwsh 不存在）；时间线一致。成功 run 为 22:02:06 起、约 06:02 结束（~8h）。
- **日志编码观察（如实）**：`h3-overnight-c2.log.txt`（606,149B；SHA `30aa0fcb…`）并非纯 UTF-8：**BOM + ASCII 头（约 251B：queued_restart2/START）+ 随后 UTF-16LE 段（297,228 个 NUL）+ 结尾 ASCII 行（H3_EXIT=0/JSON）**；按 UTF-8 直读会出现字符间空格；**去 NUL 后**全部标记（5639 iter / PASSED / H3_EXIT=0）可核；原 UTF-16 `.log`（594,863B；SHA `536e0f4f…`）同归档。→ 内容一致、SHA 固定；**仅可读性/编码混用注意**（非 H3 失败；后续 runner 可统一 UTF-8）。
- **并发（D138）**：H3 期间主线 B6 持续推送——`git log` 22:00–06:05 共 **29 提交**（B6-R2 22:10 → R14 06:01 + 回填/D139），含全量门/CI；H3 在 C+2 独立 worktree（be292d70；主线提交不进 H3）。→ **非静默主机基准**；elapsed 峰值带 CPU/磁盘竞争噪声；**不拿 drift/峰值当性能结论**；稳定性看 exit/PASSED/失败数（5639/5639/0）。
- **H3 证据覆盖**：H3 跑的是 **C+2 E2 (`be292d70`)** worktree（非 C+3/E4）；C+3/E4 的改动为 repair-485 install.sh/smokes + checks.rs test-only fixture（E3→E4 仅测试夹具）；**H3 未在 C+3/E4 重跑**（与 E02 证据基线=C+2 E2 一致）；C+3 冻结/FI 闭合不受影响；C+3 仍非 release-ready/未发布。

## 5. E02 / IR-24 / 29FI / readiness 建议

- **E02 各项（候选 C+2 E2 `be292d70`）**：cargo 全量 **1747/0/6**（B5-R25 `b7ed0596`；verify 复核）；H1 **120**；H2 **30**（seed 2026122301）；fuzz smoke **2000/1000/500**；**H3 8h：5639/5639/0，5 指标在预算内，无 panic/超时，H3 SOAK PASSED/H3_EXIT=0**；200-deep exit=1 为允许路径。→ **verify 建议：E02 → `EXECUTED_VERIFY`**（不再 PARTIAL）。**限制（随行保留，不 waiver）**：①证据基线 = C+2 E2（非 C+3/E4 重跑；C+3 仅 test-only 夹具/installer 修复）；②H3 非静默、与主线 B6 并发 → 非性能基准；③单次 8h run；④fuzz smoke 规模（2000/1000/500）非长时 fuzz；⑤IR-28 flake 仍 OPEN（E4 本地 run1；与 E02 无新关联）；⑥H3 不关闭 IR-29（D16/smoke 口径）；P0 不 waiver（IR-01/02/03 等仍 OPEN）。
- **IR-24 关闭建议**：IR-24 的缺失项 = H3 8h/E02 证据；现 **H3 完成、证据自洽、E02 可 EXECUTED** → **满足；建议 `CLOSED_BY_REVIEW`（带上述残余限制）**（P2；非 P0/P1；不 waiver）。若 independent P15 认为"非静默/C+2 非 C+3/单次 8h"落在"限制"而非"已闭环证据"，可改 `CLOSED_WITH_LIMITATIONS`——由 P15/Lead 定；verify 不单方关闭。
- **29FI**：E02 → EXECUTED_VERIFY；**23 EXECUTED_VERIFY / 6 PARTIAL / 0 / 0**（剩余 PARTIAL：B01/B02/B03/B04/D01/E03）；**不写 29/29**；P0 不 waiver。
- **readiness c3**：E02/H3/IR-24 相关更新；计数 **4/24/0/4/1/0 不变**（REL-07 仍 PARTIAL：B01/B02/B03/B04/D01/E03、IR-35/38、物理/arm64/真实断电等；E02/H3 不再是 gap；REL-09 PARTIAL：IR-31/32 已 CLOSED_BY_REVIEW、C+2 保留 DEFECT 2）；IR-24 记"verify 建议 CLOSED_BY_REVIEW（待 independent P15）"；E02 EXECUTED；release freeze D124–D126、D119 C+3 内部冻结、IR-35/38/39 等不变；**需 independent P15 复核**。
- **待**：independent **P15**（task-23）；Lead 采纳/回填 manifest/HANDOFF/19（verify 不改）；IR-24 关闭由 P15/Lead；IR-39 用户删 Release；IR-35/38；H3 不关 IR-29；不发布；P0 不 waiver；L2。
