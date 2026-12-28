# task-177：D438 免费 att2 rerun — **R24 att2 success**（att1 LLVM 下载 infra exit 56 保留）；**R27 att2 in_progress（att1 Windows audit flake 保留）**；B18 R23–R33 CI 回填

> 角色：verify-release（task-177；D438 授权；公开仓标准 runner 免费；无付费；未占锁；不抢 B18 门）。**不代签/不称 clean/不关 Gate；B18 非 B17/B9。**
> **结论**：①**R24 `ed2d59f7` run `52356026689`**：att1 linux-full `161935578409` step 6「LLVM 23.1.7 (host tools)」failure（`curl: (56) Recv failure: Connection reset by peer` → exit 56；其他 3 job success）；**按 D438 `rerun-failed-jobs` → HTTP 201 → att2 completed/success（4/4；linux-full `161958783887` success）**；att1 failure 保留。②**R27 `3be287a5` run `52358578242`**：att1 windows-latest `161944341684` step 10 Tests failure — `struct_pointer_reads_and_writes_the_same_memory ... FAILED; panicked at crates\manc\tests\audit.rs:837:5`（35 passed/1 failed；旧 Windows audit flake 族；非 lanc 探针/本轮代码）；**rerun → HTTP 201 → att2 in_progress at 03:10 snapshot（windows job `161958819266` in_progress；ubuntu/arm/linux-full success）**；**待终态回填**；att1 failure 保留。
> **B18 CI 回填（03:10 快照）**：**success** R23 `52355612759`、R25 `52356486064`、R26、R28、R29、R30、R31、**R24-att2**（+ 之前 R5–R22）；**in_progress** R32 `1359cc04` run `52362011976`、R33 `97e58134` run `52362658436`；**R27 att2 in_progress**；R1–R4 Format failure 保留；B18 CI 未全绿 → **不称 clean**。

## 1. 授权与执行

- Lead D438 授权：对 R24、R27 两项 CI failure 做**免费 att2 rerun**（公开仓标准 runner；只 rerun failed jobs；保留 att1 failure；不重跑旧 SHA 旧结论；不付费）。
- 执行：`POST /repos/H-ATK/Man-code/actions/runs/{id}/rerun-failed-jobs`（`X-GitHub-Api-Version: 2022-11-28`）→ **R24 HTTP 201**、**R27 HTTP 201**；att2 均于 `2026-12-28T18:54:35Z` 开始。

## 2. 两项 rerun 记录

| 项 | R24 | R27 |
|---|---|---|
| commit | `ed2d59f7` | `3be287a5` |
| run | **`52356026689`** | **`52358578242`** |
| att1 | completed/**failure**；linux-full `161935578409` step 6「LLVM 23.1.7 (host tools)」：`curl: (56) Recv failure: Connection reset by peer` → exit 56；其他 3 job success | completed/**failure**；windows-latest `161944341684` step 10 Tests：`struct_pointer_reads_and_writes_the_same_memory ... FAILED`；`panicked at crates\manc\tests\audit.rs:837:5`；35 passed/1 failed；其他 3 job success |
| 归因 | **infra（网络下载）**；非代码 | **旧 Windows audit flake 族**；非 lanc 探针/非本轮代码 |
| rerun | HTTP **201** | HTTP **201** |
| att2 | **completed/success（4/4）**；linux-full `161958783887` success；其余 3 job success | **in_progress（03:10 快照）**；windows `161958819266` in_progress；ubuntu/arm/linux-full success |
| 结论 | **att2 success — CI green**（att1 failure 保留） | **att2 待终态**；att1 failure 保留 |

## 3. B18 R23–R33 CI 回填（03:10 快照；HEAD `4bafceee`）

| 轮 | commit | run | 状态（att） |
|---|---|---|---|
| R23 | `8fd10db3` | `52355612759` | completed/success att1 |
| R24 | `ed2d59f7` | `52356026689` | att1 failure（infra）→ **att2 success** |
| R25 | `41b5437e` | `52356486064` | completed/success att1 |
| R26 | `66204297` | `52358202569` | completed/success att1 |
| R27 | `3be287a5` | `52358578242` | att1 failure（Windows audit flake）→ **att2 in_progress** |
| R28 | `e1ab7737` | `52358977198` | completed/success att1 |
| R29 | `5e14e0cc` | `52359375631` | completed/success att1 |
| R30 | `ee24a86d` | `52361293933` | completed/success att1 |
| R31 | `caf7345d` | `52361639867` | completed/success att1 |
| R32 | `1359cc04` | `52362011976` | in_progress att1 |
| R33 | `97e58134` | `52362658436` | in_progress att1 |

- 之前：R5–R23 success（R1–R4 failure=Format 保留）；R24/R27 见上；R34+ 陆续 in_progress/queued（B18 快照 39/40）。
- **B18 CI 未全绿（R27 att2、R32/R33 等未落）→ 不称 clean**；B18 clean 未证；不预判。

## 4. 残余

1. **R27 att2 windows job 仍 in_progress**（03:10 快照）；终态需再查询回填（本报告如无更新即尚未落）。
2. R32/R33 in_progress；B18 继续 R40；B18 clean 未证；不关 Gate/不代签。
3. R1–R4 Format failure、R24/R27 att1 failure 保留；R24 att2 success。
4. 未占锁/未跑门/未动 B18 WIP；无付费；公开仓标准 runner。
5. B18 非 B17/B9；IR-83 OPEN；GL-07 F1；GL-04a/GL-04c 未完成；Gate-L NOT_PASSED；1.0 未完成；D398 待用户。

## 5. 证据

本报告 + `verify-task-177-b18-ci-rerun-2026-12-29.json`；归档 `Man大文件\task-177-b18-ci-rerun-2026-12-29\`（R24/R27 att1 job 日志、快照、SHA256SUMS）。
