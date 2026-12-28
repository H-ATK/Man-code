# 主线 40 轮台账 —— B16（2026-12-29 起；B15 40/40 收口后 D413 连续制）

> B16 R1 起（B16 首轮；GAP-25/GL-11j 批 84 起）。B15 终稿 `b15-final-2026-12-29.md`；B14 终稿 `b14-final-2026-12-29.md`；B13 终稿 `b13-final-2026-12-27.md`。当前值只认 `status/manifest.json` + `HANDOFF.md`。

| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门-CI） | 报告/探针 |
|---|---|---|---|---|
| B16-R1 | 2026-12-29 | **GAP-25/GL-11j 批 84：嵌套数组 2D/3D 4 O 级**：`b16-r1-nested-arrays-opt-levels-2026-12-29.md`——新探针 `b16r1/`（9 `.man` + README）+ 新 `miscompile_probes::b16_r1_nested_arrays_opt_levels`：M1→3；M2→5；M3→50；M4→21；M5→14；M6→15；M7→7；M8→6；M9→2（9 形×4 O 级、stderr 空）；记录：递归 enum+Box → E-UNSUPPORTED；矩阵 JSON `summary.r155` + MD 批 84；行数 129 不变；`miscompile_probes` 99→**100/100**；tests 2025→**2026**；evidence OK（131/2030/6/2024/2026）；clippy 0；contract-bi PASS；**CI：B15-R31/R32 新 success；R27 att2、R33–R35、R37/R38 in_progress**；锁 busy 全量门未跑；B16 1/40 | miscompile 100/100；clippy 0；tests 2026；evidence 131/2030/6/2024/2026；borrow 179；矩阵 129；R-12 11/11 | **CI：B15-R31/R32 新 success（B15 success 27 轮）；R25/R26/R27 att1 failure 保留；R27 att2、R33–R35、R37/R38 in_progress**；全量门未跑 | `b16-r1-nested-arrays-opt-levels-2026-12-29.md`；`b16r1/` |

## B16-R1（2026-12-29，B16 首轮；GAP-25/GL-11j 批 84：嵌套数组 2D/3D 4 O 级；**CI：B15-R31/R32 success**）
- 报告 `b16-r1-nested-arrays-opt-levels-2026-12-29.md`；探针 `b16r1/`（9 `.man` + README）；新 `miscompile_probes::b16_r1_nested_arrays_opt_levels`（9 形：3/5/50/21/14/15/7/6/2；4 O 级 stderr 空）。
- 可用：`[[i64;2];2]`/`[[[i64;2];2];2]`、`m[i][j]` 读写、for-in 行求和、bool 2D、`fn diag(m: [[i64;2];2]) i64`（另验 16）。**限制：递归 enum+Box → E-UNSUPPORTED**。
- **CI**：**B15-R31 `4269cec7`、R32 `67a57a7b` 新 success**（B15 success 27 轮）；R27 att2、R33–R35、R37/R38 in_progress。
- 矩阵 JSON r155 + MD 批84；行数 129 不变；`miscompile_probes` 99→**100/100**；tests 2025→**2026**；evidence OK（131/2030/6/2024/2026）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- 状态：**B16 1/40**（D413 连续制）；B15 40/40 收口（clean 0/40）；B13 40/40 自停（clean 0/40）；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B16-R2+）：回填 CI；锁窗口全量门；GL-11j 批 85+；SL-2 一般 borrow（待 Lead）；Lead/task-147 verify（§9-7）；23 章/文档同步。
| B16-R2 | 2026-12-29 | **GAP-25/GL-11j 批 85：tuple 数组/解构/交换 4 O 级**：`b16-r2-tuple-arrays-opt-levels-2026-12-29.md`——新探针 `b16r2/`（9 `.man` + README）+ 新 `miscompile_probes::b16_r2_tuple_arrays_opt_levels`：T1→34；T2→7；T3→66；T4→21；T5→65（321&0xFF）；T6→23；T7→56；T8→89；T9→98（9 形×4 O 级、stderr 空）；记录：`let (a,b)=t` 解构；`[(i64,i64);2]` 数组；`t.1.0` 嵌套；矩阵 JSON `summary.r156` + MD 批 85；行数 129 不变；`miscompile_probes` 100→**101/101**；tests 2026→**2027**；evidence OK（131/2031/6/2025/2027）；clippy 0；contract-bi PASS；**CI：B15-R33 新 success（B15 success 28 轮）；R27 att2、R34/R35、R37/R38、B16-R1 in_progress**；锁 busy 全量门未跑；B16 2/40 | miscompile 101/101；clippy 0；tests 2027；evidence 131/2031/6/2025/2027；borrow 179；矩阵 129；R-12 11/11 | **CI：B15-R33 新 success；B15 success 28 轮；R25/R26/R27 att1 failure 保留；R27 att2、R34/R35、R37/R38、B16-R1 in_progress**；全量门未跑 | `b16-r2-tuple-arrays-opt-levels-2026-12-29.md`；`b16r2/` |

