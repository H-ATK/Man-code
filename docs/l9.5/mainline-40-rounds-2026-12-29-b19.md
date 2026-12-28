# 主线 40 轮台账 —— B19（2026-12-29 起；Lead D441 派 `b19-mainline` 接 B18 40/40 进度）

> B19 R1–R40（GL-11j/GAP-25 批 167 起）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B14/B13 40/40；B9 clean 36/40 不变；**B19 40/40 后停手报 Lead（不自行开 B20）**。当前值只认 `status/manifest.json` + `HANDOFF.md`。**B18/B17 CI 回填只在 B19 台账/状态记，不改 B18/B17 终稿历史**。

| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门-CI） | 报告/探针 |
|---|---|---|---|---|
| B19-R3 | 2026-12-29 | **GAP-25/GL-11j 批 169：双指针与滑动窗口（定长窗口最大和/最短覆盖子数组/最长无重复/最多翻转最长1/移零/去重/两数和/三元组计数/偶奇划分） 4 O 级**：`b19-r3-two-pointers-sliding-window-opt-levels-2026-12-29.md`——W1→11；W2→24；W3→38；W4→6；W5→43；W6→50；W7→23；W8→6；W9→109（9 形×4 O 级、stderr 空）；记录：滑动窗口（左右指针 `l`/`r` + `while`）；定长窗口滚动和；`[bool; 8]` 判重 + `a[e] as usize`；窗口内零计数 ≤k；原地移零（交换）；有序数组去重（写指针 `w`）；有序两数和（`l`/`r` 夹逼）；三元组计数（排序后固定 i + 双指针 `cnt += r-l`）；`Vec` 分流偶/奇；矩阵 JSON `summary.r240` + MD 批 169；行数 129 不变；`miscompile_probes` **186/186**（185→186）；tests 2112；evidence OK（131/2116/6/2110/2112）；clippy 0；contract-bi PASS；**CI：**B19**：in_progress/queued R1–R3；**B18**：success 33 轮（R5–R36、R38；R24/R27 att2）；failure 保留 R1–R4（Format）；in_progress R37、R39；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；锁 busy 全量门未跑；B19 3/40 | miscompile 186/186；clippy 0；tests 2112；evidence 131/2116/6/2110/2112；borrow 179；矩阵 129；R-12 11/11 | **CI：**B19**：in_progress/queued R1–R3；**B18**：success 33 轮（R5–R36、R38；R24/R27 att2）；failure 保留 R1–R4（Format）；in_progress R37、R39；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；全量门未跑 | `b19-r3-two-pointers-sliding-window-opt-levels-2026-12-29.md`；`b19r3/` |

## B19-R3（2026-12-29，B19 第三轮；GAP-25/GL-11j 批 169：双指针与滑动窗口（定长窗口最大和/最短覆盖子数组/最长无重复/最多翻转最长1/移零/去重/两数和/三元组计数/偶奇划分） 4 O 级；**CI：**B19**：in_progress/queued R1–R3；**B18**：success 33 轮（R5–R36、R38；R24/R27 att2）；failure 保留 R1–R4（Format）；in_progress R37、R39；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**）
- 报告 `b19-r3-two-pointers-sliding-window-opt-levels-2026-12-29.md`；探针 `b19r3/`（9 `.man` + README）；新 `miscompile_probes::b19_r3_two_pointers_sliding_window_opt_levels`（9 形：11/24/38/6/43/50/23/6/109；4 O 级 stderr 空）。
- 可用：滑动窗口（左右指针 `l`/`r` + `while`）；定长窗口滚动和；`[bool; 8]` 判重 + `a[e] as usize`；窗口内零计数 ≤k；原地移零（交换）；有序数组去重（写指针 `w`）；有序两数和（`l`/`r` 夹逼）；三元组计数（排序后固定 i + 双指针 `cnt += r-l`）；`Vec` 分流偶/奇
- 注意：数组长度写死 5–8；最长无重复用 O(n²) + `[bool;8]`（值域 1..3）；三元组已排序输入；未测空窗口/全零/负目标；未测字符滑动窗口
- 矩阵 JSON r240 + MD 批169；行数 129 不变；`miscompile_probes` **186/186**（185→186）；tests **2112**；evidence OK（131/2116/6/2110/2112）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：**B19**：in_progress/queued R1–R3；**B18**：success 33 轮（R5–R36、R38；R24/R27 att2）；failure 保留 R1–R4（Format）；in_progress R37、R39；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）。
- 状态：**B19 3/40**；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B19-R4+）：GL-11j/GAP-25 批 170+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。

