# task-149：A59–A66 / B10 R25–R28、B11 R1–R6、B12 R1、B13 R1–R7 批次核验（独立重建探针；不称 clean）

> 角色：verify-release（task-149；independent task-145 后；Lead D391/D394）。**无全量门 → 不谈 clean；不关 Gate/不代签/不称安全；B13 非 B9；IR-83 OPEN；GL-04c 仅设计；GL-07 CLOSED（F1）；Gate-L NOT_PASSED；1.0 未完成；无付费**。
> **结论（verify PASS，限定）**：任务范围内的 **A60/A61/A62–A64/A65/A66 代表探针在 R6 当前二进制（`d3a04de8…`=R6 doc 构建 sha）上 42/42 全符**；**R-12 11/11**；**B10 R25–R28（4）+ B11 R1–R6（6）+ B12 R1（1）+ B13 R1/R2/R4（3）= 14 轮 CI success**；**B13 R5（run `52120626222`）/R6（run `52121875270`）快照 in_progress**；A59–A66 分类与 Lead D391/D394 一致（A59=GAP-25/GL-11j P1 codegen；A60/A61/A65/A66=GAP-03；A62–A64=GL-04a FP 收窄；全部非新 IR/P0；**不称安全**）；矩阵 **127 行**；测试 **1937**；borrow 179；**未跑全量门 → 不称 clean**；B13 **非 B9**（B9 clean 36/40 不变）。

## 1. 轮次 / CI（独立 API 查询；快照 22:2x）

| 批次 | 轮/commit | A | 分类（Lead D391/D394） | CI |
|---|---|---|---|---|
| B10 | R25 `0813ca2e` | **A59** | GAP-25/GL-11j P1 never-call store void（codegen；D382/task-140；非 P0/IR） | run `52108271014` success |
| B10 | R26 `603cc8f8` | — | GAP-25 批 10 Never 边界 | `52108659793` success |
| B10 | R27 `50490f00` | **A60** | GAP-03 Never 强制转换→允 | `52109900102` success |
| B10 | R28 `f2d7ec00` | **A61** | GAP-03 `&&`/`\|\|` Never；短路保留 | `52112922972` success |
| B11 | R1 `85f11386` | — | GAP-25 批 11 | `52113378674` success |
| B11 | R2 `be17b7d6` | **A62** | GL-04a 临时 drop FP 收窄 | `52114713200` success |
| B11 | R3 `5b44e3d4` | **A63** | GL-04a Box 字段 drop | `52115801464` success |
| B11 | R4 `b580d0c9` | **A64** | GL-04a Box 解引用 drop | `52116838387` success |
| B11 | R5 `7603e24f` | — | GAP-25 批 12（drop 13 形状×4 O） | `52117233111` success |
| B11 | R6 `24824720` | — | GAP-25 批 13（嵌套 Box drop） | `52117580301` success |
| B12 | R1 `2e43089e` | — | GAP-25 批 14（mem_replace/swap） | `52117938972` success |
| B13 | R1 `34efe10e` | — | GAP-25 批 15 | `52118309588` success |
| B13 | R2 `8653e167` | — | GAP-25 批 16 | `52118586908` success |
| B13 | R3 `26ddcebd`/`73a93a51` | — | GL-04c 评估（docs-only；未关闭） | docs-only |
| B13 | R4 `11062e0f` | — | GAP-25 批 17 | `52119189474` **success** |
| B13 | R5 `009ee1ce` | **A65** | GAP-03 `if`/`while` 条件 Never→Unreachable | `52120626222` **in_progress** |
| B13 | R6 `aea72f2a` | **A66** | GAP-03 元组元素 Never→期望类型 | `52121875270` **in_progress** |
| B13 | R7 `fa01b611` | — | 记录对齐/回填/D391/task-149/DAP 说明（docs-only） | docs-only |

- **14 产品轮 CI success**；R5/R6 快照 in_progress（待回填；不写成功）；R3/R7 docs-only；**无产品轮 failure**；`241cd7dd` failure 属非主线 docs 提交（DAP 3 tests；**task-148** 单列；不影响 B13/B9）。
- 矩阵 127 行；A59–A66 全 **FIXED**（A59 B10-R25 / A60 B10-R27 / A61 B10-R28 / A62 B11-R2 / A63 B11-R3 / A64 B11-R4 / A65 B13-R5 / A66 B13-R6）；测试 1937；borrow 179；miscompile 30/30（R6 doc）。