## B16-R2（2026-12-29，B16 第二轮；GAP-25/GL-11j 批 85：tuple 数组/解构/交换 4 O 级；**CI：B15-R33 success**）
- 报告 `b16-r2-tuple-arrays-opt-levels-2026-12-29.md`；探针 `b16r2/`（9 `.man` + README）；新 `miscompile_probes::b16_r2_tuple_arrays_opt_levels`（9 形：34/7/66/21/65/23/56/89/98；4 O 级 stderr 空）。
- 可用：`let (a,b)=t` 解构；`[(i64,i64);2]` 数组/下标/赋值/for-in；3-tuple；嵌套 tuple `t.1.0`；struct tuple 字段；fn 返回 tuple。
- **CI**：**B15-R33 `f01cec7e` 新 success**（B15 success 28 轮）；R27 att2、R34/R35、R37/R38、B16-R1 in_progress。
- 矩阵 JSON r156 + MD 批85；行数 129 不变；`miscompile_probes` 100→**101/101**；tests 2026→**2027**；evidence OK（131/2031/6/2025/2027）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- 状态：**B16 2/40**（B15 40/40 收口；D413 连续制）；B13 40/40 自停（clean 0/40）；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B16-R3+）：回填 CI；锁窗口全量门；GL-11j 批 86+；SL-2 一般 borrow（待 Lead）；Lead/task-147 verify（§9-7）；23 章/文档同步。
| B16-R3 | 2026-12-29 | **GAP-25/GL-11j 批 86：比较运算符与布尔组合/优先级 4 O 级**：`b16-r3-cmp-bool-opt-levels-2026-12-29.md`——新探针 `b16r3/`（9 `.man` + README）+ 新 `miscompile_probes::b16_r3_cmp_bool_opt_levels`：C1→1；C2→1；C3→1；C4→1；C5→1；C6→1；C7→1；C8→3；C9→1（9 形×4 O 级、stderr 空）；记录：`&&` 优先级高于 `||`（C7 判别）；矩阵 JSON `summary.r157` + MD 批 86；行数 129 不变；`miscompile_probes` 101→**102/102**；tests 2027→**2028**；evidence OK（131/2032/6/2026/2028）；clippy 0；contract-bi PASS；CI 未变（B15 28 轮 success；R27 att2、R34/R35、R37/R38、B16-R1–R2 in_progress）；锁 busy 全量门未跑；B16 3/40 | miscompile 102/102；clippy 0；tests 2028；evidence 131/2032/6/2026/2028；borrow 179；矩阵 129；R-12 11/11 | **CI：B15 success 28 轮；R25/R26/R27 att1 failure 保留；R27 att2、R34/R35、R37/R38、B16-R1–R2 in_progress**；全量门未跑 | `b16-r3-cmp-bool-opt-levels-2026-12-29.md`；`b16r3/` |

