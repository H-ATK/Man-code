# 主线 40 轮台账 —— B19（2026-12-29 起；Lead D441 派 `b19-mainline` 接 B18 40/40 进度）

> B19 R1–R40（GL-11j/GAP-25 批 167 起）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B14/B13 40/40；B9 clean 36/40 不变；**B19 40/40 后停手报 Lead（不自行开 B20）**。当前值只认 `status/manifest.json` + `HANDOFF.md`。**B18/B17 CI 回填只在 B19 台账/状态记，不改 B18/B17 终稿历史**。

| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门-CI） | 报告/探针 |
|---|---|---|---|---|
| B19-R21 | 2026-12-29 | **GAP-25/GL-11j 批 187：统计与数值（均值/方差/标准差/中位数/众数/加权平均/滑动平均/分位数/最小二乘） 4 O 级**：`b19-r21-statistics-numerics-opt-levels-2026-12-29.md`——S1→65；S2→48；S3→24；S4→35；S5→33；S6→78；S7→144；S8→103；S9→145（9 形×4 O 级、stderr 空）；记录：数组和/均值；总体方差 `Σ(x-mean)²/n`、整数标准差；`vec_sort` 后中位数（奇偶分别处理）；众数（计数数组 `[i64; 8]`）；加权平均 `Σw*x/Σw`；滑动平均窗口 3；nearest-rank 分位数 `(p*n+99)/100`；最小二乘整数缩放（`b10=(nΣxy-ΣxΣy)*10/(nΣx²-Σx²)`、`a10=(10Σy-b10Σx)/n`）；矩阵 JSON `summary.r258` + MD 批 187；行数 129 不变；`miscompile_probes` **204/204**（203→204）；tests 2130；evidence OK（131/2134/6/2128/2130）；clippy 0；contract-bi PASS；**CI：**B19**：success 13 轮（R1–R13）；in_progress/queued R14–R21；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；锁 busy 全量门未跑；B19 21/40 | miscompile 204/204；clippy 0；tests 2130；evidence 131/2134/6/2128/2130；borrow 179；矩阵 129；R-12 11/11 | **CI：**B19**：success 13 轮（R1–R13）；in_progress/queued R14–R21；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；全量门未跑 | `b19-r21-statistics-numerics-opt-levels-2026-12-29.md`；`b19r21/` |

## B19-R21（2026-12-29，B19 第二十一轮；GAP-25/GL-11j 批 187：统计与数值（均值/方差/标准差/中位数/众数/加权平均/滑动平均/分位数/最小二乘） 4 O 级；**CI：**B19**：success 13 轮（R1–R13）；in_progress/queued R14–R21；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**）
- 报告 `b19-r21-statistics-numerics-opt-levels-2026-12-29.md`；探针 `b19r21/`（9 `.man` + README）；新 `miscompile_probes::b19_r21_statistics_numerics_opt_levels`（9 形：65/48/24/35/33/78/144/103/145；4 O 级 stderr 空）。
- 可用：数组和/均值；总体方差 `Σ(x-mean)²/n`、整数标准差；`vec_sort` 后中位数（奇偶分别处理）；众数（计数数组 `[i64; 8]`）；加权平均 `Σw*x/Σw`；滑动平均窗口 3；nearest-rank 分位数 `(p*n+99)/100`；最小二乘整数缩放（`b10=(nΣxy-ΣxΣy)*10/(nΣx²-Σx²)`、`a10=(10Σy-b10Σx)/n`）
- 注意：整数算术/截断；样本 ±小；方差只测整除样本；标准差仅整数；分位数用 nearest-rank；最小二乘缩放 10 倍取整；未测浮点误差/NaN/大数
- 矩阵 JSON r258 + MD 批187；行数 129 不变；`miscompile_probes` **204/204**（203→204）；tests **2130**；evidence OK（131/2134/6/2128/2130）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：**B19**：success 13 轮（R1–R13）；in_progress/queued R14–R21；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）。
- 状态：**B19 21/40**；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B19-R22+）：GL-11j/GAP-25 批 188+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。

