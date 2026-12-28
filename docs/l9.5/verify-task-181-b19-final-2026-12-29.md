# task-181：B19 终稿批次核验 — **全 39 目录探针 351/351**；**CI R30–R34 新 success → 34 success / 5 in_progress（R35–R39）**；R7 att2 success（att1 保留）；计数 2148/222/351/矩阵 129（r276/批 205）；**B19 clean 0/40 不追溯；不称 clean；不关 Gate；B20 未触碰**

> 角色：verify-release（task-181；B19 收口后空窗；未占锁；未动 B20；无付费）。**B19 非 B18/B17/B9；不代签/不称 clean/不关 Gate；D398 待用户。**
> **结论**：①**B19 全 39 目录探针 351/351 全符**（`b19r1`–`b19r39` ×9；README 表期望自动解析；212.8s；mismatch=0；二进制 `A663570B97F1AF14`；`4e70c0ec..910f778f` 与 `910f778f..HEAD` 除 `crates/lanc/tests` 外源码 diff 空 → B19 tests/docs-only、B17 二进制有效）。②**CI（05:35–05:36 快照）**：**R30 `52384351115`、R31 `52384544930`、R32 `52384744293`、R33 `52385381599`、R34 `52385584042` att1 success**；**R35–R39 in_progress**；**R7 att2 completed/success（att1 `manc` e2e flake 保留）**；R40 docs-only → **B19 34 success / 5 in_progress（R35–R39）**；**CI 未全绿 → 不称 clean**。③计数/记录：**tests 2148；miscompile 222；探针 39 目录/351；矩阵行 129（summary 276/r238–r276；MD 205/批 167–205）；R40 全量 222 passed/0 failed/706.63s（记录；未重跑）；borrow 179；R-12 11/11；BI sha `58cd568f…`**。④**B19 clean 0/40 不追溯；不称 clean；不关 Gate；B20 未触碰；无付费**。

## 1. 探针（全量独立重跑）

- **351/351**：39 目录 × 9 形；`--run` 退出值 vs README 表；**mismatch=0，bad=0**；212.8s；记录 `C:\tmp\t181-b19-probes.txt`。
- 二进制：`target\debug\lanc.exe` sha **`A663570B97F1AF14`**（00:04:21；B17 终稿构建）；B18→B19 及 B19→HEAD 除 `crates/lanc/tests` 外源码 diff 空 → B19 39 批均 tests/docs-only（新 `b19_r1..b19_r39` 39 个 `#[test]`）。

## 2. CI 回填（05:35 快照；HEAD `ed8db801`）

| 轮 | commit | run | 状态 |
|---|---|---|---|
| R30 | `f9b4fa2e` | `52384351115` | att1 **success** |
| R31 | `1f2912df` | `52384544930` | att1 **success** |
| R32 | `da383725` | `52384744293` | att1 **success** |
| R33 | `0b38847e` | `52385381599` | att1 **success** |
| R34 | `079238a7` | `52385584042` | att1 **success**（05:36 复查） |
| R35 | `e5b22b53` | `52386001948` | att1 in_progress |
| R36 | `855cb944` | `52386615643` | att1 in_progress |
| R37 | `d0b3553e` | `52386799855` | att1 in_progress |
| R38 | `668d3e33` | `52387141250` | att1 in_progress |
| R39 | `6baeff11` | `52387330571` | att1 in_progress |
| R40 | `910f778f` | — | docs-only `[skip ci]` |

- **B19 = 34 success / 5 in_progress**（R1–R6、R8–R9、R7-att2、R10–R34）；**R7 att1 failure 保留**（att2 success）；**B19 CI 未全绿 → 不称 clean**。

## 3. 计数 / 终稿记录核对

| 项 | 核对结果 |
|---|---|
| tests | manifest **2148**；evidence gate_expected **2148**（tests 2152/ignored 6/cargo_passed 2146） |
| miscompile | manifest **222**；evidence `lanc/miscompile_probes=222`；终稿 222/222；**R40 全量 222 passed/0 failed/706.63s**（记录；未重跑） |
| 探针 | **39 目录 / 351 `.man`**（b19r1–b19r39；+README）；**351/351 独立重跑匹配** |
| 矩阵 | **行 129 不变**；summary 数字键 202→**276**（r238–r276）；MD 批 149→**205**（批 167–205）；最新 **r276 / 批 205** |
| borrow | **179**（evidence `lanc/borrow_soundness=179`） |
| R-12 | **11/11**（同二进制 `A663570B` task-175 重跑通过；不变） |
| BI sha | **`58cd568f…`** 未变（task-175 contract-bi PASS） |
| 终稿 | `docs/l9.5/b19-final-2026-12-29.md`；B19 40/40 closed `910f778f`；B20 已启动（未触碰） |

## 4. 边界 / 残余

1. **B19 clean 0/40 不追溯**（全量门未跑：锁 busy 全期）；**不称 clean**；不关 Gate；不预判 B20。
2. **R35–R39 CI in_progress**（05:36 快照；R34 已 success）；**R7 att1 failure 保留**（att2 success）；R40 docs-only。
3. **R40 全量 222 passed 未重跑**（采用终稿记录）；cargo 全套未重跑；探针/计数独立核验（351/351；evidence/manifest）。
4. 探针用 B17 终稿二进制（B19 tests/docs-only；源码 diff excl tests 空）。
5. **B20 未触碰**（未占锁、未跑 cargo/门、未改 B20 WIP）；无付费；B19 非 B18/B17/B9；IR-83 OPEN；GL-07 F1；GL-04a/GL-04c 未完成；Gate-L NOT_PASSED；1.0 未完成；D398 待用户。

## 5. 证据

本报告 + `verify-task-181-b19-final-2026-12-29.json`；归档 `Man大文件\task-181-b19-final-2026-12-29\`（`t181-b19-probes.txt`、CI 快照、SHA256SUMS）。关联：`b19-final-2026-12-29.md`、`mainline-40-rounds-2026-12-29-b19.md`、`verify-task-180-b19-ci-rerun-2026-12-29.*`。
