# B9-R40 / P36c 终核 + **B9 40/40 verify 汇总**（task-111；P36 终）：R40 final 门 **765s PASS**（R39 树）/CI 账单阻塞（D321）→ **R40 未 clean**；R37–R40 verify 完成；**FN-OPEN 0**（FN-1 A26/A29；FN-2 A34/A35/A39/A43/A45/A46 均已修并独立核）；**B9 40/40 收口、clean 31/40**；**P36a 阻塞、P36b/P36c 不 clean（CI；verify 已齐）**；**IR-83 [P0] OPEN**；**B9 结束**；不预判 v57 — 2026-12-27 16:2x–17:1x

> 范围：**B9-R40**（`51cf74d2`；回填/哈希修正 `5ab25f26`；无 crates 改动，树=`da7e29f5`；R40 final + P36 终稿 + B9 40/40 收口）；**P36c=R37–R40**；**B9 R1–R40 verify 汇总**。
> **结论**：**R40 未 clean**（门 765s PASS；CI run `52083678580`〔`545d8bff`〕4 job 0 步失败=账单阻塞 D321；`51cf74d2`/`5ab25f26` run `52085193216`/`52085217237` 同）；**P36c 不 clean**（CI；verify R37–R40 已齐）；**P36b 不 clean**（CI；R35/R36 verify 已齐；FN-2 已在 R37 修）；**P36a 阻塞**（R32 CI）；**B9 40/40 收口、clean 31/40**（R1–R31 clean；R32–R40 未 clean，全部 D321 CI 账单阻塞、非代码/门失败；门 PASS：R32 853.4s/1894、R36 758s、R40 765s）；**不伪造 clean、不代签、不关闭 IR**；**IR-83 [P0] OPEN**；**Gate-L NOT PASSED；Gate-E/Gate-S 阻塞；1.0 未完成**；无发布；P0 不 waiver；L2；C+4 冻结/C+5=A；GAP-35 OPEN；不预判 v57。

## 1. R40 final 核（`51cf74d2`；无代码；树=R39）

- **范围**：`51cf74d2`（docs-only：R40 final + P36 终稿 + B9 40/40 摘要）；`5ab25f26` 哈希修正（`TBD`→`51cf74d2`）；**无 crates 改动**（代码=R39 `da7e29f5`，已由 27c82fc2 独立核）。
- **全量门**：`scripts\check.cmd` **16:47:44 → 17:00:29 = 765s PASS**；`TOTAL fail=0 warn=2 info=5 -> PASS`；evidence OK（129/1904/6/1898/1900）；diagnostics PASS（102 codes）；borrow 168/168（取自 R40 文档/回填；verify 未重跑全量门）。
- **CI**：run `52083678580`（`545d8bff`）failure：4 job 0 步（账单 annotation）；`51cf74d2` run `52085193216` failure、`5ab25f26` run `52085217237` failure；**D321 账单阻塞**；最后成功 R31 `52069690900`；`releases=0`；**R40 未 clean**。
- **R40 验证**：无代码 → 以 R39 代码核（§2）+ 门 765s PASS + CI 阻塞 + 回填/终稿记录；**不写 clean**；P36 终稿与 B9 40/40 摘要已由 Lead 记录；verify 结论与之一致（clean 31/40；P36a 阻塞；P36b/P36c 不 clean）。

## 2. P36c（R37–R40）verify 结果（全部完成）

| 轮 | 提交 | verify | 关键核 | clean |
|---|---|---|---|---|
| R37 | `1fa3347d` | `014574e8` | FN-2 直接（A34/A35/A39）+ 4 线性化缺口：14 探针 28/28；旧别名关闭（R35 `--run` `a0=33 a1=33 b1=99` → R37 拒）；合法 6/6；R-12 11/11；borrow 166/166；real_bench 16.19s | 未（波内/CI） |
| R38 | `701adcfa` | `27c82fc2` | A43 嵌套 5/5（K1/K2/K5/K8/K10）；**残留 FnA/FnB 独立复现**（R38 `--run` `a0=33 a1=33 b1=99`；FN-OPEN 0→≥2）；矩阵 22/22 0 回归；R-12 11/11；borrow 167/167；real_bench 16.51s | 未（波内/CI） |
| R39 | `da7e29f5` | `27c82fc2` | **FnA/FnB 修复 5/5**（R38 允→R39 拒）；FnB_single 允；保持拒 2/2；矩阵 16/16 0 违规；**回归 R38 11/R37FN2 14/R35 20/R34FN 20/R32 23/…/R1、B8 171、B7 55/54/66 全 0 diff**；R-12 11/11；borrow 168/168（50.88s）；real_bench 12.75s | 未（波内/CI） |
| R40 | `51cf74d2` | 本报告 | 无代码；门 765s PASS；CI 账单阻塞；终稿/回填 `5ab25f26` | **未（CI）** |

