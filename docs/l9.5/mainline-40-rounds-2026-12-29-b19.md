# 主线 40 轮台账 —— B19（2026-12-29 起；Lead D441 派 `b19-mainline` 接 B18 40/40 进度）

> B19 R1–R40（GL-11j/GAP-25 批 167 起）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B14/B13 40/40；B9 clean 36/40 不变；**B19 40/40 后停手报 Lead（不自行开 B20）**。当前值只认 `status/manifest.json` + `HANDOFF.md`。**B18/B17 CI 回填只在 B19 台账/状态记，不改 B18/B17 终稿历史**。

| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门-CI） | 报告/探针 |
|---|---|---|---|---|
| B19-R9 | 2026-12-29 | **GAP-25/GL-11j 批 175：贪心进阶（跳跃游戏/加油站/分发饼干/区间调度/柠檬水找零/股票买卖/严格递增/分发糖果/盛水容器） 4 O 级**：`b19-r9-greedy-algorithms-opt-levels-2026-12-29.md`——Y1→24；Y2→45；Y3→36；Y4→38；Y5→21；Y6→57；Y7→31；Y8→54；Y9→49（9 形×4 O 级、stderr 空）；记录：贪心跳跃（当前层可达 `end` + 下一层 `far`）；加油站（累计油量 <0 重置起点）；排序 + 双指针分发；`Vec<(i64,i64)>` 按 `.1` 结束时间冒泡排序 + 贪心选；`[i64;2]/[i64;3]` 找零计数；单次扫描股票最低价；严格递增补齐；左右两遍糖果；双指针盛水（`min(h[l],h[r])*(r-l)`）；矩阵 JSON `summary.r246` + MD 批 175；行数 129 不变；`miscompile_probes` **192/192**（191→192）；tests 2118；evidence OK（131/2122/6/2116/2118）；clippy 0；contract-bi PASS；**CI：**B19**：in_progress/queued R1–R9；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；锁 busy 全量门未跑；B19 9/40 | miscompile 192/192；clippy 0；tests 2118；evidence 131/2122/6/2116/2118；borrow 179；矩阵 129；R-12 11/11 | **CI：**B19**：in_progress/queued R1–R9；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；全量门未跑 | `b19-r9-greedy-algorithms-opt-levels-2026-12-29.md`；`b19r9/` |

## B19-R9（2026-12-29，B19 第九轮；GAP-25/GL-11j 批 175：贪心进阶（跳跃游戏/加油站/分发饼干/区间调度/柠檬水找零/股票买卖/严格递增/分发糖果/盛水容器） 4 O 级；**CI：**B19**：in_progress/queued R1–R9；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**）
- 报告 `b19-r9-greedy-algorithms-opt-levels-2026-12-29.md`；探针 `b19r9/`（9 `.man` + README）；新 `miscompile_probes::b19_r9_greedy_algorithms_opt_levels`（9 形：24/45/36/38/21/57/31/54/49；4 O 级 stderr 空）。
- 可用：贪心跳跃（当前层可达 `end` + 下一层 `far`）；加油站（累计油量 <0 重置起点）；排序 + 双指针分发；`Vec<(i64,i64)>` 按 `.1` 结束时间冒泡排序 + 贪心选；`[i64;2]/[i64;3]` 找零计数；单次扫描股票最低价；严格递增补齐；左右两遍糖果；双指针盛水（`min(h[l],h[r])*(r-l)`）
- 注意：输入规模写死；区间调度仅 6 个活动（按 end 排序）；股票未测多次交易费用；跳跃假设总能到达末尾；未测贪心反例/大数
- 矩阵 JSON r246 + MD 批175；行数 129 不变；`miscompile_probes` **192/192**（191→192）；tests **2118**；evidence OK（131/2122/6/2116/2118）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：**B19**：in_progress/queued R1–R9；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）。
- 状态：**B19 9/40**；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B19-R10+）：GL-11j/GAP-25 批 176+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。

