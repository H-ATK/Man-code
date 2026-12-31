# 主线 40 轮台账 —— B32（2026-12-31 起；b29-takeover 接管唯一 core writer（D473；旧主线停手不写；b25-takeover 暂停）；B31 40/40 收口后不停直接开 B32）

> B32 R1–R40（GL-11j/GAP-25 批 685 起）；**B31 40/40 收口 `47a995d9`（终稿 `b31-final-2026-12-31.md`；tests 2627；miscompile 701/701；探针 440 目录/3960 `.man`；矩阵 r755）**；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口 `cfc68bc3`；B16 6/40（暂停时）；B15/B14/B13 40/40；B9 clean 36/40 不变；**B32 40/40 后不停、自动开 B33 40 轮，之后每 40 轮自动续下一批，直至用户明确叫停/真阻塞/需用户决策**。当前值只认 `status/manifest.json` + `HANDOFF.md`。**不改 19/B17–B28 已收口历史**。
> 台账双写：本文件 + 同内容备份 `docs/l9.5/mainline-40-rounds-2026-12-31-b32.backup.md`（每轮同写）+ 仓外 `Man本地文件\b32-work\ledger-backup.md`（防丢失）。
| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门/CI） | 报告/探针 |
|---|---|---|---|---|

| B32-R1 | 2026-12-31 | **GAP-25/GL-11j 批 685：四次方和 Σk⁴ 4 O 级**：`b32-r1-fourth-power-sums-opt-levels-2026-12-31.md`——9 形：245、234、105、146、164、218、52、104、4；矩阵 r756/批 685；`miscompile_probes` **702/702**；tests **2628**；evidence OK（131/2632/6/2626/2628）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~00:00）B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；clean 0/1；B32 1/40 | miscompile 702/702；clippy 0；tests 2628；evidence 131/2632/6/2626/2628；borrow 179；矩阵 129；R-12 11/11 | **CI（~00:00）：B27 success 29；in_progress 10；failure 1（R3 linux-full）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）**；全量门未跑 | `b32-r1-fourth-power-sums-opt-levels-2026-12-31.md`；`b32r1/` |

## B32-R1（2026-12-31，B32 一轮；GAP-25/GL-11j 批 685：四次方和 Σk⁴ 4 O 级）
- 报告 `b32-r1-fourth-power-sums-opt-levels-2026-12-31.md`；探针 `b32r1/`（9 `.man` + README）；新 `miscompile_probes::b32_r1_fourth_power_sums_opt_levels`（9 形：245/234/105/146/164/218/52/104/4；4 O 级，逐次 stderr 空）。
- 可用：四次方和 Σk⁴：n=10→245、n=20→234、n=50→105、n=100→146、n=200→164、n=500→218、n=1000→52、n=2000→104、n=5000→4 可用。
- 矩阵 JSON r756 + MD 批685；行数 129 不变；`miscompile_probes` 701→**702/702**；tests **2628**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B32 1/40**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；b29-takeover 接管唯一 core writer（D473；旧主线停手不写；b25-takeover 暂停）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B32-R2+）：批 686+；B32 40/40 后不停、自动开 B33 40 轮，之后每 40 轮自动续下一批。
| B32-R2 | 2026-12-31 | **GAP-25/GL-11j 批 686：五次方和 Σk⁵ 4 O 级**：`b32-r2-fifth-power-sums-opt-levels-2026-12-31.md`——9 形：153、244、81、212、80、180、208、64、80；矩阵 r757/批 686；`miscompile_probes` **703/703**；tests **2629**；evidence OK（131/2633/6/2627/2629）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~00:00）B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；clean 0/2；B32 2/40 | miscompile 703/703；clippy 0；tests 2629；evidence 131/2633/6/2627/2629；borrow 179；矩阵 129；R-12 11/11 | **CI（~00:00）：B27 success 29；in_progress 10；failure 1（R3 linux-full）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）**；全量门未跑 | `b32-r2-fifth-power-sums-opt-levels-2026-12-31.md`；`b32r2/` |

## B32-R2（2026-12-31，B32 二轮；GAP-25/GL-11j 批 686：五次方和 Σk⁵ 4 O 级）
- 报告 `b32-r2-fifth-power-sums-opt-levels-2026-12-31.md`；探针 `b32r2/`（9 `.man` + README）；新 `miscompile_probes::b32_r2_fifth_power_sums_opt_levels`（9 形：153/244/81/212/80/180/208/64/80；4 O 级，逐次 stderr 空）。
- 可用：五次方和 Σk⁵：n=10→153、n=20→244、n=50→81、n=100→212、n=200→80、n=500→180、n=1000→208、n=2000→64、n=5000→80 可用。
- 矩阵 JSON r757 + MD 批686；行数 129 不变；`miscompile_probes` 702→**703/703**；tests **2629**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B32 2/40**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；b29-takeover 接管唯一 core writer（D473；旧主线停手不写；b25-takeover 暂停）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B32-R3+）：批 687+；B32 40/40 后不停、自动开 B33 40 轮，之后每 40 轮自动续下一批。