- **FN 状态（独立核）**：FN-1：A26 R34（b365ac13/344e6b95）；A29 R35（498e5196）。FN-2：A34/A35/A39 R37；A43 R38；A45/A46（FnA/FnB）R39；**FN-OPEN 0（R40 无代码；R37/R38/R39 探针与 --run 独立复测）**；IR-83 同族（不新开 IR/P0 族）；**IR-83 保持 OPEN（Lead/independent 决定关闭时机）**。
- **FP/FN-DIFF**：A40 族（`if/else`/提前返回）与 A47（只读内层两次）保守 FP 冻结（非 FN；不写成已验证）；C23/C23b/A32（H7/H8）rustc 保守 FN-DIFF 接受（运行时安全）；C12/多 cap 对齐；HashMap B18/B19 N/A；GAP-03 return-ref 边界；剩余冻结 FP（A16/D10 等待 Lead）。
- **P36c 状态**：verify R37–R40 完成；**不 clean**（CI 账单 D321；波次门 765s PASS）；CI 恢复后重跑 R37–R40 head CI + verify 再判 clean（D321 方案 A/B/C 待用户）。

## 3. B9 40/40 verify 汇总（P33–P36；独立核）

- **轮次**：P33 R1–R10、P34 R11–R20、P35 R21–R30 已核（P35 终稿 `e5dcab73` 验收 D317）；**P36 R31–R40**：R31 clean（D322；verify `50571964`）；R32 技术核（`fcb84d8b`，未 clean；CI）；R33 无代码（矩阵/HashMap N/A）；R34 A26；R35 A29；R36 波末（门 758s PASS；CI）；R37 FN-2；R38 A43+FnA/FnB 复现；R39 FnA/FnB；R40 final（门 765s PASS；CI）。
- **clean**：**31/40**（R1–R31；R31 clean D322）；**未 clean 9/40**（R32–R40；**全部 D321 CI 账单阻塞**、非代码/门失败；门 PASS：R32 853.4s/1894、R36 758s、R40 765s；失败 attempts 保留）；**P36a 阻塞**（R32 CI）；**P36b/P36c 不 clean**（CI；verify 已齐）。
- **代码质量核**：B9 期间发现并修复 FN-1（A26/A29）与 FN-2（A34/A35/A39/A43/A45/A46）真实别名/漏拒族；R34–R39 修复均独立复现+复测+Rust 对照+零回归+R-12+borrow+real_bench；剩余为保守 FP（冻结/文档化）与 rustc 保守 FN-DIFF（接受）；**无已知 FN-OPEN**（截至 R40；IR-83 不因此关闭）。
- **工程/状态**：B9 40/40 收口（B9 结束/自停）；B8 归档 29/40；B9 轮次账本/矩阵/证据完整（`docs/l9.5`、`Man大文件` 归档）；**IR-83 [P0] OPEN**（v56 83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）；**Gate-L NOT_PASSED；Gate-E BLOCKED_BY_GATE_L；Gate-S BLOCKED_BY_GATE_E；1.0 未完成**；无发布；P0 不 waiver；L2；C+4 冻结/C+5=A；GAP-35 OPEN；不预判 v57；不代签/不关闭。
- **CI 恢复后待办**（D321 用户 A/B/C 决定）：R32 CI → P36a；R33–R36 head CI + verify 补全 → P36b 再判；R37–R40 head CI + R38/R39/R40 verify → P36c/P36 终稿 clean 再判；IR-83 关闭时机由 Lead/independent 决定；不跳 CI/不 waiver/不伪造。

## 4. 边界 / 证据

- 本报告为 **R40/P36c 终核与 B9 40/40 verify 汇总**；**不宣称 P36 clean、R32 clean、P36b/P36c 通过、IR-83 关闭、Gate-L/1.0 完成、Rust 全等价**；A40/A47 保守 FP 未验证；C23/C23b/A32 为 rustc 保守差异（接受文档化）；A16/D10 冻结待 Lead。
- 未做：全量门重跑（R40 765s 取自 R40 文档；R34–R39 独立 `real_bench`/R-12/borrow 复跑）、fuzz、物理机、clean VM、编辑器、安装器；CI 无法在账单阻塞下重跑。
- 证据：`docs/l9.5/verify-b9-r40-p36c-final-2026-12-27.{md,json}`；`verify-b9-r37/r38-r39/r35-r36/r31/r32-*`；raw `Man大文件\b9-r40-p36c-final-verify-2026-12-27\`；`scripts/verify-b9-r37-fn2-*`、`verify-b9-r38-*`、`verify-b9-r39-fn-*`。
