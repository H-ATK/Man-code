# 主线 40 轮台账 —— B19（2026-12-29 起；Lead D441 派 `b19-mainline` 接 B18 40/40 进度）

> B19 R1–R40（GL-11j/GAP-25 批 167 起）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B14/B13 40/40；B9 clean 36/40 不变；**B19 40/40 后停手报 Lead（不自行开 B20）**。当前值只认 `status/manifest.json` + `HANDOFF.md`。**B18/B17 CI 回填只在 B19 台账/状态记，不改 B18/B17 终稿历史**。

| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门-CI） | 报告/探针 |
|---|---|---|---|---|
| B19-R6 | 2026-12-29 | **GAP-25/GL-11j 批 172：并查集（连通分量计数/冗余边检测/连通查询/合并次数/朋友圈/按大小合并/图连通分量/环检测/连通对数） 4 O 级**：`b19-r6-union-find-opt-levels-2026-12-29.md`——F1→33；F2→22；F3→225；F4→37；F5→233；F6→65；F7→23；F8→13；F9→126（9 形×4 O 级、stderr 空）；记录：`&mut [i64]` 父数组 + `find` 路径压缩（两段 `while`）；`union` 返回 i64（1=合并、0=已同根）；`&mut [i64]` 传 `&mut parent`；`[i64; 10]` 初始化 `p[i]=i`；按大小合并 `sz` 数组；连通分量计数 / 根尺寸统计 `cnt[r]`；冗余边（`union == 0`）；矩阵 JSON `summary.r243` + MD 批 172；行数 129 不变；`miscompile_probes` **189/189**（188→189）；tests 2115；evidence OK（131/2119/6/2113/2115）；clippy 0；contract-bi PASS；**CI：**B19**：in_progress/queued R1–R6；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；锁 busy 全量门未跑；B19 6/40 | miscompile 189/189；clippy 0；tests 2115；evidence 131/2119/6/2113/2115；borrow 179；矩阵 129；R-12 11/11 | **CI：**B19**：in_progress/queued R1–R6；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；全量门未跑 | `b19-r6-union-find-opt-levels-2026-12-29.md`；`b19r6/` |

## B19-R6（2026-12-29，B19 第六轮；GAP-25/GL-11j 批 172：并查集（连通分量计数/冗余边检测/连通查询/合并次数/朋友圈/按大小合并/图连通分量/环检测/连通对数） 4 O 级；**CI：**B19**：in_progress/queued R1–R6；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**）
- 报告 `b19-r6-union-find-opt-levels-2026-12-29.md`；探针 `b19r6/`（9 `.man` + README）；新 `miscompile_probes::b19_r6_union_find_opt_levels`（9 形：33/22/225/37/233/65/23/13/126；4 O 级 stderr 空）。
- 可用：`&mut [i64]` 父数组 + `find` 路径压缩（两段 `while`）；`union` 返回 i64（1=合并、0=已同根）；`&mut [i64]` 传 `&mut parent`；`[i64; 10]` 初始化 `p[i]=i`；按大小合并 `sz` 数组；连通分量计数 / 根尺寸统计 `cnt[r]`；冗余边（`union == 0`）
- 注意：节点数写死 5–10；未测 rank 按秩合并；未测大规模/递归 find；未测带权并查集；`sz` 仅在 F6 单独使用；未测动态增边
- 矩阵 JSON r243 + MD 批172；行数 129 不变；`miscompile_probes` **189/189**（188→189）；tests **2115**；evidence OK（131/2119/6/2113/2115）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：**B19**：in_progress/queued R1–R6；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）。
- 状态：**B19 6/40**；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B19-R7+）：GL-11j/GAP-25 批 173+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。

