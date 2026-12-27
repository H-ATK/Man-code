# B13 records 对齐（task-151；D408/O5；终稿 `5697b1ba`；2026-12-28；docs-only；**B13 0 clean；非 B9**）

> 角色：并行 AI-1 `docs-delivery`（**task-151**；D408/O5 重新 in_progress；docs-only；`[skip ci]`；无付费；不抢门；不改代码/CI/门；不发布）。**范围**：`docs/l9.5/evidence-counts.json` commit/generated_at 对齐终稿；manifest `evidence_counts` 字段同步；CI 回填快照；A61–A68/D391–D407 记录链/终稿核对；**不改 mainline-40 台账/矩阵/代码**（主线所有；见 §5）。**不写 clean/不预判/不伪造未落成功**。
> **状态快照（2026-12-28 00:1x）**：**B13 40/40 完成/自停（终稿 `5697b1ba`；非 B9；B14 不自动开）**；**B13 clean 0/40**（全量门未跑；不称 clean）；B10 28/40、B11 6/40、B12 1/40 保留停；**B9 40/40 收口、clean 36/40（D355）不变**；**GL-07 CLOSED（F1；1/3；GL-05/06 0/2）**；**Gate-L NOT_PASSED；1.0 未完成**；IR-83 OPEN；D398 待用户；无付费；不发布。

## 1. `evidence-counts.json` 对齐（O5）

**之前**：`commit = 62b64c5a…`（B13-R35）；`generated_at = 2026-12-28T00:01:05+08:00`；`totals = 1967 / 6 / 1961 / 1963`（tests/ignored/cargo_passed/gate_expected；R36 1963）；bins 129。
**之后**（task-151；本次最小字段对齐；**未跑 cargo/未 -Update**——task-166 终稿门进行中、不抢门）：
- `commit` → **`5697b1bae5592324c84dda561c19632f549133d2c842019b35612666df89d41f`**（B13-R40 终稿 `5697b1ba`；非 docs HEAD `2cd2b563`）；
- `generated_at` → **`2026-12-28T00:12:40+08:00`**；
- `totals` **未变**：tests **1967** / ignored **6** / cargo_passed **1961** / gate_expected **1963** / explicit_ignored_reruns 2（= evidence **129/1967/6/1961/1963**；bins **129** 未变）；
- **`evidence-counts.ps1 -CheckOnly`**：`bins=129 实际 tests=1967 ignored=6 cargo-passed=1961 门预期=1963（+2 显式 ignored 重跑）；已核对声明 31 处 → EVIDENCE COUNTS OK`（exit 0）。
- `status/manifest.json` 的 `evidence_counts` 字段同步为：`commit 5697b1ba…（B13-R40 终稿对齐；generated_at 00:12:40+08:00；totals 1967/6/1961/1963（129 bins）；声明 31 处 OK）`（manifest tests 已是 1963；体量 27,605B ≤30KB；JSON 有效）。
- **说明**：bins 未重算（未跑 cargo）；R37–R40/task-165 计数与 R36 终稿一致（tests 1963；bins 129 不变）；**下次 `-Update` 会按当时 HEAD 重写 commit**（脚本行为），本次按 D408/O5 对齐终稿 `5697b1ba`。**不称 clean**（全量门未跑）。

## 2. 终稿计数/证据（task-165 `8c4633a6` 独立审计；D408）

