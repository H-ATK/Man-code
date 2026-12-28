# 主线 40 轮台账 —— B19（2026-12-29 起；Lead D441 派 `b19-mainline` 接 B18 40/40 进度）

> B19 R1–R40（GL-11j/GAP-25 批 167 起）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B14/B13 40/40；B9 clean 36/40 不变；**B19 40/40 后停手报 Lead（不自行开 B20）**。当前值只认 `status/manifest.json` + `HANDOFF.md`。**B18/B17 CI 回填只在 B19 台账/状态记，不改 B18/B17 终稿历史**。

| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门-CI） | 报告/探针 |
|---|---|---|---|---|
| B19-R2 | 2026-12-29 | **GAP-25/GL-11j 批 168：前缀和与差分（区间和/前缀计数/前缀最值/差分区间加/二维前缀和/零和最长段/最低前缀） 4 O 级**：`b19-r2-prefix-sums-difference-opt-levels-2026-12-29.md`——A1→70；A2→110；A3→50；A4→23；A5→25；A6→216；A7→188；A8→63；A9→27（9 形×4 O 级、stderr 空）；记录：前缀数组 `[i64; n+1]`（`pre[i+1] = pre[i] + a[i]`）；`pre[r] - pre[l]` 区间和；2D 前缀和 `[[i64;4];4]` 容斥（`p[i][j] + p[i+1][j] + p[i][j+1] - p[i][j]`）；差分数组区间加（`d[l]+=v; d[r]-=v`）；前缀计数；前缀最值递增计数；零和最长段；最低前缀/最大回撤；矩阵 JSON `summary.r239` + MD 批 168；行数 129 不变；`miscompile_probes` **185/185**（184→185）；tests 2111；evidence OK（131/2115/6/2109/2111）；clippy 0；contract-bi PASS；**CI：**B19**：in_progress/queued R1–R2；**B18**：success 32 轮（R5–R36；R24/R27 att2）；failure 保留 R1–R4（Format）；in_progress R37–R39；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；锁 busy 全量门未跑；B19 2/40 | miscompile 185/185；clippy 0；tests 2111；evidence 131/2115/6/2109/2111；borrow 179；矩阵 129；R-12 11/11 | **CI：**B19**：in_progress/queued R1–R2；**B18**：success 32 轮（R5–R36；R24/R27 att2）；failure 保留 R1–R4（Format）；in_progress R37–R39；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；全量门未跑 | `b19-r2-prefix-sums-difference-opt-levels-2026-12-29.md`；`b19r2/` |

## B19-R2（2026-12-29，B19 第二轮；GAP-25/GL-11j 批 168：前缀和与差分（区间和/前缀计数/前缀最值/差分区间加/二维前缀和/零和最长段/最低前缀） 4 O 级；**CI：**B19**：in_progress/queued R1–R2；**B18**：success 32 轮（R5–R36；R24/R27 att2）；failure 保留 R1–R4（Format）；in_progress R37–R39；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**）
- 报告 `b19-r2-prefix-sums-difference-opt-levels-2026-12-29.md`；探针 `b19r2/`（9 `.man` + README）；新 `miscompile_probes::b19_r2_prefix_sums_difference_opt_levels`（9 形：70/110/50/23/25/216/188/63/27；4 O 级 stderr 空）。
- 可用：前缀数组 `[i64; n+1]`（`pre[i+1] = pre[i] + a[i]`）；`pre[r] - pre[l]` 区间和；2D 前缀和 `[[i64;4];4]` 容斥（`p[i][j] + p[i+1][j] + p[i][j+1] - p[i][j]`）；差分数组区间加（`d[l]+=v; d[r]-=v`）；前缀计数；前缀最值递增计数；零和最长段；最低前缀/最大回撤
- 注意：数组长度写死（5–7）；未测大 n 溢出；二维前缀和 3×3；未测负数差分边界以外情况；未测多组查询 I/O；区间下标为 usize 右开
- 矩阵 JSON r239 + MD 批168；行数 129 不变；`miscompile_probes` **185/185**（184→185）；tests **2111**；evidence OK（131/2115/6/2109/2111）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：**B19**：in_progress/queued R1–R2；**B18**：success 32 轮（R5–R36；R24/R27 att2）；failure 保留 R1–R4（Format）；in_progress R37–R39；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）。
- 状态：**B19 2/40**；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B19-R3+）：GL-11j/GAP-25 批 169+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。

