# task-184：B20 终稿批次核验 — **全 39 目录探针 351/351**；**R37 att1 DAP flake → rerun HTTP 201 → att2 in_progress**；CI **35 success / 4 pending**；计数 2187/261/351/矩阵 129（r315/批 244）；**台账重建核查：结构/计数/引用/提交 40/40 一致；⚠ evidence 8/40 不符（R15–R19、R27–R29）→ 有条件通过/未完全验证（§4A）；B20 clean 0/40 不追溯；不称 clean；B21 未触碰**

> 角色：verify-release（task-184；B20 收口后空窗；未占锁；未动 B21；无付费）。**B20 非 B19/B18/B17/B9；不代签/不称 clean/不关 Gate；D398 待用户。**
> **结论**：①**全 39 目录探针 351/351**（`b20r1`–`b20r39` ×9；README 表自动解析；209.2s；mismatch=0；二进制 `A663570B97F1AF14`；`910f778f..c933bed3` 与 `c933bed3..HEAD` 除 `crates/lanc/tests` 外源码 diff 空 → B20 tests/docs-only、二进制有效）。②**R37 `fdb3455d` run `52409183989`**：att1 windows-latest `162116670068` step 10 Tests — `dap_pause_during_step_in_into_long_call_then_continue ... FAILED`；`panicked at crates/lanc/tests/dap.rs:16067:5`；**106 passed / 1 failed**（17.18s）；其他 3 job success；**rerun → HTTP 201 → att2 in_progress（windows `162126338180`；linux-full/ubuntu/arm success）**；att1 failure 保留。③**CI（07:58 快照）**：R30 `52407746092`、R31 `52407912412`、R32 `52408087548`、R33 `52408245050`、R34 `52408402305`、R36 `52408704033` **success**；**R35、R37-att2、R38、R39 in_progress** → **B20 35 success / 4 pending**；**CI 未全绿 → 不称 clean**。④计数：**tests 2187；miscompile 261；探针 39 目录/351；全仓 117 目录/1053；矩阵行 129（summary 315/r277–r315；MD 244/批 206–244）；R40 全量 261 passed/868.89s（记录）；borrow 179；R-12 11/11；BI sha `58cd568f…`**。⑤**台账重建核查**（见 §4 + §4A）：结构/序列/引用/提交映射 **40/40 一致**；但 **evidence 8/40 不符**（R15–R19、R27–R29；实际 committed 为 R14/R26 旧值，重建值疑按 tests 派生）→ **台账为 R40 重建派生件、有条件通过、未完全验证**；原 `ledger.json` 从未入 git、不可得；已按 Lead D454 在 B20 台账/终稿追加「Lead D454 更正/verify 重算」节（旧记录保留）。**B20 clean 0/40 不追溯；不称 clean；不关 Gate；B21 未触碰；无付费。**

## 1. 探针（全量独立重跑）

- **351/351**：39 目录 × 9 形；`--run` 退出值 vs README 表；mismatch=0；bad=0；209.2s；记录 `C:\tmp\t184-b20-probes.txt`。
- 二进制 `A663570B97F1AF14`（B17 终稿构建）；B20 39 批均 tests/docs-only（新 `b20_r1..b20_r39` 39 个 `#[test]`）。

## 2. R37 rerun 记录

| 项 | 值 |
|---|---|
| commit / run | `fdb3455d` / **`52409183989`** |
| att1 | windows-latest `162116670068` step 10 Tests failure：`dap_pause_during_step_in_into_long_call_then_continue` FAILED；`dap.rs:16067:5`；106 passed/1 failed（17.18s）；其他 3 job success；旧 DAP 时序 flake 族 |
| rerun | `POST rerun-failed-jobs` → **HTTP 201** |
| att2 | **in_progress**（windows `162126338180`；linux-full `162126339581`/ubuntu `162126340454`/arm `162126340558` success） |
| 结论 | **att2 待终态**；att1 failure 保留 |

## 3. CI 回填（07:58 快照）

| 轮 | commit | run | 状态 |
|---|---|---|---|
| R30 | `cc85ec18` | `52407746092` | att1 **success** |
| R31 | `9693c2b1` | `52407912412` | att1 **success** |
| R32 | `70869cc4` | `52408087548` | att1 **success** |
| R33 | `cfab46b6` | `52408245050` | att1 **success** |
| R34 | `61c2c6c6` | `52408402305` | att1 **success** |
| R35 | `6d85540f` | `52408554201` | att1 in_progress |
| R36 | `90dc2e10` | `52408704033` | att1 **success** |
| R37 | `fdb3455d` | `52409183989` | att1 failure → **att2 in_progress** |
| R38 | `5b79f623` | `52409336525` | att1 in_progress |
| R39 | `00711b16` | `52409494361` | att1 in_progress |

- B20 **35 success / 4 pending**（R35、R37-att2、R38、R39）；R40 docs-only；**CI 未全绿 → 不称 clean**。

## 4. 台账重建核查（B20 `ledger.json` 丢失后由 git 重建）

