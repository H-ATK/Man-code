# 主线 40 轮台账 —— B19（2026-12-29 起；Lead D441 派 `b19-mainline` 接 B18 40/40 进度）

> B19 R1–R40（GL-11j/GAP-25 批 167 起）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B14/B13 40/40；B9 clean 36/40 不变；**B19 40/40 后停手报 Lead（不自行开 B20）**。当前值只认 `status/manifest.json` + `HANDOFF.md`。**B18/B17 CI 回填只在 B19 台账/状态记，不改 B18/B17 终稿历史**。

| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门-CI） | 报告/探针 |
|---|---|---|---|---|
| B19-R17 | 2026-12-29 | **GAP-25/GL-11j 批 183：计算几何（曼哈顿/欧氏平方距离/圆内判断/矩形相交/鞋带面积/凸包单调链/点积叉积/直线侧/最近点对/点在三角形） 4 O 级**：`b19-r17-geometry-opt-levels-2026-12-29.md`——J1→95；J2→21；J3→22；J4→126；J5→48；J6→112；J7→123；J8→55；J9→123（9 形×4 O 级、stderr 空）；记录：struct Point `{ x: i64, y: i64 }` + `Vec<Point>`；`dx*dx+dy*dy` 欧氏平方；圆内 `<= r*r`；矩形重叠/包含/相切判定（严格 `<`）；鞋带公式 `x_i*y_{i+1}-x_{i+1}*y_i`（`abs/2`）；单调链凸包（按 x,y 排序 + `cross<=0` 弹栈，`Vec<Point>` 栈）；点积/叉积；`tri2` 有向面积判点在内/边上/外；矩阵 JSON `summary.r254` + MD 批 183；行数 129 不变；`miscompile_probes` **200/200**（199→200）；tests 2126；evidence OK（131/2130/6/2124/2126）；clippy 0；contract-bi PASS；**CI：**B19**：success 7 轮（R1–R6、R9）；in_progress/queued R7–R8、R10–R17；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；锁 busy 全量门未跑；B19 17/40 | miscompile 200/200；clippy 0；tests 2126；evidence 131/2130/6/2124/2126；borrow 179；矩阵 129；R-12 11/11 | **CI：**B19**：success 7 轮（R1–R6、R9）；in_progress/queued R7–R8、R10–R17；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；全量门未跑 | `b19-r17-geometry-opt-levels-2026-12-29.md`；`b19r17/` |

## B19-R17（2026-12-29，B19 第十七轮；GAP-25/GL-11j 批 183：计算几何（曼哈顿/欧氏平方距离/圆内判断/矩形相交/鞋带面积/凸包单调链/点积叉积/直线侧/最近点对/点在三角形） 4 O 级；**CI：**B19**：success 7 轮（R1–R6、R9）；in_progress/queued R7–R8、R10–R17；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**）
- 报告 `b19-r17-geometry-opt-levels-2026-12-29.md`；探针 `b19r17/`（9 `.man` + README）；新 `miscompile_probes::b19_r17_geometry_opt_levels`（9 形：95/21/22/126/48/112/123/55/123；4 O 级 stderr 空）。
- 可用：struct Point `{ x: i64, y: i64 }` + `Vec<Point>`；`dx*dx+dy*dy` 欧氏平方；圆内 `<= r*r`；矩形重叠/包含/相切判定（严格 `<`）；鞋带公式 `x_i*y_{i+1}-x_{i+1}*y_i`（`abs/2`）；单调链凸包（按 x,y 排序 + `cross<=0` 弹栈，`Vec<Point>` 栈）；点积/叉积；`tri2` 有向面积判点在内/边上/外
- 注意：坐标小整数（≤9）；未测大坐标溢出/浮点；凸包仅 5 点/单调链；未测共线重复点去重；矩形边与边平行坐标轴；未测线段相交一般式
- 矩阵 JSON r254 + MD 批183；行数 129 不变；`miscompile_probes` **200/200**（199→200）；tests **2126**；evidence OK（131/2130/6/2124/2126）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：**B19**：success 7 轮（R1–R6、R9）；in_progress/queued R7–R8、R10–R17；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）。
- 状态：**B19 17/40**；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B19-R18+）：GL-11j/GAP-25 批 184+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。

