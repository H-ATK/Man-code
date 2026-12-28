# 主线 40 轮台账 —— B19（2026-12-29 起；Lead D441 派 `b19-mainline` 接 B18 40/40 进度）

> B19 R1–R40（GL-11j/GAP-25 批 167 起）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B14/B13 40/40；B9 clean 36/40 不变；**B19 40/40 后停手报 Lead（不自行开 B20）**。当前值只认 `status/manifest.json` + `HANDOFF.md`。**B18/B17 CI 回填只在 B19 台账/状态记，不改 B18/B17 终稿历史**。

| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门-CI） | 报告/探针 |
|---|---|---|---|---|
| B19-R8 | 2026-12-29 | **GAP-25/GL-11j 批 174：回溯与枚举（全排列/组合/子集和/括号生成/N 皇后/网格单词搜索/组合总和/排列求和/岛屿计数） 4 O 级**：`b19-r8-backtracking-enumeration-opt-levels-2026-12-29.md`——R1→72；R2→160；R3→62；R4→65；R5→24；R6→21；R7→39；R8→100；R9→33（9 形×4 O 级、stderr 空）；记录：递归回溯（`fn f(..., out: &mut [i64])` 输出累加）；`&mut [i64]` 数组 in-place 交换/还原；`&mut Vec<i64>` 路径 push/pop（`vec_pop` 结果须接住）；`&mut [bool]` 访问表；3×3 扁平网格 `[i64;9]` + 4 邻接递归；DFS 面积累加；`% 256` 校验；`out[0]` 计数 / `out[1]` 累加；矩阵 JSON `summary.r245` + MD 批 174；行数 129 不变；`miscompile_probes` **191/191**（190→191）；tests 2117；evidence OK（131/2121/6/2115/2117）；clippy 0；contract-bi PASS；**CI：**B19**：in_progress/queued R1–R8；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；锁 busy 全量门未跑；B19 8/40 | miscompile 191/191；clippy 0；tests 2117；evidence 131/2121/6/2115/2117；borrow 179；矩阵 129；R-12 11/11 | **CI：**B19**：in_progress/queued R1–R8；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；全量门未跑 | `b19-r8-backtracking-enumeration-opt-levels-2026-12-29.md`；`b19r8/` |

## B19-R8（2026-12-29，B19 第八轮；GAP-25/GL-11j 批 174：回溯与枚举（全排列/组合/子集和/括号生成/N 皇后/网格单词搜索/组合总和/排列求和/岛屿计数） 4 O 级；**CI：**B19**：in_progress/queued R1–R8；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**）
- 报告 `b19-r8-backtracking-enumeration-opt-levels-2026-12-29.md`；探针 `b19r8/`（9 `.man` + README）；新 `miscompile_probes::b19_r8_backtracking_enumeration_opt_levels`（9 形：72/160/62/65/24/21/39/100/33；4 O 级 stderr 空）。
- 可用：递归回溯（`fn f(..., out: &mut [i64])` 输出累加）；`&mut [i64]` 数组 in-place 交换/还原；`&mut Vec<i64>` 路径 push/pop（`vec_pop` 结果须接住）；`&mut [bool]` 访问表；3×3 扁平网格 `[i64;9]` + 4 邻接递归；DFS 面积累加；`% 256` 校验；`out[0]` 计数 / `out[1]` 累加
- 注意：规模写死（排列 3/4、组合 5 选 2、网格 3×3）；未测剪枝/记忆化；N 皇后 n=4/6；未测大 n 回溯爆炸；递归深度浅（≤6）；未测重复元素去重排列
- 矩阵 JSON r245 + MD 批174；行数 129 不变；`miscompile_probes` **191/191**（190→191）；tests **2117**；evidence OK（131/2121/6/2115/2117）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：**B19**：in_progress/queued R1–R8；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）。
- 状态：**B19 8/40**；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B19-R9+）：GL-11j/GAP-25 批 175+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。