## B16-R3（2026-12-29，B16 第三轮；GAP-25/GL-11j 批 86：比较/布尔组合/优先级 4 O 级）
- 报告 `b16-r3-cmp-bool-opt-levels-2026-12-29.md`；探针 `b16r3/`（9 `.man` + README）；新 `miscompile_probes::b16_r3_cmp_bool_opt_levels`（9 形：1/1/1/1/1/1/1/3/1；4 O 级 stderr 空）。
- 可用：`<=`、`>=`、`!=`、`!`、`&&`/`||` 组合、`&&` 优先于 `||`、while `&&` 条件。
- 矩阵 JSON r157 + MD 批86；行数 129 不变；`miscompile_probes` 101→**102/102**；tests 2027→**2028**；evidence OK（131/2032/6/2026/2028）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：未变（B15 28 轮 success；R27 att2、R34/R35、R37/R38、B16-R1–R2 in_progress）。
- 状态：**B16 3/40**（D413 连续制）；B15 40/40 收口；B13 40/40 自停；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B16-R4+）：回填 CI；锁窗口全量门；GL-11j 批 87+；SL-2（待 Lead）；§9-7 verify；23 章同步。
- **CI 补记（R3 后）**：**B15-R34 `ec65837a` → success（B15 success 29 轮）**；in_progress B15-R27 att2、R35、R37/R38、B16-R1–R2；B16-R3 queued。
| B16-R4 | 2026-12-29 | **GAP-25/GL-11j 批 87：早返回/嵌套循环 break/continue 4 O 级**：`b16-r4-early-return-loops-opt-levels-2026-12-29.md`——新探针 `b16r4/`（9 `.man` + README）+ 新 `miscompile_probes::b16_r4_early_return_loops_opt_levels`：E1→4；E2→50；E3→12；E4→8；E5b→8；E7→6；E8→9；E10→9；E11→12（9 形×4 O 级、stderr 空）；记录：早返回/嵌套 break/continue；`for _i in`；首次运行瞬态 lld-link permission denied（lanc-30152；同 R18/R34）重跑全过；矩阵 JSON `summary.r158` + MD 批 87；行数 129 不变；`miscompile_probes` 102→**103/103**；tests 2028→**2029**；evidence OK（131/2033/6/2027/2029）；clippy 0；contract-bi PASS；**CI：B15-R27 att2 新 success（R25/R26/R27 att2 均 success；B15 success 30 轮）；R35、R37/R38、B16-R1–R3 in_progress**；锁 busy 全量门未跑；B16 4/40 | miscompile 103/103；clippy 0；tests 2029；evidence 131/2033/6/2027/2029；borrow 179；矩阵 129；R-12 11/11 | **CI：B15-R27 att2 success（B15 success 30 轮）；R25/R26/R27 att1 failure 保留；R35、R37/R38、B16-R1–R3 in_progress**；全量门未跑 | `b16-r4-early-return-loops-opt-levels-2026-12-29.md`；`b16r4/` |

## B16-R4（2026-12-29，B16 第四轮；GAP-25/GL-11j 批 87：早返回/嵌套循环 break/continue 4 O 级；**CI：B15-R27 att2 success**；瞬态 lld-link）
- 报告 `b16-r4-early-return-loops-opt-levels-2026-12-29.md`；探针 `b16r4/`（9 `.man` + README）；新 `miscompile_probes::b16_r4_early_return_loops_opt_levels`（9 形：4/50/12/8/8/6/9/9/12；4 O 级 stderr 空）。
- 可用：while/for/嵌套循环内 return 早返回；内层 break/continue；`for _i in`；外层 break 标志变量（E9 另验 4）。
- **瞬态**：首次运行 lld-link permission denied（`lanc-30152`；同 R18/R34）→ 重跑 24.06s 全过；非错编译；不登记 FN/P0。
- **CI**：**B15-R27 `6799493c` att2 → success**（R25/R26/R27 att2 均 success；**B15 success 30 轮**：R2–R5、R7–R9、R11–R21、R23–R27、R28–R34）；R35、R37/R38、B16-R1–R3 in_progress。
- 矩阵 JSON r158 + MD 批87；行数 129 不变；`miscompile_probes` 102→**103/103**；tests **2029**；evidence OK（131/2033/6/2027/2029）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- 状态：**B16 4/40**（D413 连续制）；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B16-R5+）：回填 CI；锁窗口全量门；GL-11j 批 88+；SL-2（待 Lead）；§9-7 verify；23 章同步。
| B16-R5 | 2026-12-29 | **GAP-25/GL-11j 批 88：有符号除法/取余/负数运算 4 O 级**：`b16-r5-signed-arith-opt-levels-2026-12-29.md`——新探针 `b16r5/`（9 `.man` + README）+ 新 `miscompile_probes::b16_r5_signed_arith_opt_levels`：D1→7；D2→9；D3→7；D4→3；D5→5；D6→7；D7→15；D8→1；D9→8（9 形×4 O 级、stderr 空）；记录：除法向零截断；`%` 符号随被除数（-7%2=-1；-7%-2=-1）；未测 MIN/-1 与除零；矩阵 JSON `summary.r159` + MD 批 88；行数 129 不变；`miscompile_probes` 103→**104/104**；tests 2029→**2030**；evidence OK（131/2034/6/2028/2030）；clippy 0；contract-bi PASS；CI 未变（B15 30 轮 success；R35、R37/R38、B16-R1–R4 in_progress）；锁 busy 全量门未跑；B16 5/40 | miscompile 104/104；clippy 0；tests 2030；evidence 131/2034/6/2028/2030；borrow 179；矩阵 129；R-12 11/11 | **CI：B15 success 30 轮；R25/R26/R27 att1 failure 保留；R35、R37/R38、B16-R1–R4 in_progress**；全量门未跑 | `b16-r5-signed-arith-opt-levels-2026-12-29.md`；`b16r5/` |

