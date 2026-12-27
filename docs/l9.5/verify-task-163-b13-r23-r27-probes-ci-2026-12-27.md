# task-163（阶段 1）：R23–R27 代表探针 **30/30** + CI 回填（R23/R24/R25 success；R26–R29 in_progress；B13 30/40）— R28–R40 最终批待 B13 40/40

> 角色：verify-release（task-163；夜间续；D404）。**无全量门 → 不称 clean；B13 非 B9；不关 Gate/不代签/不称安全；无付费；R9 att1 P-18 仅候选（att1 保留）。**
> **阶段 1 结论**：**R23–R27 代表探针 30/30 全符**（R9 二进制 `aadcc605…`；`git diff 5cb876a2..HEAD -- crates/ ':!crates/lanc/tests'` 空 → R9 后 tests-only）；CI：**R23 `52129239911`、R24 `52129661031`、R25 `52130014430` att1 success**；**R26 `52130358843`、R27 `52130739845`、R28 `52131163281`、R29 `52131558200` att1 in_progress**（23:43 快照）；R30 `39e05846` 已落、CI 待查；**B13 30/40**（R30 后）。**R28–R40 最终批 verify 待 B13 40/40 后做**（全量门/clean 由主线/Lead 另判；不预判）。

## 1. R23–R27 探针（6/轮；`--run` 退出值/ stdout）

| 轮（探针目录） | 结果 |
|---|---|
| R23（b13r18） | Q1=14、Q2=1、Q3=123、Q4 rc0 stdout `1`、Q5 rc0 stdout `2`、Q6=5 → 6/6 |
| R24（b13r19） | R1=5、R2=6、R3=5、R4=2、R5=1、R6=3 → 6/6 |
| R25（b13r20） | S1=120、S2=55、S3=1、S4=20、S5=34、S6=63 → 6/6 |
| R26（b13r21） | T1=60、T2=11、T3=60、T4=95、T5=27、T6=65 → 6/6 |
| R27（b13r22） | U1=5、U2=4、U3=6、U4=43、U5=10、U6=25 → 6/6 |
| **合计** | **30/30 匹配** |

- 二进制：`target/debug/lanc.exe` sha `aadcc60594f1b8fa`（R9 构建；源码 R9→当前 HEAD 除 tests 外无 diff）。R-12 11/11 沿用 task-159（同二进制）。

## 2. CI 快照（23:43；实际查询）

- **success**：R23 `10251c33` `52129239911` att1；R24 `3eaf3014` `52129661031` att1；R25 `a5b76d5a` `52130014430` att1。
- **in_progress**：R26 `611a4daf` `52130358843`；R27 `cfd1cb62` `52130739845`；R28 `8ccec292` `52131163281`；R29 `90ec61fb` `52131558200`（均 att1）。
- R30 `39e05846` 已落（B13 30/40）；CI 待查/未确认；R9 att1 P-18 偶发候选保留（非确认 flaky）；R11/R20 docs-only。
- B13 30/40；B10 28/B11 6/B12 1 停；B9 clean 36/40 不变；**B13 非 B9**。

## 3. 残余（阶段 1）

1. **R26–R29 CI in_progress**；R30+ CI 待查；**R28–R40 最终批 verify 未做**（待 B13 40/40；本轮先交阶段 1：R23–R27）。
2. R23–R27 探针在 R9 累计二进制（源码 R9 后 tests-only）；R-12 沿用 task-159。
3. 无全量门 → **不称 clean**；B13 非 B9；不称安全；GL-04a/GL-04c 未完成；IR-83 OPEN；GL-07 CLOSED（F1；GL-05/06 0/2）；Gate-L NOT_PASSED；1.0 未完成；无付费。

## 4. 证据

本报告 + `verify-task-163-b13-r23-r27-probes-ci-2026-12-27.json`；归档 `Man大文件\task-163-b13-r23-r27-probes-2026-12-27\`（t163-probes.txt、CI 快照、SHA256SUMS）。关联：`verify-task-161-*`、`verify-task-159-*`。