## 2. 独立探针（当前 R6 二进制；`target/debug/lanc.exe` sha `d3a04de817b44695`；mtime 22:11:37；与 R6 doc 构建 sha 一致）

| 项 | 探针（`docs/l9.5/p36-rust-diff-probes/`） | 结果 |
|---|---|---|
| **A65**（b13r4） | N1/N2 `--check` allow；R1=5、R2=6、R3=7 | **5/5 符** |
| **A66**（b13r5） | N7/N11/T1/T2/T3 `--check` allow；R4=2 | **6/6 符** |
| **A60**（b10r27） | T1=5、T2=7、T3=5 | **3/3 符** |
| **A61**（b10r28） | X1=1、X2=2、X3/X4 allow | **4/4 符** |
| **A62**（b11r2） | T1=1、T2=2、T3=3、T4=0；R1/R2 reject E-DROP-REF | **6/6 符** |
| **A63**（b11r3） | Q5=2、S1=3、S2=4、S3=5、S6=5；S4/S5 reject E-USE-AFTER-MOVE；Q2 allow run=0 | **9/9 符**（Q2 probe 在 b11r3） |
| **A64**（b11r4） | D1=1、D2=2、D3=4；D4/D5 reject E-DROP-REF；D6 reject E-USE-AFTER-MOVE | **6/6 符** |
| **R-12** | `scripts/verify-r12-ir42-repro.ps1 -Lanc <R6> -Label b13r6` | **correct=11/11；mismatch=0；fp=0；fn=0**（binary sha `d3a04de8…`） |
| **A59** | 无专用 probe 目录 | 以 R25 文档 + CI `52108271014` success + R6 累计状态（miscompile 30/30；无 load/store void 回归）核；未隔离重跑 |

- 合计 **42/42 代表探针匹配**；`--run` 返回码=期望运行值；拒例均命中预期诊断码。
- 独立重建说明：本轮直接使用当前 R6 构建二进制（sha 与 R6 文档 `D3A04DE817B44695` 一致；sha 校验通过）；未另建 per-round pre-fix 二进制（各轮 before→after 据轮报告+CI）。

## 3. 残余 / 边界

1. **B13 R5/R6 CI 快照 in_progress**（run `52120626222`/`52121875270`）；待 Lead/回填确认；R3/R7 docs-only。
2. **累计二进制验证**：探针在 R6 上验证 A60–A66 当前成立；未逐轮重建 pre-fix 对比（before/after 来自轮报告+CI）；A59 无专用探针（文档+CI+累计状态）。
3. `miscompile_probes 30/30`、`borrow 179` 未本地重跑（R6 文档记录 + CI）；R-12 重跑 11/11；全量门未跑 → **不称 clean**（clean 判定 Lead/门）。
4. 不称安全（A57 之外这些是 FP 收窄/对齐/Never 语义；IR-83 OPEN；GL-04c 仅设计；GAP-03/07/25 仍 OPEN）；不关 Gate；不代签；不预判 v57。
5. B13 非 B9（B9 clean 36/40 不变）；GL-07 CLOSED（F1）；Gate-L NOT_PASSED；1.0 未完成；无付费。
6. DAP failure `241cd7dd` run `52107148295` 属非主线 docs 提交（task-148 单独 triage/重跑）；不与 B13/B9 clean 混。

## 4. 证据

- 本报告 + `verify-task-149-batch-a59-a66-2026-12-27.json`；探针输出 `C:\tmp\t149-probes.txt`、`t149-probes-b11.txt`、R-12 `C:\tmp\t149-r12.json`。
- 归档 `Man大文件\task-149-batch-a59-a66-2026-12-27\`（探针输出、r12 json、CI 快照、SHA256SUMS）。
- 关联：`p36-rust-diff-matrix-2026-12-27.{md,json}`；`b10-r25..r28`/`b11-r2..r6`/`b12-r1`/`b13-r5..r6` 轮报告；`mainline-40-rounds-2026-12-27-b13.md`；`verify-task-148-dap-failure-triage-2026-12-27.*`（单独）。
