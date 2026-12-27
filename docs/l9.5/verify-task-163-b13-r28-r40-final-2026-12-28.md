# task-163 最终批：**B13 40/40 终稿** — R28–R36 探针 54/54（本任务累计 84/84）；R37–R40 自审/终稿（非 verify）；CI R28–R33 success、R34/R36 in_progress、**R35 att1 Windows QEMU 安装 infra failure 保留**；**B13 0 clean；不称 clean**

> 角色：verify-release（task-163；夜间续；D404/D406）。**无全量门 → 不称 clean；B13 非 B9；不关 Gate/不代签/不称安全；无付费；R9 att1 P-18 仅候选（att1 保留）。**
> **终稿结论（限定 verify）**：**B13 40/40 完成/自停**（HEAD `5697b1ba`；`b13-final-2026-12-27.md`）。**R23–R27 探针 30/30**（阶段 1，`3b779f1b`）+ **R28–R36 探针 54/54** = 本任务 **84/84**（R9 二进制 `aadcc605…`；R9→HEAD 非测试源码 diff 为空、R37–R40 docs-only）。**R37–R40 为 docs-only 收尾审计/终稿（主线自审，非 verify）**。CI：**R28–R33 att1 success**；**R34（`52133601110`）/R36（`52134385792`）in_progress**；**R35 `52133979373` att1 failure**——**Windows job 失败在 step 6 `LLVM 23.1.7 + QEMU (Windows test oracle)`：choco 下载 QEMU 404 → "QEMU not found … after choco install"（infra；tests skipped；非代码回归；另 3 job success）；att1 保留；rerun 403 待 Lead**；R9 att1 P-18 候选保留、att2 success；R37–R40 docs-only。**B13 clean 0/40**（`ai-write.lock` 全期 busy；全量门未跑；**不称 clean/不预判**）。

## 1. 探针（R28–R36；`--run`；R9 二进制）

| 轮（目录） | 结果 |
|---|---|
| R28（b13r23） | W1=4（for/break/continue）、W2=10、W3=35、W4=10、W5=225、W6=6 → 6/6 |
| R29（b13r24） | X1–X6 = 1/1/111/34/5/2 → 6/6 |
| R30（b13r25） | Y1–Y6 = 4/56/34/10/3/**91**（Y6 347&0xFF；README 全行=91）→ 6/6 |
| R31（b13r26） | Z1=28、Z2=10、Z3=165、Z4=1、Z5=10、Z6=1 → 6/6 |
| R32（b13r27） | D1–D6 = 56/34/123/12/7/13 → 6/6 |
| R33（b13r28） | E1=1、E2=65、E3=16、E4=8、E5=12、E6=1 → 6/6 |
| R34（b13r29） | P1–P6 = 30/65/10/210/15/21 → 6/6 |
| R35（b13r30） | Q1–Q6 = 2/2/6/4/4/2 → 6/6 |
| R36（b13r31） | Z1–Z6 = 45/44/5/28/14/108 → 6/6 |
| **合计** | **54/54**（+ 阶段 1 R23–R27 30/30 = **84/84**） |

- 说明：Y6 初次因 README 截断读作 9（实为 **91** = 347 低 8 位）；Z1 README=28；均与运行值一致；**54/54**。
- R-12 11/11（同二进制，task-159 沿用）；B13 终稿计数：tests 1932→**1963**、miscompile 25→**56**、探针 31 目录（b13r1–b13r31）、矩阵 **129**、borrow 179、evidence 129/1967/6/1961/1963。

## 2. 最终 CI 快照（00:08；实际查询）

- **success**：R28 `8ccec292` `52131163281`；R29 `90ec61fb` `52131558200`；R30 `39e05846` `52131976181`；R31 `de021a99` `52132407869`；R32 `ddf89416` `52132831611`；R33 `0ecdd89d` `52133241192`。
- **in_progress**：R34 `1ab156fb` `52133601110` att1；R36 `49d3c6a8` `52134385792` att1。
- **failure（保留；att1）**：**R35 `62b64c5a` `52133979373` att1 failure** — windows job `161207173264` **step 6 `LLVM 23.1.7 + QEMU (Windows test oracle)` failure**：`choco install Qemu` 下载 `qemu-w64-setup-20261218.exe` **404** → `QEMU not found at C:\Program Files\qemu after choco install`；**infra failure；非代码回归；tests skipped**；另 3 job success（linux-full `161207173056` success 等）；**rerun 403 待 Lead**；verify 未重试。
- **docs-only**：R37 `675424ed`、R38 `a324f63f`、R39 `75c1706f`、R40 `5697b1ba`（`[skip ci]`）。
- B13 终稿/审计口径：**29 个 B13 轮 4/4（R1–R33；R9 att2）**；R34/R36 未落（快照 in_progress）；R35 att1 infra failure；**R9 att1=P-18 偶发候选保留（不写已确认 flaky）**。

## 3. R37–R40 / 终稿

- R37 收尾审计（一）R1–R36；R38 收尾审计（二）CI 跟踪/锁（R35 att1 Windows infra；rerun 403）；R39 收尾审计（三）终稿清单/CI 再查询；R40 `b13-final-2026-12-27.md`（B13 40/40 终稿/自停）。
- **均为 docs-only 主线自审/终稿，非 verify、非 independent、非全量门、非 clean 判定**；**B13 clean 0/40**（`ai-write.lock` 全期 busy；全量门未跑）；不预判 clean/v57。
- 终稿成果：A65–A68 FIXED（矩阵 125→129；FIXED 23→27）；C12 CLOSED（92/UNVERIFIED 0）；批 15–40；tests 1963；miscompile 56；B13 40/40；非 B9；B10 28/B11 6/B12 1 停。

## 4. 残余 / 边界

1. **R34、R36 CI 快照 in_progress**（未落 success）；**R35 att1 failure 保留**（Windows QEMU 404 infra；tests skipped；非代码回归）；rerun 403 待 Lead；R37–R40 docs-only。
2. **B13 clean 0/40**：全期 lock busy、全量门未跑；**不称 clean**；clean 判定归 Lead/主线；不预判。
3. R37–R40 为自审/终稿（非 verify）；本报告为限定 verify（探针/CI/计数/文档核对）。
4. 探针在 R9 累计二进制（R9 后 tests-only；R37–R40 docs-only）；R-12 11/11；miscompile 56/56、borrow 179 未本地重跑（终稿+CI）。
5. **B13 非 B9**；不称安全；GL-04a/GL-04c 未完成；IR-83 OPEN；GL-07 CLOSED（F1；GL-05/06 0/2）；Gate-L NOT_PASSED；1.0 未完成；无付费；AGENTS 22,997B >14KB / HANDOFF 73KB >8KB 待 Lead 裁剪（B13 审计已记）。

## 5. 证据

本报告 + `verify-task-163-b13-r28-r40-final-2026-12-28.json`；阶段 1 `verify-task-163-b13-r23-r27-probes-ci-2026-12-27.*`；归档 `Man大文件\task-163-b13-r28-r40-final-2026-12-28\`（`t163-r28-r36-probes.txt`、CI 快照/R35 日志片段、SHA256SUMS）。关联：`b13-final-2026-12-27.md`、`mainline-40-rounds-2026-12-27-b13.md`、`verify-task-161-*`、`verify-task-159-*`。
