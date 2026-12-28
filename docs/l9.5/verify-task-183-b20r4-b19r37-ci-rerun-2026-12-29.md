# task-183：D450 免费 att2 rerun — **B19-R37 att1 旧 manc audit flake → att2 SUCCESS 4/4**（B19 CI 最终 39 success / 0 failure / R40 skip）；**B20-R4 att1 DAP 时序 flake（2 测试；dap.rs:192）→ att2 in_progress**；B20 R6–R12 回填

> 角色：verify-release（task-183；D450 授权；公开仓标准 runner 免费；未占锁；未动 B20 WIP）。**不代签/不称 clean/不关 Gate；无付费。**
> **结论**：①**B19-R37 `d0b3553e` run `52386799855`**：att1 linux-full `162041000171` step 10 `cargo test --workspace`：旧 manc audit `struct_pointer_reads_and_writes_the_same_memory ... FAILED`，`panicked at crates/manc/tests/audit.rs:837:5`（35 passed/1 failed；其他 3 job success；同 B18-R27/B15 族）；**`rerun-failed-jobs` → HTTP 201 → att2 completed/success 4/4**（linux-full `162082326841` success；ubuntu/arm/windows success）→ **B19 CI 最终 39 success / 0 failure / R40 skip**（R7/R37 att2；att1 failures 保留）；**B19 clean 0/40 不追溯**。②**B20-R4 `f93357a7` run `52393967220`**：att1 windows-latest `162065315464` step 10 Tests：`dap_pause_during_next_over_long_call_then_step_out_then_continue`、`dap_pause_during_next_over_long_call_then_continue` 均 `panicked at crates/lanc/tests/dap.rs:192:17`；`test result: FAILED. 105 passed; 2 failed`（70.39s；其他 3 job success；已知 DAP 时序 flake 族）；**rerun → HTTP 201 → att2 in_progress（windows-latest `162082319164`；ubuntu/arm/linux-full success）**；att1 failure 保留。③**B20 CI（06:49 快照，HEAD `6f5e4eb0`，B20 20/40）**：success R1–R3、R5–R10（9 轮）；R4 att2 in_progress；**R11–R20 in_progress**；B20 继续。

## 1. rerun 记录

| 项 | B19-R37 | B20-R4 |
|---|---|---|
| commit / run | `d0b3553e` / **`52386799855`** | `f93357a7` / **`52393967220`** |
| att1 | linux-full `162041000171` failure；`struct_pointer_reads_and_writes_the_same_memory` FAILED；`audit.rs:837:5`；35 passed/1 failed；其他 3 job success | windows-latest `162065315464` failure；2 个 DAP pause 测试 FAILED；`dap.rs:192:17`；105 passed/2 failed（70.39s）；其他 3 job success |
| 归因 | 旧 manc audit flake（同 B18-R27/B15 族） | 已知 DAP pause 时序 flake（类似 B9-R13/B13-R10） |
| rerun | HTTP **201** | HTTP **201** |
| att2 | **completed/success 4/4**（linux-full `162082326841` success；ubuntu/arm/windows success） | **in_progress**：windows `162082319164` in_progress；ubuntu/arm/linux-full success |
| 结论 | **att2 success — B19 CI green**（att1 保留） | **att2 待终态**（att1 保留） |

## 2. B19 CI 最终（回填）

- **39 success（R1–R39）**：R7 att2、R37 att2 success；R38/R39 confirmed success；**R40 docs-only `[skip ci]`**；att1 failures（R7、R37）保留。
- **B19 clean 0/40 不变**（全量门未跑；不追溯）；B19 收口 `910f778f`。

## 3. B20 CI 快照（06:49；HEAD `6f5e4eb0`，B20 20/40）

| 轮 | 状态 |
|---|---|
| R1–R3 | att1 success（R1 `039c00b9`） |
| R4 | att1 failure（DAP flake）→ **att2 in_progress** |
| R5 `dfa11568` | success |
| R6 `212d661f` `52394771065` | success |
| R7 `bbebd964` | success |
| R8 `f12f84ac` | success |
| R9 `e370e29b`、R10 `cf35839d` | att1 **success** |
| R11 `3916b434`、R12 | att1 in_progress |
| R13–R20 | in_progress / 陆续 |

- B20 success 9 轮（R1–R3、R5–R10）；R4 att2 in_progress；R11–R20 in_progress；B20 继续（20/40）；**B20 clean 未证**。

## 4. 残余

1. **B20-R4 att2 windows-latest in_progress**（06:49 快照；已 18.5min）；终态需再查询回填。
2. B20 R11–R20 in_progress；B20 继续（20/40）；B20 clean 未证；不预判。
3. **B19 CI 最终 39 success / 0 failure / R40 skip**（att1 保留）；**B19 clean 0/40 不追溯**。
4. 未占锁/未跑门/未动 B20 WIP；无付费（公开仓标准 runner）。
5. 不代签/不称 clean/不关 Gate；IR-83 OPEN；GL-07 F1；GL-04a/GL-04c 未完成；Gate-L NOT_PASSED；1.0 未完成；D398 待用户。

## 5. 证据

本报告 + `verify-task-183-b20r4-b19r37-ci-rerun-2026-12-29.json`；归档 `Man大文件\task-183-b20r4-b19r37-ci-rerun-2026-12-29\`（B20-R4 windows att1、B19-R37 linux-full att1 日志、快照、SHA256SUMS）。
