# 主线 40 轮台账 —— B19（2026-12-29 起；Lead D441 派 `b19-mainline` 接 B18 40/40 进度）

> B19 R1–R40（GL-11j/GAP-25 批 167 起）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B14/B13 40/40；B9 clean 36/40 不变；**B19 40/40 后停手报 Lead（不自行开 B20）**。当前值只认 `status/manifest.json` + `HANDOFF.md`。**B18/B17 CI 回填只在 B19 台账/状态记，不改 B18/B17 终稿历史**。

| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门-CI） | 报告/探针 |
|---|---|---|---|---|
| B19-R24 | 2026-12-29 | **GAP-25/GL-11j 批 190：矩阵进阶（转置/对称判断/单位阵判断/主副对角和/旋转 90°/矩阵加法缩放/2×2 行列式/稀疏非零计数/行最大值） 4 O 级**：`b19-r24-matrix-advanced-opt-levels-2026-12-29.md`——M1→86；M2→21；M3→11；M4→173；M5→225；M6→62；M7→101；M8→50；M9→213（9 形×4 O 级、stderr 空）；记录：二维数组 `[[i64; 3]; 3]`/`[[i64; 2]; 2]`；转置 `b[j][i]=a[i][j]`；对称/单位阵逐元素判定；主/副对角和；旋转 90° `b[j][n-1-i]=a[i][j]`；矩阵加缩放 `a[i][j]+2*b[i][j]`；2×2 行列式 `ad-bc`；稀疏非零计数 + 行和；行最大值扫描；`Vec` 校验和；矩阵 JSON `summary.r261` + MD 批 190；行数 129 不变；`miscompile_probes` **207/207**（206→207）；tests 2133；evidence OK（131/2137/6/2131/2133）；clippy 0；contract-bi PASS；**CI：**B19**：success 13 轮（R1–R13）；in_progress/queued R14–R24；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；锁 busy 全量门未跑；B19 24/40 | miscompile 207/207；clippy 0；tests 2133；evidence 131/2137/6/2131/2133；borrow 179；矩阵 129；R-12 11/11 | **CI：**B19**：success 13 轮（R1–R13）；in_progress/queued R14–R24；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；全量门未跑 | `b19-r24-matrix-advanced-opt-levels-2026-12-29.md`；`b19r24/` |

## B19-R24（2026-12-29，B19 第二十四轮；GAP-25/GL-11j 批 190：矩阵进阶（转置/对称判断/单位阵判断/主副对角和/旋转 90°/矩阵加法缩放/2×2 行列式/稀疏非零计数/行最大值） 4 O 级；**CI：**B19**：success 13 轮（R1–R13）；in_progress/queued R14–R24；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**）
- 报告 `b19-r24-matrix-advanced-opt-levels-2026-12-29.md`；探针 `b19r24/`（9 `.man` + README）；新 `miscompile_probes::b19_r24_matrix_advanced_opt_levels`（9 形：86/21/11/173/225/62/101/50/213；4 O 级 stderr 空）。
- 可用：二维数组 `[[i64; 3]; 3]`/`[[i64; 2]; 2]`；转置 `b[j][i]=a[i][j]`；对称/单位阵逐元素判定；主/副对角和；旋转 90° `b[j][n-1-i]=a[i][j]`；矩阵加缩放 `a[i][j]+2*b[i][j]`；2×2 行列式 `ad-bc`；稀疏非零计数 + 行和；行最大值扫描；`Vec` 校验和
- 注意：矩阵 2×2/2×3/3×3 写死；未测 4×4 以上/大数溢出；行列式仅 2×2；未测矩阵乘法（B18 已测）；未测稀疏压缩存储；未测浮点矩阵
- 矩阵 JSON r261 + MD 批190；行数 129 不变；`miscompile_probes` **207/207**（206→207）；tests **2133**；evidence OK（131/2137/6/2131/2133）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：**B19**：success 13 轮（R1–R13）；in_progress/queued R14–R24；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）。
- 状态：**B19 24/40**；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B19-R25+）：GL-11j/GAP-25 批 191+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。

