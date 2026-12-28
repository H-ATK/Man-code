# 主线 40 轮台账 —— B19（2026-12-29 起；Lead D441 派 `b19-mainline` 接 B18 40/40 进度）

> B19 R1–R40（GL-11j/GAP-25 批 167 起）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B14/B13 40/40；B9 clean 36/40 不变；**B19 40/40 后停手报 Lead（不自行开 B20）**。当前值只认 `status/manifest.json` + `HANDOFF.md`。**B18/B17 CI 回填只在 B19 台账/状态记，不改 B18/B17 终稿历史**。

| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门-CI） | 报告/探针 |
|---|---|---|---|---|
| B19-R5 | 2026-12-29 | **GAP-25/GL-11j 批 171：二分答案（整数 sqrt/最小速率/分割数组/运载能力/首个坏版本/插入位置/计数≤x/旋转数组最小/峰值下标） 4 O 级**：`b19-r5-binary-search-answer-opt-levels-2026-12-29.md`——B1→7；B2→48；B3→183；B4→155；B5→7；B6→214；B7→35；B8→4；B9→56（9 形×4 O 级、stderr 空）；记录：二分答案模板（`lo`/`hi` 闭区间 + `while lo < hi` + `mid = (lo + hi) / 2i64` + 单调 `feasible` 辅助函数）；`&[i64]` 切片 + for-in；`(p + speed - 1i64) / speed` 上取整；贪心计数；`lo = mid + 1i64` / `hi = mid` 分支；旋转数组/峰值 `a[mid]` 比较；矩阵 JSON `summary.r242` + MD 批 171；行数 129 不变；`miscompile_probes` **188/188**（187→188）；tests 2114；evidence OK（131/2118/6/2112/2114）；clippy 0；contract-bi PASS；**CI：**B19**：in_progress/queued R1–R5；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；锁 busy 全量门未跑；B19 5/40 | miscompile 188/188；clippy 0；tests 2114；evidence 131/2118/6/2112/2114；borrow 179；矩阵 129；R-12 11/11 | **CI：**B19**：in_progress/queued R1–R5；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；全量门未跑 | `b19-r5-binary-search-answer-opt-levels-2026-12-29.md`；`b19r5/` |

## B19-R5（2026-12-29，B19 第五轮；GAP-25/GL-11j 批 171：二分答案（整数 sqrt/最小速率/分割数组/运载能力/首个坏版本/插入位置/计数≤x/旋转数组最小/峰值下标） 4 O 级；**CI：**B19**：in_progress/queued R1–R5；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**）
- 报告 `b19-r5-binary-search-answer-opt-levels-2026-12-29.md`；探针 `b19r5/`（9 `.man` + README）；新 `miscompile_probes::b19_r5_binary_search_answer_opt_levels`（9 形：7/48/183/155/7/214/35/4/56；4 O 级 stderr 空）。
- 可用：二分答案模板（`lo`/`hi` 闭区间 + `while lo < hi` + `mid = (lo + hi) / 2i64` + 单调 `feasible` 辅助函数）；`&[i64]` 切片 + for-in；`(p + speed - 1i64) / speed` 上取整；贪心计数；`lo = mid + 1i64` / `hi = mid` 分支；旋转数组/峰值 `a[mid]` 比较
- 注意：数组长度写死；二分答案单调性由题目保证；未测溢出（lo+hi 在 i64 内）；未测 x<0 的 sqrt；`hours`/`days` 辅助函数按值切片；未测重复峰值
- 矩阵 JSON r242 + MD 批171；行数 129 不变；`miscompile_probes` **188/188**（187→188）；tests **2114**；evidence OK（131/2118/6/2112/2114）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：**B19**：in_progress/queued R1–R5；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）。
- 状态：**B19 5/40**；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B19-R6+）：GL-11j/GAP-25 批 172+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。

