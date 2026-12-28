# 主线 40 轮台账 —— B19（2026-12-29 起；Lead D441 派 `b19-mainline` 接 B18 40/40 进度）

> B19 R1–R40（GL-11j/GAP-25 批 167 起）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B14/B13 40/40；B9 clean 36/40 不变；**B19 40/40 后停手报 Lead（不自行开 B20）**。当前值只认 `status/manifest.json` + `HANDOFF.md`。**B18/B17 CI 回填只在 B19 台账/状态记，不改 B18/B17 终稿历史**。

| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门-CI） | 报告/探针 |
|---|---|---|---|---|
| B19-R36 | 2026-12-29 | **GAP-25/GL-11j 批 202：业务程序（多 struct：库存/银行账户/图书馆/订单折扣/工资加班/停车场/选课容量/投票计票/会议室分配） 4 O 级**：`b19-r36-business-programs-opt-levels-2026-12-29.md`——B1→161；B2→32；B3→33；B4→104；B5→211；B6→23；B7→32；B8→13；B9→24（9 形×4 O 级、stderr 空）；记录：struct + Vec<T> + 索引字段读写（`v[i].bal = ...`）；`&mut self` 业务方法（deposit/withdraw/borrow/return/enroll）；条件折扣；加班 1.5 倍分段计薪；计数容量表；`HashMap` 计票；按开始时间排序 + 房间结束时间贪心；`if/else` 分支；`for` 聚合；矩阵 JSON `summary.r273` + MD 批 202；行数 129 不变；`miscompile_probes` **219/219**（218→219）；tests 2145；evidence OK（131/2149/6/2143/2145）；clippy 0；contract-bi PASS；**CI：**B19**：success 27 轮（R1–R27）；in_progress/queued R28–R36；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；锁 busy 全量门未跑；B19 36/40 | miscompile 219/219；clippy 0；tests 2145；evidence 131/2149/6/2143/2145；borrow 179；矩阵 129；R-12 11/11 | **CI：**B19**：success 27 轮（R1–R27）；in_progress/queued R28–R36；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；全量门未跑 | `b19-r36-business-programs-opt-levels-2026-12-29.md`；`b19r36/` |

## B19-R36（2026-12-29，B19 第三十六轮；GAP-25/GL-11j 批 202：业务程序（多 struct：库存/银行账户/图书馆/订单折扣/工资加班/停车场/选课容量/投票计票/会议室分配） 4 O 级；**CI：**B19**：success 27 轮（R1–R27）；in_progress/queued R28–R36；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**）
- 报告 `b19-r36-business-programs-opt-levels-2026-12-29.md`；探针 `b19r36/`（9 `.man` + README）；新 `miscompile_probes::b19_r36_business_programs_opt_levels`（9 形：161/32/33/104/211/23/32/13/24；4 O 级 stderr 空）。
- 可用：struct + Vec<T> + 索引字段读写（`v[i].bal = ...`）；`&mut self` 业务方法（deposit/withdraw/borrow/return/enroll）；条件折扣；加班 1.5 倍分段计薪；计数容量表；`HashMap` 计票；按开始时间排序 + 房间结束时间贪心；`if/else` 分支；`for` 聚合
- 注意：每程序规模 3–6 条记录；整数金额/工时；未测多文件/模块化拆分（单文件）；未测持久化/输入解析/I/O；业务规则简化为固定序列；未测错误路径（余额不足等部分分支未触发）
- 矩阵 JSON r273 + MD 批202；行数 129 不变；`miscompile_probes` **219/219**（218→219）；tests **2145**；evidence OK（131/2149/6/2143/2145）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：**B19**：success 27 轮（R1–R27）；in_progress/queued R28–R36；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）。
- 状态：**B19 36/40**；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B19-R37+）：GL-11j/GAP-25 批 203+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。

