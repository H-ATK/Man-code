# CI 恢复独立核 + clean 复核（P36a/P36b/P36c/P36/B9）+ IR-83 关闭时机建议（task-111；D353/D354）— 2026-12-27 17:2x–17:5x

> 范围：独立核 R32/R36/R40 CI 4/4（本机凭据查 API；token 未打印/未落盘）；复核 clean：P36a（R31–R32）、P36b（R33–R36，FN-2 在 R36 OPEN、R37 修复）、P36c（R37–R40）、P36/B9 clean 40/40；P36b 旧复核 `dd83f02f` 更正/维持；IR-83 关闭时机建议。**不代签/不关闭/不发布/P0 不 waiver/L2**；不预判 v57；**B10-R1 `d1ba3023`（R41+）非 B9、不混入 B9 clean/IR-83 证据**；工作区 B10 相关不作 B9 依据。

## 1. CI 独立核（GitHub API；branch=main；event=push；releases=0）

| 轮 | head | run | attempt | 结果 | jobs（全部 success） |
|---|---|---|---|---|---|
| R31 | `4bd0e45c` | `52069690900` | 1 | **success 4/4**（阻塞前；复询确认） | — |
| R32 | `e22917c6` | `52073235904` | **3** | **success 4/4** | windows 12.2m；arm 0.8m；ubuntu 0.6m；linux-full 9m |
| R36 | `7c731280` | `52080147547` | **2** | **success 4/4** | linux-full 7.5m；windows 14m；ubuntu 0.6m；arm 0.7m |
| R40 | `545d8bff` | `52083678580` | **2** | **success 4/4** | linux-full 8.2m；arm 0.8m；windows 14.7m；ubuntu 0.8m |

- 失败 attempts 保留（att1/att2 账单阻塞 D321）；att3/att2 成功为 **CI 恢复后**；R31 为阻塞前最后成功。
- **代码等价**：R36 `7c731280` 与 R35 `d07cb22b` crates diff = 空；R40 `545d8bff`、R40 final `51cf74d2` 与 R39 `da7e29f5` crates diff = 空；R33 `bf79a639` 与 R32 `e22917c6` crates diff = 空。→ R36 CI 覆盖 R35 树代码；R40 CI 覆盖 R39/R40 最终代码；R33 无代码。
- 门（取自回填/文档；verify 未重跑）：R31 954.0s/1893 PASS；R32 853.4s/1894 PASS；R36 758s/1897 PASS（R35 树）；R40 765s/1904 PASS（R39 树）。R-12/borrow/real_bench 已对 R31–R39 代码轮独立复跑（见各轮 verify）。

## 2. clean 复核（原则：clean = 轮/波末头在关闭时已知问题已清 + 门 PASS + CI 4/4 + verify；后发现的缺陷不回溯弄脏此前 clean；关闭时已知 OPEN FN 未在本波修复 → 该波末不 clean）

| 项 | 范围 | 裁定 | 依据/更正 |
|---|---|---|---|
| **P36a** | R31–R32 | **CLEAN** | R31 clean（D322；verify 50571964；CI 52069690900 4/4）；R32：门 853.4s/1894 PASS、回填 16d47e11、**CI att3 4/4**、verify fcb84d8b（原"未 clean"仅 CI）→ R32 clean，P36a clean |
| **P36b** | R33–R36 | **维持 NOT CLEAN** | R36：CI att2 4/4 + 门 758s PASS + R35/R36 verify 完成（498e5196/27c82fc2）+ R34 A26/R35 A29 已核；**但 R36 头代码（=R35 树）含 FN-2 OPEN**（A34/A35 真实运行时别名；A43/A45/A46 嵌套/别名链其后发现；修复在 **R37–R39/P36c**）→ R36 关闭时已知 FN 未在本波修复，**不能回溯 clean** |
| **P36c** | R37–R40 | **CLEAN** | R37 FN-2 直接（014574e8）；R38 A43 嵌套（27c82fc2）；R39 FnA/FnB（27c82fc2；**FN-OPEN 0**）；R40 CI 52083678580 att2 4/4（树=R39）+ 门 765s/1904 PASS + verify R37–R40 完成 → wave-end 头 clean（R39/R40 同代码） |
| **P36** | R31–R40 | **NOT CLEAN** | 含 P36b（不 clean）；P36a/P36c clean 不足以使 P36 clean |
| **B9** | R1–R40 | **NOT clean 40/40（建议 clean 36/40）** | clean：R1–R32（31+R32）+ R37–R40（P36c）= **36/40**；未 clean：R33–R36（P36b 4 轮）。R33 无代码（crates=R32；R32 CI 绿）；若 Lead 采逐轮代码口径可算 R33 clean → 37/40；verify 建议波次一致 36/40 |

