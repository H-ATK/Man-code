# task-159：B13 R9–R20 批次核验 — 28/28 代表探针、R-12 11/11、C12 CLOSED/UNVERIFIED 0、矩阵 129；R18/R19 CI in_progress；**不称 clean**

> 角色：verify-release（task-159）。**无全量门 → 不称 clean；B13 非 B9（B10 28/B11 6/B12 1 停）；不关 Gate/不代签/不称安全；无付费。**
> **结论（verify PASS，限定）**：R9→R20 **非测试源码 diff 为空**（仅 tests +494/−80）→ R9 二进制（sha `aadcc60594f1b8fa`）对 R10–R20 代码有效；**28/28 代表 `--run` 探针**（b13r9 S1–S4=9/9/6/8；b13r10 F1–F7=0；b13r11 E2/E3/E4=2/5/1；b13r12 G8–G11=34/56/4/2；b13r13 H1–H6=50/33/12/5/3/2；b13r14 I1/I2/I3/I4=0/10/0/8）全符；R-12 11/11；**C12=CLOSED（D330 更正对齐；非 FP/FN）；UNVERIFIED 0**；矩阵 **129 行**（CLOSED 92/FIXED 27/FP 3/OTHER 4/FN-DIFF 3）；R20 半程审计为 **docs-only 自审（非 verify；不称 clean）**；CI 快照：R9 att2、R10、R12–R17 **success（8 轮）**；**R18（`52127478613`）/R19（`52127895966`）in_progress**；R11/R20 docs-only；**R9 att1 P-18 偶发 failure 保留**。

## 1. 范围/快照

- 快照：HEAD `4a3288b0`；B13 **22/40**（R21/R22 在 task-159 范围之后；非 B9）；B10 28/40、B11 6/40、B12 1/40 停；B9 clean 36/40 不变。
- R9–R20 commits：R9 `5cb876a2`、R10 `a1219a36`、R11 `252540f8`（docs）、R12 `f40470cb`、R13 `7c38edae`、R14 `baaca54b`、R15 `884cf2f1`、R16 `9eedeb26`、R17 `168f1dce`、R18 `174e8985`、R19 `ad4cdc2f`、R20 `7213861a`（docs half audit）。
- 代码：`git diff --name-only 5cb876a2 7213861a -- crates/ ':!crates/lanc/tests'` = **空**；tests diff 2 文件 +494/−80；`target/debug/lanc.exe` sha `aadcc60594f1b8fa`（R9 构建）= R-12 sha。

## 2. 探针（代表；R9 二进制；`--run` 退出值=期望）

| 探针组 | 结果 |
|---|---|
| b13r9 | S1=9、S2=9、S3=6、S4=8 → 4/4 |
| b13r10 | F1–F7 全 rc0 → 7/7 |
| b13r11 | E2=2、E3=5、E4=1 → 3/3 |
| b13r12 | G8=34、G9=56、G10=4、G11=2 → 4/4 |
| b13r13 | H1=50、H2=33、H3=12、H4=5、H5=3、H6=2 → 6/6 |
| b13r14 | I1=0（print）、I2=10、I3=0（print）、I4=8 → 4/4 |
| **合计** | **28/28 匹配**；**R-12 11/11** |

## 3. R20 半程审计 / C12 / 计数

- **R20 半程审计**：`docs/l9.5/b13-midpoint-audit-r1-r19-2026-12-27.md`（docs-only；**主线自审，非 verify**；**不称 clean**）；R20 时计数：tests **1947**、miscompile **40/40**、矩阵 **129**、CI 产品轮 10 轮 4/4（R14–R19 in_progress 当时；现 R14–R17 success）。
- **C12**：`CLOSED（D330 更正对齐；R34 test + B13-R12 抽验；非 FP/非 FN）`；**UNVERIFIED 0**；矩阵分项 CLOSED 92 / FIXED 27 / FP 3（FP 2 + FP-STRUCT 1）/ OTHER 4（N/A 2 + GAP-03 2）/ FN-DIFF 3；A65–A68 FIXED。
- **当前计数（R22 后；超出 R20 范围）**：manifest tests 1949；evidence-counts tests 1953 / cargo_passed 1947；矩阵 129。

## 4. CI（API 快照 23:18）

- **success**：R9 `5cb876a2` att2（`52124207761`）、R10 `a1219a36`（`52124543095`）、R12 `f40470cb`（`52125105664`）、R13 `7c38edae`（`52125425566`）、R14 `baaca54b`（`52125821254`）、R15 `884cf2f1`（`52126277048`）、R16 `9eedeb26`（`52126629849`）、R17 `168f1dce`（`52127033299`）。
- **in_progress**：R18 `174e8985`（`52127478613`）、R19 `ad4cdc2f`（`52127895966`）。
- **docs-only**：R11 `252540f8`、R20 `7213861a`；**R9 att1 failure（P-18 `manc audit u64` 偶发）保留；att2 success；不 clean**。

## 5. 残余

1. **R18/R19 CI in_progress** 快照（未写成功）；R20 半程审计为自审 docs-only，非独立 verify；task-159 为限定 verify（代表探针/CI/计数），**无全量门 → 不称 clean**。
2. 探针在 R9 二进制（源码 R9→R20 未变，故适用；非逐轮二进制）；miscompile 40/40、borrow 179 未本地重跑（R20 文档+CI）；R-12 11/11。
3. 范围 R9–R20；R21/R22 之后已落（B13 22/40）不在本批；B13 非 B9；不称安全；GL-04a/GL-04c 未完成；IR-83 OPEN；Gate-L NOT_PASSED；1.0 未完成；无付费。

## 6. 证据

本报告 + `verify-task-159-b13-r9-r20-batch-2026-12-27.json`；归档 `Man大文件\task-159-b13-r9-r20-batch-2026-12-27\`（probes 输出、CI 快照、SHA256SUMS）。关联：`verify-task-156-*`（A68/R9）、`b13-midpoint-audit-r1-r19-2026-12-27.md`、`mainline-40-rounds-2026-12-27-b13.md`。
