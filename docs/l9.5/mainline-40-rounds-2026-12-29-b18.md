# 主线 40 轮台账 —— B18（2026-12-29 起；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）

> B18 R1–R40（GL-11j/GAP-25 批 128 起）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；B16 6/40（暂停时）；B15 40/40 收口；B14/B13 40/40；B9 clean 36/40 不变；**B18 40/40 后停手报 Lead（不自行开 B19；用户 21:53 / D423）**。当前值只认 `status/manifest.json` + `HANDOFF.md`。**B17 CI 回填只在 B18 台账/状态记，不改 B17 终稿历史**。

| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门-CI） | 报告/探针 |
|---|---|---|---|---|
| B18-R1 | 2026-12-29 | **GAP-25/GL-11j 批 128：Vec 排序 + 二分查找 + 查找/位置 + 排序后去重 4 O 级**：`b18-r1-vec-sort-search-opt-levels-2026-12-29.md`——V1→15；V2→6；V3→30；V4→11；V5→111；V6→30；V7→115；V8→33；V9→34（9 形×4 O 级、stderr 空）；记录：vec_sort/vec_binary_search(下标或 -1)/vec_position(首匹配或 -1)/vec_contains/vec_reverse 与 usize 下标可用；矩阵 JSON `summary.r199` + MD 批 128；行数 129 不变；`miscompile_probes` **145/145**（144→145）；tests 2071；evidence OK（131/2075/6/2069/2071）；clippy 0；contract-bi PASS；**CI：B17 回填 R30/R32–R35 → 5 轮新 success（R31 已计入）（B17 success 28→33 轮；含 R35 P-462 修复 run）；att1 failure 保留 R11/R12/R22；in_progress R36–R39（4 轮）；B17 未全绿；B18-R1 提交后 queued**；锁 busy 全量门未跑；B18 1/40 | miscompile 145/145；clippy 0；tests 2071；evidence 131/2075/6/2069/2071；borrow 179；矩阵 129；R-12 11/11 | **CI：B17 回填 R30/R32–R35 → 5 轮新 success（R31 已计入）（B17 success 28→33 轮；含 R35 P-462 修复 run）；att1 failure 保留 R11/R12/R22；in_progress R36–R39（4 轮）；B17 未全绿；B18-R1 提交后 queued**；全量门未跑 | `b18-r1-vec-sort-search-opt-levels-2026-12-29.md`；`b18r1/` |

## B18-R1（2026-12-29，B18 第一轮；GAP-25/GL-11j 批 128：Vec 排序 + 二分查找 + 查找/位置 + 排序后去重 4 O 级；**CI：B17 回填 R30/R32–R35 → 5 轮新 success（R31 已计入）（B17 success 28→33 轮；含 R35 P-462 修复 run）；att1 failure 保留 R11/R12/R22；in_progress R36–R39（4 轮）；B17 未全绿；B18-R1 提交后 queued**）
- 报告 `b18-r1-vec-sort-search-opt-levels-2026-12-29.md`；探针 `b18r1/`（9 `.man` + README）；新 `miscompile_probes::b18_r1_vec_sort_search_opt_levels`（9 形：15/6/30/11/111/30/115/33/34；4 O 级 stderr 空）。
- 可用：`vec_sort(v)`（i64 升序、原地）；`vec_binary_search(v, x)` → 下标或 **-1**；`vec_position(v, x)` → 首个匹配下标或 -1；`vec_contains(v, x)` → bool；`vec_reverse(v)`；`usize` 循环变量与 `vec_len(v)` 比较 + `v[i]` 下标；`while` 内 `vec_push` 去重。
- 注意：`vec_binary_search` 要求升序（先 `vec_sort`）；`vec_position` 线性首匹配（未排序也可）；未命中 -1；负数排序正确、重复保留。
- 矩阵 JSON r199 + MD 批128；行数 129 不变；`miscompile_probes` **145/145**（144→145）；tests **2071**；evidence OK（131/2075/6/2069/2071）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11（D433 重跑当前 `A663570B…`，本轮未重跑）。
- CI：**B17 回填**：R30 `d02539e2`、R31 `644de459`、R32 `e4f2c1e1`、R33 `0b28e5a9`、R34 `2e1356b9` → **4/4 success** → B17 success 28→**32 轮**（R1、R3、R5–R34）；att1 failure 保留 R11/R12/R22；**in_progress 5 轮** R35 `c2f4d960`（P-462 修复）、R36 `edcb1681`、R37 `69d99147`、R38 `26bbf7df`、R39 `dce7c77c`；B17 未全绿 → 不称 clean；B18-R1 提交后 queued。B16 6/6 success；B15 success 33 轮。
- 状态：**B18 1/40**；B17 40/40 收口（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B18-R2+）：GL-11j 批 129+（Vec 插入/删除/extend/drain 等）；继续回填 B17 CI（R35–R39）；锁窗口全量门；P-462 独立复核（Lead）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。