| 项 | 终稿值 |
|---|---|
| B13 | **40/40 完成/自停**（终稿 `5697b1ba`；R1–R40；非 B9/B10/B11/B12） |
| tests | **1932→1963**（+31） |
| miscompile | **25→56**（+31） |
| 探针 | **31 目录**（b13r1–b13r31） |
| 矩阵 | **129 行**（CLOSED 92 / FIXED 27 / FP 2 / FP-STRUCT 1 / N/A 2 / GAP-03 2 / FN-DIFF 3；**UNVERIFIED 0**） |
| borrow | **179** 不变 |
| R-12 | **11/11**；sha `AADCC60594F1B8FA`；binary sha `AADCC60594F1B8FA`（R9 起沿用；R9→HEAD 非测试源码 diff 空） |
| FIXED | **A65–A68 FIXED**；C12 **CLOSED**（UNVERIFIED 0） |
| evidence | **129 / 1967 / 6 / 1961 / 1963** |
| clean | **B13 clean 0/40**（全量门未跑；**不称 clean**；D407：task-166 终稿 head 全量门**仅一次/仅终稿门证据**，不追溯 B13 40/40 clean） |
| 自审边界 | R37–R40 = docs-only 主线自审/终稿；**非 verify、非 independent、非全量门、非 clean 判定**；task-165 为最终只读审计（不代签/不替代 Lead 验收） |
| 独立复测 | task-163 final `a42244a1`：R28–R36 54/54（+R23–R27 30/30 = **84/84**）；task-165：独立重跑 R28–R36 54/54 + task-164 R21–R27 42/42 = **84/84** 吻合；**0 正向过度声明**；无新 FN/P0/IR |

## 3. CI 回填快照（据 task-165 `8c4633a6`/D408；**本线未查 CI API、未触发 CI**；未落成功不写成功）

| 轮 | run | 状态（快照） |
|---|---|---|
| R28 | `52131163281` | **success** |
| R29 | `52131558200` | **success** |
| R30 | `52131976181` | **success** |
| R31 | `52132407869` | **success** |
| R32 | `52132831611` | **success** |
| R33 | `52133241192` | **success** |
| R34 | `52133601110` | **in_progress**（未落成功；不写 success） |
| R35 | `52133979373` | **att1 failure 保留**（Windows QEMU choco 404；tests skipped；**infra/非代码**；另 3 job success）；**att2 in_progress**（D407 免费 rerun 一次→task-166；未落成功，不写“已恢复”） |
| R36 | `52134385792` | **in_progress**（未落成功） |
| R37–R40 | — | **docs-only skip**（D363） |

- **口径**：R1–R33 中 **29 产品轮 4/4**（docs-only R3/R7/R11/R20 skip）；R34/R35/R36 **未落定**；R9 att1 P-18 仅“偶发候选/att1 保留”，att2 success；`241cd7dd`（非主线）failure 保留；**不写“B13 全绿/40/40 clean”**；**B13 clean 0/40** 保留；task-166 终稿门/R35 rerun 进行中，**不预判**。
- 待回填：R34/R35(att2)/R36 落定后由主线/Lead 回填；本记录仅快照（**不改 mainline-40 台账/矩阵**）。

## 4. A61–A68 与 D391–D407 记录链 / 终稿核对

| 项 | 轮/提交 | 内容 | 裁定/记录 | verify/终稿链 |
|---|---|---|---|---|
| A61 | B10-R28 | GAP-03：`&&`/`||` 操作数 Never→bool（短路保留） | D391（A61–A65） | task-149（A60–A66 42/42；D395）；D407 终稿 |
| A62–A64 | B11-R2–R4（`be17b7d6`/`5b44e3d4`/`b580d0c9`） | GL-04a drop 收窄（临时/Box 字段/Box 解引用 `drop(*b)`） | D391 | task-149（A60–A66；D395）；D407 终稿；R7 文档 D391/O8（task-152 补 b11r4 README/report；task-157） |
| A65 | B13-R5 `009ee1ce` | GAP-03：`if`/`while` 条件 Never→Unreachable | D391（A65；复测通过） | task-149（A60–A66）；D407 终稿 |
| A66 | B13-R6 `aea72f2a` | GAP-03：元组元素 Never→期望类型 | D394 | task-149（A66 6/6；D395）；D407 终稿 |
| A67 | B13-R8 `ff669477` | GAP-03：match 对象 Never→`_` 臂/Unreachable | D395 | task-156 `4a3288b0`（6/6；D400）；D407 终稿 |
| A68 | B13-R9 `5cb876a2` | GAP-03：`drop(dive())` Never 实参→只求值不 Drop | D396 | task-156 7/7（D400）；task-159（R9–R20；D401）；D407 终稿 |
| C12 | B13-R12 `f40470cb` | 记录更正：UNVERIFIED→CLOSED（对齐 D330） | D406（task-163 阶段1） | task-159/D401；task-163/D407；终稿 UNVERIFIED 0 |
| 终稿 | B13-R40 `5697b1ba` | B13 40/40 终稿/自停 | **D407**（终稿验收） | task-163 final `a42244a1`（54/54；84/84）；task-165 `8c4633a6`（独立 84/84；**D408**） |

