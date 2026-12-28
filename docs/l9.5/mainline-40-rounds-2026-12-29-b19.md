# 主线 40 轮台账 —— B19（2026-12-29 起；Lead D441 派 `b19-mainline` 接 B18 40/40 进度）

> B19 R1–R40（GL-11j/GAP-25 批 167 起）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B14/B13 40/40；B9 clean 36/40 不变；**B19 40/40 后停手报 Lead（不自行开 B20）**。当前值只认 `status/manifest.json` + `HANDOFF.md`。**B18/B17 CI 回填只在 B19 台账/状态记，不改 B18/B17 终稿历史**。

| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门-CI） | 报告/探针 |
|---|---|---|---|---|
| B19-R20 | 2026-12-29 | **GAP-25/GL-11j 批 186：多项式运算（Horner 求值/加法/乘法/导数/积分系数/幂/综合除法/系数和/多点求值） 4 O 级**：`b19-r20-polynomials-opt-levels-2026-12-29.md`——P1→31；P2→21；P3→218；P4→43；P5→30；P6→83；P7→79；P8→102；P9→58（9 形×4 O 级、stderr 空）；记录：系数数组（低次在前）+ Horner `r = r*x + c[i]`（逆序 while）；多项式加法/卷积乘法（`r[i+j] += a[i]*b[j]`）；导数 `i*c[i]`、积分 `c[i]/(i+1)`（整除）；`(1+x)^k` 迭代乘；综合除法 `rem = rem*x + c[i]`（商/余数）；系数和 `p(1)`、交错和 `p(-1)`；多点求值；矩阵 JSON `summary.r257` + MD 批 186；行数 129 不变；`miscompile_probes` **203/203**（202→203）；tests 2129；evidence OK（131/2133/6/2127/2129）；clippy 0；contract-bi PASS；**CI：**B19**：success 8 轮（R1–R6、R8–R9）；in_progress/queued R7、R10–R20；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**R20 全量 checkpoint 203 passed/0 failed（636.48s）**；锁 busy 全量门未跑；B19 20/40 | miscompile 203/203；clippy 0；tests 2129；evidence 131/2133/6/2127/2129；borrow 179；矩阵 129；R-12 11/11 | **CI：**B19**：success 8 轮（R1–R6、R8–R9）；in_progress/queued R7、R10–R20；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；全量门未跑 | `b19-r20-polynomials-opt-levels-2026-12-29.md`；`b19r20/` |

## B19-R20（2026-12-29，B19 第二十轮；GAP-25/GL-11j 批 186：多项式运算（Horner 求值/加法/乘法/导数/积分系数/幂/综合除法/系数和/多点求值） 4 O 级；**CI：**B19**：success 8 轮（R1–R6、R8–R9）；in_progress/queued R7、R10–R20；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**）
- 报告 `b19-r20-polynomials-opt-levels-2026-12-29.md`；探针 `b19r20/`（9 `.man` + README）；新 `miscompile_probes::b19_r20_polynomials_opt_levels`（9 形：31/21/218/43/30/83/79/102/58；4 O 级 stderr 空）。
- 可用：系数数组（低次在前）+ Horner `r = r*x + c[i]`（逆序 while）；多项式加法/卷积乘法（`r[i+j] += a[i]*b[j]`）；导数 `i*c[i]`、积分 `c[i]/(i+1)`（整除）；`(1+x)^k` 迭代乘；综合除法 `rem = rem*x + c[i]`（商/余数）；系数和 `p(1)`、交错和 `p(-1)`；多点求值
- 注意：次数 ≤4、系数小整数；积分仅整除系数；负系数用 `0i64 - k` 字面量（未测试负数除）；未测多项式除法一般式/取模/有理系数；未测大次数
- 矩阵 JSON r257 + MD 批186；行数 129 不变；`miscompile_probes` **203/203**（202→203）；tests **2129**；evidence OK（131/2133/6/2127/2129）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：**B19**：success 8 轮（R1–R6、R8–R9）；in_progress/queued R7、R10–R20；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）。
- **R20 全量 checkpoint**：`cargo test -p lanc --test miscompile_probes` → **203 passed / 0 failed（636.48s）**（B18 183 → B19 203；R1–R20 全量）。
- 状态：**B19 20/40**；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B19-R21+）：GL-11j/GAP-25 批 187+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。

