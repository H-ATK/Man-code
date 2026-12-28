# 主线 40 轮台账 —— B19（2026-12-29 起；Lead D441 派 `b19-mainline` 接 B18 40/40 进度）

> B19 R1–R40（GL-11j/GAP-25 批 167 起）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B14/B13 40/40；B9 clean 36/40 不变；**B19 40/40 后停手报 Lead（不自行开 B20）**。当前值只认 `status/manifest.json` + `HANDOFF.md`。**B18/B17 CI 回填只在 B19 台账/状态记，不改 B18/B17 终稿历史**。

| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门-CI） | 报告/探针 |
|---|---|---|---|---|
| B19-R13 | 2026-12-29 | **GAP-25/GL-11j 批 179：链表模拟（数组 next：反转/合并有序/中间节点/环检测/删倒数第 k/删值/相交/奇偶重排/回文） 4 O 级**：`b19-r13-linked-list-via-arrays-opt-levels-2026-12-29.md`——L1→35；L2→33；L3→60；L4→11；L5→114；L6→124；L7→82；L8→117；L9→11（9 形×4 O 级、stderr 空）；记录：数组 `vals` + `next`（-1 结尾）模拟链表；`prev`/`cur`/`nxt` 原地反转 `next`；双指针合并；快慢指针找中点；Floyd 判环 + 入口（`p`/`q` 同步）；长度对齐找交点；`next[prev] = next[cur]` 删节点；奇偶下标两遍拼接；`Vec<i64>` 收集做回文；矩阵 JSON `summary.r250` + MD 批 179；行数 129 不变；`miscompile_probes` **196/196**（195→196）；tests 2122；evidence OK（131/2126/6/2120/2122）；clippy 0；contract-bi PASS；**CI：**B19**：success 2 轮（R1–R2）；in_progress/queued R3–R13；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；锁 busy 全量门未跑；B19 13/40 | miscompile 196/196；clippy 0；tests 2122；evidence 131/2126/6/2120/2122；borrow 179；矩阵 129；R-12 11/11 | **CI：**B19**：success 2 轮（R1–R2）；in_progress/queued R3–R13；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；全量门未跑 | `b19-r13-linked-list-via-arrays-opt-levels-2026-12-29.md`；`b19r13/` |

## B19-R13（2026-12-29，B19 第十三轮；GAP-25/GL-11j 批 179：链表模拟（数组 next：反转/合并有序/中间节点/环检测/删倒数第 k/删值/相交/奇偶重排/回文） 4 O 级；**CI：**B19**：success 2 轮（R1–R2）；in_progress/queued R3–R13；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**）
- 报告 `b19-r13-linked-list-via-arrays-opt-levels-2026-12-29.md`；探针 `b19r13/`（9 `.man` + README）；新 `miscompile_probes::b19_r13_linked_list_via_arrays_opt_levels`（9 形：35/33/60/11/114/124/82/117/11；4 O 级 stderr 空）。
- 可用：数组 `vals` + `next`（-1 结尾）模拟链表；`prev`/`cur`/`nxt` 原地反转 `next`；双指针合并；快慢指针找中点；Floyd 判环 + 入口（`p`/`q` 同步）；长度对齐找交点；`next[prev] = next[cur]` 删节点；奇偶下标两遍拼接；`Vec<i64>` 收集做回文
- 注意：节点数写死 4–8；节点池下标手写；未测真实堆分配/Box 链表；未测环形链表入口长链；交点测试共享同一节点池；未测重复删除链
- 矩阵 JSON r250 + MD 批179；行数 129 不变；`miscompile_probes` **196/196**（195→196）；tests **2122**；evidence OK（131/2126/6/2120/2122）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：**B19**：success 2 轮（R1–R2）；in_progress/queued R3–R13；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）。
- 状态：**B19 13/40**；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B19-R14+）：GL-11j/GAP-25 批 180+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。

