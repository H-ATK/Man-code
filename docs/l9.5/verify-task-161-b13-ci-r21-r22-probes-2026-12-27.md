# task-161：B13 CI 回填复核（R18/R19/R21/R22/R23+）+ R21/R22 代表探针抽验 — **R18/R19/R21/R22 att1 success；R23–R26 in_progress；12/12 探针；不称 clean**

> 角色：verify-release（task-161；夜间续；D401/D402）。**无全量门 → 不称 clean；B13 非 B9；不关 Gate/不代签/不称安全；无付费；未改主线源。**
> **结论**：**R18 `52127478613`、R19 `52127895966`、R21 `52128436639`、R22 `52128850795` 均 att1 completed/success**（回填确认）；**R23 `52129239911`、R24 `52129661031`、R25 `52130014430`、R26 `52130358843` 快照 att1 in_progress**；R27+ CI 待查；R11/R20 docs-only；**R9 att1 failure = P-18 偶发候选（保留 att1；att2 success；不写“已确认 flaky”）**。**R21（b13r16）6/6、R22（b13r17）6/6 代表探针全符**（R9 二进制 `aadcc605…`；R9→HEAD 非测试源码 diff 空）；task-159 记录以本文件补充（不改旧结论）。

## 1. CI 快照（23:33；23:19–23:33 多次查询）

| 轮 | commit | run | att | 状态 |
|---|---|---|---|---|
| R18 | `174e8985` | `52127478613` | 1 | **success**（此前 in_progress → 已落） |
| R19 | `ad4cdc2f` | `52127895966` | 1 | **success**（此前 in_progress → 已落） |
| R21 | `13248261` | `52128436639` | 1 | **success**（23:29 完成） |
| R22 | `0b259a27` | `52128850795` | 1 | **success**（23:31 完成） |
| R23 | `10251c33` | `52129239911` | 1 | in_progress（快照） |
| R24 | `3eaf3014` | `52129661031` | 1 | in_progress（快照） |
| R25 | `a5b76d5a` | `52130014430` | 1 | in_progress（快照） |
| R26 | `611a4daf` | `52130358843` | 1 | in_progress（快照） |
| R20 | `7213861a` | — | — | docs-only 半程审计 |
| R11 | `252540f8` | — | — | docs-only |

- R9 `5cb876a2` run `52124207761`：**att1 failure（P-18 偶发候选；保留）→ att2 success**；**不写“已确认 flaky/偶发确认”**；不称 clean。
- 快照：B13 **27/40**（R27 已落；HEAD `cfd1cb62`；R23–R26 之后新轮 CI 未查）；B10 28/B11 6/B12 1 停；B9 clean 36/40 不变；**B13 非 B9**。

## 2. R21 / R22 代表探针（R9 二进制 `aadcc60594f1b8fa`；`--run` 退出值）

- **源码**：`git diff --name-only 5cb876a2 HEAD -- crates/ ':!crates/lanc/tests'` = **空**（R9 后 tests-only）→ R9 二进制对 R21/R22 代码有效。
- **R21（b13r16；批 25 数值运算）**：N1=140、N2=34、N3=29、N4=70、N5=3、N6=1 → **6/6 匹配**。
- **R22（b13r17；批 26 &str 比较/切片/format）**：P1=5、P2 stdout `ell` exit 0、P3=1、P4=4、P5=2、P6=1 → **6/6 匹配**。
- **合计 12/12**；未做 R23+ 探针（本轮仅 CI 跟踪；R23–R26 CI 未落）。

## 3. 残余 / 边界

1. R23–R26 CI 快照 in_progress（run 已列）；**R27+ CI 未确认**（B13 27/40→28/40；HEAD 变动中）；R23+ 探针未抽验。
2. R9 att1 = P-18 偶发候选（非确认 flaky）；att1 保留；att2 success；**不称 clean**（无全量门）。
3. 探针在 R9 累计二进制（源码未变）；R-12 11/11 沿用 task-159（同二进制）；未重跑 miscompile/borrow。
4. B13 非 B9；不称安全；GL-04a/GL-04c 未完成；IR-83 OPEN；GL-07 CLOSED（F1；GL-05/06 0/2）；Gate-L NOT_PASSED；1.0 未完成；无付费。

## 4. 证据

本报告 + `verify-task-161-b13-ci-r21-r22-probes-2026-12-27.json`；归档 `Man大文件\task-161-b13-ci-r21-r22-probes-2026-12-27\`（`t161-probes.txt`、CI 快照、SHA256SUMS）。关联：`verify-task-159-b13-r9-r20-batch-2026-12-27.*`；`verify-task-156-*`；`mainline-40-rounds-2026-12-27-b13.md`。
