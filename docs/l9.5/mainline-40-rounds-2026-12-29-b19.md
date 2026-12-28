# 主线 40 轮台账 —— B19（2026-12-29 起；Lead D441 派 `b19-mainline` 接 B18 40/40 进度）

> B19 R1–R40（GL-11j/GAP-25 批 167 起）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B14/B13 40/40；B9 clean 36/40 不变；**B19 40/40 后停手报 Lead（不自行开 B20）**。当前值只认 `status/manifest.json` + `HANDOFF.md`。**B18/B17 CI 回填只在 B19 台账/状态记，不改 B18/B17 终稿历史**。

| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门-CI） | 报告/探针 |
|---|---|---|---|---|
| B19-R15 | 2026-12-29 | **GAP-25/GL-11j 批 181：BST 与有序集合（插入/查找/中序有序/高度/合法性验证/最小最大/floor-ceil/第 k 小/范围计数/前驱后继） 4 O 级**：`b19-r15-bst-ordered-set-opt-levels-2026-12-29.md`——B1→21；B2→167；B3→37；B4→11；B5→18；B6→16；B7→43；B8→75；B9→46（9 形×4 O 级、stderr 空）；记录：数组节点池 BST（`vals`/`left`/`right` 各 16，-1 空；`meta[0]=n`、`meta[1]=root`）；迭代插入/查找/floor/ceil/pred/succ；递归中序（`&mut Vec<i64>` 收集）；递归高度/合法性（值域 `lo/hi` 边界）；`vals[cur]` 比较分支 `x < v`；查找走 `left`/`right`；矩阵 JSON `summary.r252` + MD 批 181；行数 129 不变；`miscompile_probes` **198/198**（197→198）；tests 2124；evidence OK（131/2128/6/2122/2124）；clippy 0；contract-bi PASS；**CI：**B19**：success 4 轮（R1–R4）；in_progress/queued R5–R15；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；锁 busy 全量门未跑；B19 15/40 | miscompile 198/198；clippy 0；tests 2124；evidence 131/2128/6/2122/2124；borrow 179；矩阵 129；R-12 11/11 | **CI：**B19**：success 4 轮（R1–R4）；in_progress/queued R5–R15；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；全量门未跑 | `b19-r15-bst-ordered-set-opt-levels-2026-12-29.md`；`b19r15/` |

## B19-R15（2026-12-29，B19 第十五轮；GAP-25/GL-11j 批 181：BST 与有序集合（插入/查找/中序有序/高度/合法性验证/最小最大/floor-ceil/第 k 小/范围计数/前驱后继） 4 O 级；**CI：**B19**：success 4 轮（R1–R4）；in_progress/queued R5–R15；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**）
- 报告 `b19-r15-bst-ordered-set-opt-levels-2026-12-29.md`；探针 `b19r15/`（9 `.man` + README）；新 `miscompile_probes::b19_r15_bst_ordered_set_opt_levels`（9 形：21/167/37/11/18/16/43/75/46；4 O 级 stderr 空）。
- 可用：数组节点池 BST（`vals`/`left`/`right` 各 16，-1 空；`meta[0]=n`、`meta[1]=root`）；迭代插入/查找/floor/ceil/pred/succ；递归中序（`&mut Vec<i64>` 收集）；递归高度/合法性（值域 `lo/hi` 边界）；`vals[cur]` 比较分支 `x < v`；查找走 `left`/`right`
- 注意：节点数 ≤8（池 16）；未测删除/平衡/重复键；未测退化链的迭代深度（递归高度仅 3）；floor/ceil 以 -1 表示无；未测大量随机插入
- 矩阵 JSON r252 + MD 批181；行数 129 不变；`miscompile_probes` **198/198**（197→198）；tests **2124**；evidence OK（131/2128/6/2122/2124）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：**B19**：success 4 轮（R1–R4）；in_progress/queued R5–R15；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）。
- 状态：**B19 15/40**；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B19-R16+）：GL-11j/GAP-25 批 182+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。