## B16-R5（2026-12-29，B16 第五轮；GAP-25/GL-11j 批 88：有符号除法/取余/负数运算 4 O 级）
- 报告 `b16-r5-signed-arith-opt-levels-2026-12-29.md`；探针 `b16r5/`（9 `.man` + README）；新 `miscompile_probes::b16_r5_signed_arith_opt_levels`（9 形：7/9/7/3/5/7/15/1/8；4 O 级 stderr 空）。
- 记录：除法向零截断；`%` 符号随被除数（-7%2=-1、-7%-2=-1、-9%3=0）；负数运算正常；未测 MIN/-1 溢出与除零。
- 矩阵 JSON r159 + MD 批88；行数 129 不变；`miscompile_probes` 103→**104/104**；tests **2030**；evidence OK（131/2034/6/2028/2030）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：未变——B15 30 轮 success；R35、R37/R38、B16-R1–R4 in_progress。
- 状态：**B16 5/40**（D413 连续制）；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B16-R6+）：回填 CI；锁窗口全量门；GL-11j 批 89+；SL-2（待 Lead）；§9-7 verify；23 章同步。
| B16-R6 | 2026-12-29 | **GAP-25/GL-11j 批 89：容器嵌套组合 4 O 级**：`b16-r6-nested-containers-opt-levels-2026-12-29.md`——新探针 `b16r6/`（9 `.man` + README）+ 新 `miscompile_probes::b16_r6_nested_containers_opt_levels`：V1→10；V2→20；V3→10；V4→25；V7→1；W2→23；W3→10；W4→105；W5→15（9 形×4 O 级、stderr 空）；记录：`Vec<Vec<i64>>`/`Vec<(String,i64)>`/`Vec<Box<i64>>` → E-UNSUPPORTED；`Option<Option<i64>>`/`Result<Option<i64>,i64>` → E-INFER-AMBIGUOUS；矩阵 JSON `summary.r160` + MD 批 89；行数 129 不变；`miscompile_probes` 104→**105/105**；tests 2030→**2031**；evidence OK（131/2035/6/2029/2031）；clippy 0；contract-bi PASS；CI 未变（B15 30 轮 success；R35、R37/R38、B16-R1–R5 in_progress）；锁 busy 全量门未跑；B16 6/40；**用户指示本轮后暂停，自动续轮暂停** | miscompile 105/105；clippy 0；tests 2031；evidence 131/2035/6/2029/2031；borrow 179；矩阵 129；R-12 11/11 | **CI：B15 success 30 轮；R25/R26/R27 att1 failure 保留；R35、R37/R38、B16-R1–R5 in_progress**；全量门未跑 | `b16-r6-nested-containers-opt-levels-2026-12-29.md`；`b16r6/` |

## B16-R6（2026-12-29，B16 第六轮；GAP-25/GL-11j 批 89：容器嵌套组合 4 O 级；**本轮后暂停（用户指示）**）
- 报告 `b16-r6-nested-containers-opt-levels-2026-12-29.md`；探针 `b16r6/`（9 `.man` + README）；新 `miscompile_probes::b16_r6_nested_containers_opt_levels`（9 形：10/20/10/25/1/23/10/105/15；4 O 级 stderr 空）。
- 可用：Vec<Option<i64>>、Option<Vec<i64>>、Vec<(i64,i64)>、Option<(i64,i64)>、Result<Vec<i64>,i64>、Result<(i64,i64),i64>、Vec<Result<i64,i64>>、Option<Vec<(i64,i64)>>；vec_pop→Option<i64>。
- 限制：Vec<Vec<i64>> for-in → E-UNSUPPORTED（非 Copy）；Vec<(String,i64)>/Vec<Box<i64>> → E-UNSUPPORTED；Option<Option<i64>>/Result<Option<i64>,i64> → E-INFER-AMBIGUOUS。
- 矩阵 JSON r160 + MD 批89；行数 129 不变；`miscompile_probes` 104→**105/105**；tests **2031**；evidence OK（131/2035/6/2029/2031）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：未变——B15 30 轮 success；R35、R37/R38、B16-R1–R5 in_progress；B16-R6 queued。
- 状态：**B16 6/40**（D413 连续制）；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- **暂停（用户 2026-12-28 21:43：“本轮结束后先暂停”）**：B16-R6 收口后暂停自动续轮；goal 保持 active（不 complete）；恢复时从 B16-R7（批 90+）起：回填 CI、锁窗口全量门、GL-11j 批 90+、SL-2、§9-7 verify、23 章同步。