- **P36b 旧复核 `dd83f02f` 更正（明确）**：当时 3 项阻塞 = CI 账单 + FN-2 OPEN + R35/R36 verify 待。**更正**：CI 阻塞已清（R36 run `52080147547` att2 4/4）；verify 已清（R35/R36 verify `498e5196`/`27c82fc2`）；**唯一剩余阻塞 = R36 头 FN-2 OPEN**（修复 R37–R39）。**结论维持 P36b 不 clean**（不更正为 clean）；仅更正其阻塞列表与理由。
- **若 Lead 选择"追溯性 P36b clean"**：只能作为显式追溯判定记录（R36 门/CI/verify 已绿 + FN-2 于 R37–R39 修复，均在 P36 内），并必须脚注 R36 头含 FN-2、修复在 P36c、R36 代码核结论不变；**verify-release 不建议、不代签此判定**；它与 D332/D333「R36/P36b 不 clean」及"clean 以 head 为准"冲突。**40/40 clean 不作默认结论。**

## 3. IR-83 关闭时机建议（verify 不关闭/不代签；P0 不 waiver）

- **现状**：IR-83 [P0] **OPEN**；v56 83/OPEN 8（P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）。
- **技术前提（已满足）**：① B9 FN 族（A26 R34；A29 R35；FN-2 直接 A34/A35/A39 R37；A43 R38；FnA/FnB A45/A46 R39）均已修并被独立核（FN-OPEN 0；R37–R39 探针+`--run` 复现）；② R39/R40 代码 CI 4/4（R40 run `52083678580` att2；crates=R39）+ R40 门 765s/1904 PASS；③ R31–R40 verify 齐全；④ 残留已文档化：A40 族（B9 保守 FP；**B10-R1 `d1ba3023` 已修，R41+ 非 B9**）、A47 保守 FP、C23/C23b/A32 rustc FN-DIFF 接受、C12/多 cap 对齐、HashMap N/A、GAP-03 return-ref 边界、其余冻结 FP/GAP（A16/D10 等）。
- **建议**：**IR-83 现已具备 Lead + independent-review 关闭决策的技术条件**；建议在 (a) IR-83 报告/台账补 B9 关闭段（修复族 R34–R39 + 残留 + R36/P36b 脚注）、(b) independent-review L2 建议、(c) Lead 明确记录后关闭；**关闭声明须限定范围**：B9 聚合含 `&mut` 拷贝出/闭包别名 FN 族（R24–R40，修 R34–R39）；不得宣称 Rust 全等价、Gate-L/1.0 完成、冻结 FP/FN-DIFF 已验证；不得用关闭替代 waiver（P0 不 waiver）；记录 **R36/P36b 头曾含 FN-2（修 R37–R39）、P36b 维持不 clean**；B10-R1（A40 修复）默认不入 B9/IR-83 证据（除非 Lead 明确扩围）；其他 P0（IR-01/02/03）不受影响；**IR-83 关闭与 P36b clean 是两个独立判定**（若 Lead 维持 P36b 不 clean，IR-83 仍可在上述前提下关闭，但需在 IR-83 中注明 R36 历史状态）。

## 4. 边界 / 证据

- 本报告为独立核与建议：**不关闭 IR-83、不记录 clean（Lead 权限）、不代签、不发布、P0 不 waiver、L2**；CI 只读核验（token 未打印/未落盘）；未重跑门（引用 R31/R32/R36/R40 回填/文档 + 已独立复跑 R-12/borrow/real_bench）；B10-R1/工作区 B10 变更不混入 B9。
- 证据：`docs/l9.5/verify-b9-ci-restored-clean-review-2026-12-27.{md,json}`；CI API 结果（jobs/时间/attempt）见 JSON；raw `Man大文件\b9-ci-restored-clean-review-2026-12-27\`；各轮 verify：`verify-b9-r31`、`r32`、`r35-r36`、`r37`、`r38-r39`、`r40-p36c-final`。
