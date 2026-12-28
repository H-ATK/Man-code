# task-180：D444 免费 att2 rerun — **B19-R7 att1 linux-full `manc` e2e flake（2 测试；cli.rs 277/351；2001 passed/2 failed）→ rerun HTTP 201 → att2 completed/success 4/4**；B19 R10/R11/R13 success、R12/R14–R18 in_progress；**B18 35 success 核对通过**；不称 clean

> 角色：verify-release（task-180；D444 授权；公开仓标准 runner 免费；未占锁；未动 B19 WIP）。**不代签/不称 clean/不关 Gate；无付费。**
> **结论**：①**B19-R7 `45c2db47` run `52370982628`**：att1 linux-full `161986827264` step 10「cargo test --workspace (linux full v1)」failure — `end_to_end_functions`（`crates/manc/tests/cli.rs:277:5`）与 `end_to_end_for_and_break`（`cli.rs:351:5`）`assertion left == right failed: 编译失败`；**17 passed / 2 failed**；linux-full audit **2001 passed / 2 failed / 6 ignored**；exit 101；其他 3 job（windows/ubuntu/arm）success；**旧 `manc` e2e 偶发族、非 R7 探针/非本轮代码**（`git diff 45c2db47 379834a9 -- crates/manc` 空；R8/R9 同树含 R7 探针 success）。**`POST rerun-failed-jobs` → HTTP 201 → att2 completed/success 4/4**（linux-full `162006534372` success；windows/ubuntu/arm success）；att1 failure 保留。②**B19（04:22 快照）**：**R10 `52373592543`、R11 `52374034851`、R13 `52374734744` att1 success**；**R12 `52374213390`、R14–R18 in_progress**；B19 success 12 轮（R1–R6、R8–R9、R7-att2、R10、R11、R13）；B19 继续。③**B18 CI 核对：35 success（R5–R39）**——R35–R39 `52363406248`/`52363767312`/`52364215680`/`52364664003`/`52365089373` 均 completed/success；R24/R27 att2 success；R1–R4 Format failure 保留；R40 docs-only；**B18 clean 0/40 不变**。

## 1. R7 rerun 记录

| 项 | 值 |
|---|---|
| commit / run | `45c2db47` / **`52370982628`** |
| att1 | completed/**failure**（linux-full `161986827264`；step 10 `cargo test --workspace`；2 failed/17 passed；audit 2001/2/6；exit 101；其他 3 job success） |
| 失败测试/证据 | `end_to_end_functions` → `cli.rs:277:5`；`end_to_end_for_and_break` → `cli.rs:351:5`；`assertion left == right failed: 编译失败` |
| 归因 | 旧 `manc` e2e 偶发（`crates/manc` R7→R8/R9 diff 空；R8/R9 同树含 R7 探针且 success；未改 manc）；**非 R7 探针/非代码回归** |
| rerun | `POST /repos/H-ATK/Man-code/actions/runs/52370982628/rerun-failed-jobs` → **HTTP 201**；att2 开始 `2026-12-28T20:14:12Z` |
| att2 | **completed/success 4/4**：linux-full `162006534372` success；windows `162006621840`、ubuntu `162006628236`、arm `162006537893` success |
| 结论 | **att2 success — R7 CI green**；att1 failure 保留 |

## 2. B19 CI 回填（04:22 快照）

| 轮 | commit | run | 状态 |
|---|---|---|---|
| R7 | `45c2db47` | `52370982628` | att1 failure → **att2 success 4/4** |
| R10 | `29726902` | `52373592543` | att1 **success** |
| R11 | `7d1935d5` | `52374034851` | att1 **success** |
| R12 | `cf0c8452` | `52374213390` | att1 in_progress |
| R13 | `0bbaadef` | `52374734744` | att1 **success** |
| R14 | `d603dc4c` | `52374919092` | att1 in_progress |
| R15 | `b2f82c27` | `52375458361` | att1 in_progress |
| R16 | `593f4c53` | `52375665550` | att1 in_progress |
| R17 | `b6ae0b73` | `52376203520` | att1 in_progress |
| R18 | `e0d12ec1` | `52376403994` | att1 in_progress |

- B19 success **12 轮**（R1–R6、R8–R9、R7-att2、R10、R11、R13）；in_progress 6（R12、R14–R18）；B19 继续（R19+ 陆续落）；**B19 clean 未证**。

## 3. B18 CI 核对（35 success）

- **success 35 轮（R5–R39）**：R35–R39 均 completed/success（`52363406248`、`52363767312`、`52364215680`、`52364664003`、`52365089373`）；R24 att2、R27 att2 success；R5–R34 见 task-177/178。
- **failure 保留**：R1–R4 Format failure；R24/R27 att1 failure（att2 success）；R40 docs-only `[skip ci]`。
- **B18 clean 0/40 不变**；B18 40/40 收口 `4e70c0ec`；B18 非 B17/B9。

## 4. 残余

1. **B19-R7 att2 已 success（4/4）**；att1 failure 保留。
2. B19 R12/R14–R18 in_progress（04:22 快照）；B19 继续；B19 clean 未证；不预判。
3. 未占锁/未跑门/未动 B19 WIP；无付费（公开仓标准 runner）。
4. R7 att1 failure 保留；R1–R4 Format failure 保留；B18 35 success 已核对。
5. 不代签/不称 clean/不关 Gate；IR-83 OPEN；GL-07 F1；GL-04a/GL-04c 未完成；Gate-L NOT_PASSED；1.0 未完成；D398 待用户。

## 5. 证据

本报告 + `verify-task-180-b19-ci-rerun-2026-12-29.json`；归档 `Man大文件\task-180-b19-ci-rerun-2026-12-29\`（R7 att1 linux-full 日志、快照、SHA256SUMS）。