- **D391→D407 链（摘）**：D391 A61–A65 裁定 → D394 A66 → D395 task-149/task-148（A59–A66/DAP）→ D396 A68 → D397 task-157 → D398 task-154 glibc 边界 → D399 task-158 → D400 task-156（A59/A67/A68）→ D401 task-159（R9–R20）→ D402 task-160 readelf → D403 task-162 → D404 task-161 → D405 task-164（R21–R27）→ D406 task-163 阶段1 → **D407 B13 终稿验收** → **D408 task-165 终稿独立审计（O5→task-151）**。
- **链完整**：A59=D382、A60=D387、A61–A65=D391、A66=D394、A67=D395、A68=D396；A65–A68 FIXED、C12 CLOSED；**非新 IR/P0**；不写成安全/通用正确性；IR-83 OPEN；**B13 非 B9**。
- 终稿文件：`docs/l9.5/b13-final-2026-12-27.md`；`verify-task-163-b13-r28-r40-final-2026-12-28.{md,json}`；`independent-review-task-165-b13-final-audit-2026-12-28.md`。

## 5. 不改主线所有物（说明）

- **未改** `docs/l9.5/mainline-40-rounds-2026-12-27-b13.md`（主线台账）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`（矩阵）、`docs/l9.5/b13-final-2026-12-27.md`（终稿）、源码/测试/CI/门；**未跑 `evidence-counts.ps1 -Update` / cargo**（task-166 终稿门进行中；不抢门）。本文件与 `evidence-counts.json`/`status/manifest.json` 的 `evidence_counts` 字段为**记录对齐**；CI 回填/台账如需更新由主线/Lead 按本快照回填（或引用本记录）。
- **未查 CI API**：§3 为 task-165/D408 快照；R34/R35(att2)/R36 尚未落定；不伪造成功、不写“已恢复/flaky 已确认”。

## 6. 残余

1. **R34/R36 in_progress；R35 att1 failure 保留/att2 in_progress**（task-166）→ 未落定；**不写 success**。
2. **B13 clean 0/40**；task-166 终稿 head `5697b1ba` 全量门仅一次（终稿门证据；不追溯/不称 40/40 clean）；**不预判**。
3. R37–R40 docs-only skip；`241cd7dd` 非主线 failure 保留；R9 att1 P-18 仅候选。
4. **B14 不自动开（等用户）**；D398 glibc 边界待用户；GL-01 未关闭；GL-10 未过；GL-04a/GL-04c 未完成；GL-07 CLOSED（F1；1/3）；GL-05/06 0/2；Gate-L NOT_PASSED；1.0 未完成；IR-83 OPEN；外部审计待。
5. `evidence-counts` commit 固定为终稿 `5697b1ba`（非 docs HEAD）；下次主线 `-Update` 将按当时 HEAD 重写（脚本行为）；bins 未重算（未跑 cargo）。
6. 不改 mainline-40 台账/矩阵/代码；本记录仅 docs 对齐。

## 7. 证据索引

- `docs/l9.5/evidence-counts.json`（本次对齐：commit 5697b1ba…；generated_at 2026-12-28T00:12:40+08:00；totals 1967/6/1961/1963；bins 129）；`status/manifest.json` 的 `evidence_counts`。
- `docs/l9.5/independent-review-task-165-b13-final-audit-2026-12-28.md`（O5；CI 快照）；`verify-task-163-b13-r28-r40-final-2026-12-28.*`；`docs/l9.5/b13-final-2026-12-27.md`。
- `设计文档/19` §5.232 D408（O5→task-151）、§5.231 D407（终稿）、§5.215 D391–D406（A61–A68 链）、D394/D395/D396/D400/D401。
- `scripts/evidence-counts.ps1`（`-CheckOnly` 通过；未 `-Update`）。
- 本文件：`docs/l9.5/b13-records-alignment-2026-12-28.md`。
