# task-178：B18 终稿批次核验 — **全 39 目录探针 351/351**；**R27 att2 SUCCESS**；R32–R34 success、R35–R39 in_progress；计数 2109/183/351/矩阵 129（r237/批 166）；**B18 clean 0/40 不追溯；不称 clean；不关 Gate；B19 未触碰**

> 角色：verify-release（task-178；B18 收口后空窗；未占锁；未动 B19；无付费）。**B18 非 B17/B9；不代签/不称 clean/不关 Gate；D398 待用户。**
> **结论**：①**B18 全 39 目录探针 351/351 全符**（`b18r1`–`b18r39` ×9；README 表期望自动解析；202.1s；mismatch=0；当前二进制 `A663570B97F1AF14`，`cfc68bc3..4e70c0ec` 除 `crates/lanc/tests` 外源码 diff 空 → B18 R1–R39 tests/docs-only、B17 二进制有效）。②**CI 回填（03:23 快照）**：**R27 att2 completed/success 4/4**（att1 Windows audit flake 保留）；**R32 `52362011976`、R33 `52362658436`、R34 `52363069932` att1 success**；**R35–R39 in_progress**；R24 att2 success；R1–R4 Format failure 保留；R40 docs-only；→ **B18 30 success / 5 in_progress（R35–R39）**。③计数/记录：**tests 2109；miscompile 183；探针 39 目录/351；矩阵行 129（summary 202/r199–r237；MD 149/批 128–166）；R40 全量 183 passed/0 failed/565.69s（记录；未重跑）；borrow 179；R-12 11/11（同二进制 task-175 重跑）；BI sha `58cd568f…` 未变**。④**B18 clean 0/40 不追溯；不称 clean；不关 Gate；B19 未触碰；无付费**。

## 1. 探针（全量独立重跑）

- **351/351**：39 目录 × 9 形；`--run` 退出值 vs README 表；**mismatch=0，bad=0**；202.1s；记录 `C:\tmp\t178-b18-probes.txt`。
- b18r6 L1 说明含内部 `|`：用右锚定正则解析（`^\|\s*(stem)\s*\|.*\|\s*(\d+)\s*\|$`）→ 350→351 全覆盖。
- 二进制：`target\debug\lanc.exe` sha **`A663570B97F1AF14`**（00:04:21；B17 终稿构建）；`git diff cfc68bc3 4e70c0ec -- crates/ ':!crates/lanc/tests'` 空 → B18 39 批均 tests/docs-only（新 `b18_r1..b18_r39` 39 个 `#[test]`）。

## 2. CI 回填（03:23 快照；HEAD `590e401b`）

| 轮 | commit | run | 状态 |
|---|---|---|---|
| R27 | `3be287a5` | `52358578242` | att1 failure（Windows audit flake）→ **att2 completed/success 4/4** |
| R32 | `1359cc04` | `52362011976` | att1 **success** |
| R33 | `97e58134` | `52362658436` | att1 **success** |
| R34 | `171a281a` | `52363069932` | att1 **success** |
| R35 | `3d92ef0e` | `52363406248` | att1 in_progress |
| R36 | `621d27d9` | `52363767312` | att1 in_progress |
| R37 | `3605124c` | `52364215680` | att1 in_progress |
| R38 | `863fef38` | `52364664003` | att1 in_progress |
| R39 | `4bafceee` | `52365089373` | att1 in_progress |
| R40 | `4e70c0ec` | — | docs-only `[skip ci]` |

- **B18 = 30 success / 5 in_progress**（R5–R26 含 R24 att2；R27 att2；R28–R34）；**R1–R4 Format failure 保留**；R24/R27 att1 failure 保留；**CI 未全绿 → 不称 clean**。

## 3. 计数 / 终稿记录核对

| 项 | 核对结果 |
|---|---|
| tests | manifest **2109**；evidence gate_expected **2109**（tests 2113/ignored 6/cargo_passed 2107） |
| miscompile | manifest **183**；evidence `lanc/miscompile_probes=183`；终稿 183/183；**R40 全量 183 passed/0 failed/565.69s**（记录；未重跑） |
| 探针 | **39 目录 / 351 `.man`**（b18r1–b18r39；+README）；**351/351 独立重跑匹配** |
| 矩阵 | **行 129 不变**；summary 数字键 163→**202**（r199–r237）；MD 批 110→**149**（批 128–166）；最新 **r237 / 批 166** |
| borrow | **179**（evidence `lanc/borrow_soundness=179`） |
| R-12 | **11/11**（task-175 同一二进制 `A663570B` 重跑通过；不变） |
| BI sha | **`58cd568f9d7941095e5550511c79bbdb0454f3003c2e8bc159e159f5a3cf5194`** 未变（task-175 contract-bi PASS） |
| 终稿 | `docs/l9.5/b18-final-2026-12-29.md`；B18 40/40 closed `4e70c0ec`；B19 已启动（未触碰） |

## 4. 边界 / 残余

1. **B18 clean 0/40 不追溯**（全量门未跑：锁 busy 全期）；**不称 clean**；不关 Gate；不预判 B19。
2. **R35–R39 CI in_progress**（03:23 快照）；R1–R4 Format failure、R24/R27 att1 failure 保留（R24/R27 att2 success）。
3. **R40 全量 183 passed 未重跑**（采用终稿记录）；cargo 全套未重跑；探针/计数独立核验（351/351；evidence/manifest/list）。
4. 探针用 B17 终稿二进制（B18 tests/docs-only；源码 diff excl tests 空）。
5. **B19 未触碰**（未占锁、未跑 cargo/门、未改 B19 WIP）；无付费；B18 非 B17/B9；IR-83 OPEN；GL-07 F1；GL-04a/GL-04c 未完成；Gate-L NOT_PASSED；1.0 未完成；D398 待用户。

## 5. 证据

本报告 + `verify-task-178-b18-final-2026-12-29.json`；归档 `Man大文件\task-178-b18-final-2026-12-29\`（`t178-b18-probes.txt`、CI 快照、SHA256SUMS）。关联：`b18-final-2026-12-29.md`、`mainline-40-rounds-2026-12-29-b18.md`、`verify-task-177-b18-ci-rerun-2026-12-29.*`。