- **重建产物**：仓库/桌面搜索无 `ledger.json`；重建台账 = `docs/l9.5/mainline-40-rounds-2026-12-29-b20.md`（R40 `76fa6e45` 新增 **391 行**；总 408 行）。
- **结构**：**40 行（B20-R1..R40，唯一/连续 1..40）**；**40 节（`## B20-R1..R40`，唯一/连续 1..40）**。
- **计数序列**：tests **2149..2187**（R1–R39 每轮 +1；38 增量）；miscompile **223..261**（每轮 +1）；R40 终稿记 2148→2187 / 222→261；与终稿/evidence/manifest（2187/261）一致。
- **引用**：39 份 `b20-r*-opt-levels-2026-12-29.md` 存在；R40 引 `b20-final-2026-12-29.md`（无 b20-r40 报告，符合）；39 探针目录 `b20r1..r39` 各 9 `.man`；39 个 `b20_r*` 测试函数；矩阵 r277–r315 / 批 206–244；全仓 117/1053。
- **提交**：R1–R39 各 **1** 个 `B20-Rn/40` 提交（39）；R40 `76fa6e45` 终稿 + `c933bed3` CI 快照更新；共 44 个 B20-R 相关提交（含 4 个 Lead/verify 提交）。**提交/轮次/引用映射一致**；**evidence 8/40 不符见 §4A**。
- **边界**：台账无逐轮 commit SHA 列（提交一致性经 commit subject/报告/探针/测试名映射核）；**原 `ledger.json` 内容不可得 → 与原始逐字节/无损一致性不可证**；重建版结构与计数一致。

## 5. 计数 / 终稿核对

| 项 | 结果 |
|---|---|
| tests | manifest **2187**；evidence gate_expected **2187**（tests 2191/ignored 6/cargo_passed 2185） |
| miscompile | manifest **261**；evidence bins **261**；终稿 261/261；**R40 全量 261 passed/0 failed/868.89s**（记录；未重跑） |
| 探针 | **39 目录/351**；全仓 **117 目录/1053**；**351/351 独立重跑匹配** |
| 矩阵 | 行 129 不变；summary **315**（r277–r315）；MD **244**（批 206–244） |
| borrow / R-12 / BI | **179** / **11/11**（同二进制 task-175 重跑）/ **`58cd568f…`** 未变 |
| 终稿 | `b20-final-2026-12-29.md`；B20 40/40 closed `c933bed3`；B21 已启动（未触碰） |

## 6. 边界 / 残余

1. **B20 clean 0/40 不追溯**（全量门未跑：锁 busy 全期）；**不称 clean**；不关 Gate；不预判 B21。
2. **R37 att2 windows in_progress**；R35/R38/R39 in_progress；**R37 att1 failure 保留**；R40 docs-only。
3. **台账重建**：未发现不一致；但原 `ledger.json` 丢失 → 无损恢复不可证；无逐轮 SHA 列。
4. R40 全量 261 passed 未重跑（采用终稿记录）；cargo 全套未重跑；探针/计数独立核验。
5. 未占锁/未动 B21；无付费；B20 非 B19/B18/B17/B9；IR-83 OPEN；GL-07 F1；GL-04a/GL-04c 未完成；Gate-L NOT_PASSED；1.0 未完成；D398 待用户。

## 7. 证据

本报告 + `verify-task-184-b20-final-ledger-2026-12-29.json`；归档 `Man大文件\task-184-b20-final-ledger-2026-12-29\`（`t184-b20-probes.txt`、R37 att1 windows 日志、台账核查记录、SHA256SUMS）。关联：`b20-final-2026-12-29.md`、`mainline-40-rounds-2026-12-29-b20.md`、`b21-handoff-brief-2026-12-29.md`。

## 4A. Lead D454 增补 — 8 轮 evidence 逐轮重算（task-185 independent 91593f01；2026-12-29）

> 按 Lead D454：以当轮 commit 的 docs/l9.5/evidence-counts.json 为准；五元组 = bins/tests/ignored/cargo_passed/gate_expected。**不改测试/代码；不触 B21；旧记录保留**。已把同表追加到 docs/l9.5/mainline-40-rounds-2026-12-29-b20.md 与 docs/l9.5/b20-final-2026-12-29.md 的「Lead D454 更正/verify 重算」节。

| 轮 | commit | 当轮 committed evidence（实际） | 重建台账写值 | 判定 |
|---|---|---|---|---|
| B20-R15 | f86148ce | **131/2166/6/2160/2162** | 131/2167/6/2161/2163 | 不符（实际=R14 快照；commit field 062ed593） |
| B20-R16 | 4f9050a1 | **131/2166/6/2160/2162** | 131/2168/6/2162/2164 | 不符（同上） |
| B20-R17 | 46e94e13 | **131/2166/6/2160/2162** | 131/2169/6/2163/2165 | 不符（同上） |
| B20-R18 | af9ecc94 | **131/2166/6/2160/2162** | 131/2170/6/2164/2166 | 不符（同上） |
| B20-R19 | 6f5e4eb0 | **131/2166/6/2160/2162** | 131/2171/6/2165/2167 | 不符（同上） |
| B20-R27 | de545b00 | **131/2178/6/2172/2174** | 131/2179/6/2173/2175 | 不符（实际=R26 快照；commit field 4ebb9578） |
| B20-R28 | 6911afc0 | **131/2178/6/2172/2174** | 131/2180/6/2174/2176 | 不符（同上） |
| B20-R29 | 93e43b85 | **131/2178/6/2172/2174** | 131/2181/6/2175/2177 | 不符（同上） |

- 上下文：R15–R19 committed 全为 131/2166/6/2160/2162（=R14）；R20 才为 131/2172/6/2166/2168；R27–R29 committed 全为 131/2178/6/2172/2174（=R26）；R30 才为 131/2182/6/2176/2178。
- **8 轮中间 evidence 快照从未提交**；重建值无 git 证据（疑按 tests=2148+n 推导：gate_expected 2163..2167 / 2175..2177）；**重建派生、原文缺失/不符**。
- **结论**：**B20 台账 = R40 从 git 重建的派生件 → 有条件通过（结构/映射/计数/探针/矩阵 40/40；evidence 8/40 不符；原 ledger.json 从未入 git、不可得）**；**不可称台账完全验证/原始已核**。**tests 2187、miscompile 261/261、探针 39/351、矩阵 129/r315、clean 0/40 不受影响**；不称 clean；不关 Gate。
