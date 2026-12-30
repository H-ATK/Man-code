# 主线 40 轮台账 —— B28（2026-12-30 起；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不再推）；B27 40/40 收口后不停直接开 B28）

> B28 R1–R40（GL-11j/GAP-25 批 525 起）；**B27 40/40 收口 `cd13b7bd`（终稿 `b27-final-2026-12-30.md`；tests 2467；miscompile 541/541；探针 280 目录/2520 `.man`；矩阵 r595）**；B24 40/40 收口 `17a52a76`（终稿 `b24-final-2026-12-30.md`）；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`（D452）；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口 `cfc68bc3`；B16 6/40（暂停时）；B15/B14/B13 40/40；B9 clean 36/40 不变；**B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批，直至用户明确叫停/真阻塞/需用户决策**。当前值只认 `status/manifest.json` + `HANDOFF.md`。**不改 19/B17–B25 已收口历史**。
> 台账双写：本文件 + 同内容备份 `docs/l9.5/mainline-40-rounds-2026-12-30-b28.backup.md`（每轮同写）+ 仓外 `Man本地文件\b28-work\ledger-backup.md`（防丢失）。
| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门/CI） | 报告/探针 |
|---|---|---|---|---|

| B28-R1 | 2026-12-30 | **GAP-25/GL-11j 批 525：四面体数 4 O 级**：`b28-r1-tetrahedral-numbers-opt-levels-2026-12-30.md`——9 形：35、220、4、96、84、180、203、151、217；矩阵 r596/批 525；`miscompile_probes` **542/542**；tests **2468**；evidence OK（131/2472/6/2466/2468）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/1；B28 1/40 | miscompile 542/542；clippy 0；tests 2468；evidence 131/2472/6/2466/2468；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r1-tetrahedral-numbers-opt-levels-2026-12-30.md`；`b28r1/` |

## B28-R1（2026-12-30，B28 第一轮；GAP-25/GL-11j 批 525：四面体数 4 O 级）
- 报告 `b28-r1-tetrahedral-numbers-opt-levels-2026-12-30.md`；探针 `b28r1/`（9 `.man` + README）；新 `miscompile_probes::b28_r1_tetrahedral_opt_levels`（9 形：35/220/4/96/84/180/203/151/217；4 O 级，逐次 stderr 空）。
- 可用：四面体数（OEIS A000292）：1,4,10,20,35,56,84,120,165,220,286,364,455,560,680,816,…；T5=35、T10=220、T20=1540→4、T30=4960→96、T50=22100→84、T100=171700→180；ΣT1..10=203、ΣT1..20→151、ΣT1..50→217。
- 矩阵 JSON r596 + MD 批525；行数 129 不变；`miscompile_probes` 541→**542/542**；tests **2468**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 1/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R2+）：批 526+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R2 | 2026-12-30 | **GAP-25/GL-11j 批 526：平方金字塔数 4 O 级**：`b28-r2-square-pyramidal-opt-levels-2026-12-30.md`——9 形：55、129、54、239、173、174、186、42、94；矩阵 r597/批 526；`miscompile_probes` **543/543**；tests **2469**；evidence OK（131/2473/6/2467/2469）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/2；B28 2/40 | miscompile 543/543；clippy 0；tests 2469；evidence 131/2473/6/2467/2469；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r2-square-pyramidal-opt-levels-2026-12-30.md`；`b28r2/` |

## B28-R2（2026-12-30，B28 第二轮；GAP-25/GL-11j 批 526：平方金字塔数 4 O 级）
- 报告 `b28-r2-square-pyramidal-opt-levels-2026-12-30.md`；探针 `b28r2/`（9 `.man` + README）；新 `miscompile_probes::b28_r2_square_pyramidal_opt_levels`（9 形：55/129/54/239/173/174/186/42/94；4 O 级，逐次 stderr 空）。
- 可用：平方金字塔数（OEIS A000330）：1,5,14,30,55,91,140,204,285,385,…；P5=55、P10=385→129、P20=2870→54、P30=9455→239、P50=42925→173、P100=338350→174；ΣP1..10→186、ΣP1..20→42、ΣP1..50→94。
- 矩阵 JSON r597 + MD 批526；行数 129 不变；`miscompile_probes` 542→**543/543**；tests **2469**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 2/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R3+）：批 527+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R3 | 2026-12-30 | **GAP-25/GL-11j 批 527：表亲素数 4 O 级**：`b28-r3-cousin-primes-opt-levels-2026-12-30.md`——9 形：9、109、41、27、203、159、192、94、103；矩阵 r598/批 527；`miscompile_probes` **544/544**；tests **2470**；evidence OK（131/2474/6/2468/2470）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/3；B28 3/40 | miscompile 544/544；clippy 0；tests 2470；evidence 131/2474/6/2468/2470；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r3-cousin-primes-opt-levels-2026-12-30.md`；`b28r3/` |

## B28-R3（2026-12-30，B28 第三轮；GAP-25/GL-11j 批 527：表亲素数 4 O 级）
- 报告 `b28-r3-cousin-primes-opt-levels-2026-12-30.md`；探针 `b28r3/`（9 `.man` + README）；新 `miscompile_probes::b28_r3_cousin_primes_opt_levels`（9 形：9/109/41/27/203/159/192/94/103；4 O 级，逐次 stderr 空）。
- 可用：表亲素数（OEIS A023200 首项）：3,7,13,19,37,43,67,79,97,103,109,127,163,193,223,229,…；≤100：9 个和 109；≤1000：41 个和→27；≤10000：203 个和→159；≤100000：1216→192 个和→94；第 10 个=103。
- 矩阵 JSON r598 + MD 批527；行数 129 不变；`miscompile_probes` 543→**544/544**；tests **2470**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 3/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R4+）：批 528+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R4 | 2026-12-30 | **GAP-25/GL-11j 批 528：半素数 4 O 级**：`b28-r4-semiprimes-opt-levels-2026-12-30.md`——9 形：34、171、43、238、65、146、26、57、87；矩阵 r599/批 528；`miscompile_probes` **545/545**；tests **2471**；evidence OK（131/2475/6/2469/2471）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/4；B28 4/40 | miscompile 545/545；clippy 0；tests 2471；evidence 131/2475/6/2469/2471；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r4-semiprimes-opt-levels-2026-12-30.md`；`b28r4/` |

## B28-R4（2026-12-30，B28 第四轮；GAP-25/GL-11j 批 528：半素数 4 O 级）
- 报告 `b28-r4-semiprimes-opt-levels-2026-12-30.md`；探针 `b28r4/`（9 `.man` + README）；新 `miscompile_probes::b28_r4_semiprimes_opt_levels`（9 形：34/171/43/238/65/146/26/57/87；4 O 级，逐次 stderr 空）。
- 可用：半素数（OEIS A001358）：4,6,9,10,14,15,21,22,25,26,33,34,35,38,39,46,49,51,55,57,58,62,65,69,74,77,82,85,86,87,…；≤100：34 个和 171；≤1000：299→43 个和→238；≤10000：2625→65 个和→146；第 10/20/30 个=26/57/87。
- 矩阵 JSON r599 + MD 批528；行数 129 不变；`miscompile_probes` 544→**545/545**；tests **2471**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 4/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R5+）：批 529+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R5 | 2026-12-30 | **GAP-25/GL-11j 批 529：实践数 4 O 级**：`b28-r5-practical-numbers-opt-levels-2026-12-30.md`——9 形：30、75、198、217、176、139、1、1、0；矩阵 r600/批 529；`miscompile_probes` **546/546**；tests **2472**；evidence OK（131/2476/6/2470/2472）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/5；B28 5/40 | miscompile 546/546；clippy 0；tests 2472；evidence 131/2476/6/2470/2472；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r5-practical-numbers-opt-levels-2026-12-30.md`；`b28r5/` |

## B28-R5（2026-12-30，B28 第五轮；GAP-25/GL-11j 批 529：实践数 4 O 级）
- 报告 `b28-r5-practical-numbers-opt-levels-2026-12-30.md`；探针 `b28r5/`（9 `.man` + README）；新 `miscompile_probes::b28_r5_practical_numbers_opt_levels`（9 形：30/75/198/217/176/139/1/1/0；4 O 级，逐次 stderr 空）。
- 可用：实践数（OEIS A005153）：1,2,4,6,8,12,16,18,20,24,28,30,32,36,40,42,48,54,56,60,…；≤100：30 个和 75；≤1000：198 个和→217；≤10000：1456→176 个和→139；prac(12)=1、prac(14)=0。
- 矩阵 JSON r600 + MD 批529；行数 129 不变；`miscompile_probes` 545→**546/546**；tests **2472**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 5/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R6+）：批 530+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R6 | 2026-12-30 | **GAP-25/GL-11j 批 530：丑数（汉明数） 4 O 级**：`b28-r6-ugly-numbers-opt-levels-2026-12-30.md`——9 形：34、234、86、35、175、85、57、54、12；矩阵 r601/批 530；`miscompile_probes` **547/547**；tests **2473**；evidence OK（131/2477/6/2471/2473）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/6；B28 6/40 | miscompile 547/547；clippy 0；tests 2473；evidence 131/2477/6/2471/2473；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r6-ugly-numbers-opt-levels-2026-12-30.md`；`b28r6/` |

## B28-R6（2026-12-30，B28 第六轮；GAP-25/GL-11j 批 530：丑数（汉明数） 4 O 级）
- 报告 `b28-r6-ugly-numbers-opt-levels-2026-12-30.md`；探针 `b28r6/`（9 `.man` + README）；新 `miscompile_probes::b28_r6_ugly_numbers_opt_levels`（9 形：34/234/86/35/175/85/57/54/12；4 O 级，逐次 stderr 空）。
- 可用：丑数/汉明数（OEIS A051037）：1,2,3,4,5,6,8,9,10,12,15,16,18,20,24,25,27,30,32,36,…；≤100：34 个和→234；≤1000：86 个和→35；≤10000：175 个和→85；≤100000：313→57 个和→54；第 10 个=12。
- 矩阵 JSON r601 + MD 批530；行数 129 不变；`miscompile_probes` 546→**547/547**；tests **2473**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 6/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R7+）：批 531+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R7 | 2026-12-30 | **GAP-25/GL-11j 批 531：旋转对称数 4 O 级**：`b28-r7-strobogrammatic-numbers-opt-levels-2026-12-30.md`——9 形：2、9、6、17、18、225、38、89、98；矩阵 r602/批 531；`miscompile_probes` **548/548**；tests **2474**；evidence OK（131/2478/6/2472/2474）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/7；B28 7/40 | miscompile 548/548；clippy 0；tests 2474；evidence 131/2478/6/2472/2474；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r7-strobogrammatic-numbers-opt-levels-2026-12-30.md`；`b28r7/` |

## B28-R7（2026-12-30，B28 第七轮；GAP-25/GL-11j 批 531：旋转对称数 4 O 级）
- 报告 `b28-r7-strobogrammatic-numbers-opt-levels-2026-12-30.md`；探针 `b28r7/`（9 `.man` + README）；新 `miscompile_probes::b28_r7_strobogrammatic_opt_levels`（9 形：2/9/6/17/18/225/38/89/98；4 O 级，逐次 stderr 空）。
- 可用：旋转对称数/中心对称数（OEIS A000787）：1,8,11,69,88,96,101,111,181,609,619,689,808,818,888,906,916,986,1001,…；≤10：2 个和 9；≤100：6 个和 17；≤1000：18 个和→225；≤10000：38 个和→89；≤100000：98 个。
- 矩阵 JSON r602 + MD 批531；行数 129 不变；`miscompile_probes` 547→**548/548**；tests **2474**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 7/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R8+）：批 532+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R8 | 2026-12-30 | **GAP-25/GL-11j 批 532：全循环素数 4 O 级**：`b28-r8-full-reptend-primes-opt-levels-2026-12-30.md`——9 形：6、16、18、22、28、96、9、103、60；矩阵 r603/批 532；`miscompile_probes` **549/549**；tests **2475**；evidence OK（131/2479/6/2473/2475）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/8；B28 8/40 | miscompile 549/549；clippy 0；tests 2475；evidence 131/2479/6/2473/2475；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r8-full-reptend-primes-opt-levels-2026-12-30.md`；`b28r8/` |

## B28-R8（2026-12-30，B28 第八轮；GAP-25/GL-11j 批 532：全循环素数 4 O 级）
- 报告 `b28-r8-full-reptend-primes-opt-levels-2026-12-30.md`；探针 `b28r8/`（9 `.man` + README）；新 `miscompile_probes::b28_r8_full_reptend_primes_opt_levels`（9 形：6/16/18/22/28/96/9/103/60；4 O 级，逐次 stderr 空）。
- 可用：1/p 循环节与全循环素数（OEIS A001913）：7,17,19,23,29,47,59,61,97,109,113,131,149,167,179,181,193,223,…；period(13)=6、period(17)=16、period(19)=18、period(23)=22、period(29)=28、period(97)=96；全循环素数 ≤100：9 个和→103；≤1000：60 个和→56。
- 矩阵 JSON r603 + MD 批532；行数 129 不变；`miscompile_probes` 548→**549/549**；tests **2475**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 8/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R9+）：批 533+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R9 | 2026-12-30 | **GAP-25/GL-11j 批 533：费马伪素数 4 O 级**：`b28-r9-fermat-pseudoprimes-base2-opt-levels-2026-12-30.md`——9 形：3、11、22、202、78、174、1、1、0；矩阵 r604/批 533；`miscompile_probes` **550/550**；tests **2476**；evidence OK（131/2480/6/2474/2476）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/9；B28 9/40 | miscompile 550/550；clippy 0；tests 2476；evidence 131/2480/6/2474/2476；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r9-fermat-pseudoprimes-base2-opt-levels-2026-12-30.md`；`b28r9/` |

## B28-R9（2026-12-30，B28 第九轮；GAP-25/GL-11j 批 533：费马伪素数 4 O 级）
- 报告 `b28-r9-fermat-pseudoprimes-base2-opt-levels-2026-12-30.md`；探针 `b28r9/`（9 `.man` + README）；新 `miscompile_probes::b28_r9_fermat_pseudoprimes_opt_levels`（9 形：3/11/22/202/78/174/1/1/0；4 O 级，逐次 stderr 空）。
- 可用：费马伪素数（底 2，OEIS A001567）：341,561,645,1105,1387,1729,1905,2047,2465,2701,2821,3277,4033,4681,6601,…；≤1000：3 个和→11；≤10000：22 个和→202；≤100000：78 个和→174；341、561 是、15 不是。
- 矩阵 JSON r604 + MD 批533；行数 129 不变；`miscompile_probes` 549→**550/550**；tests **2476**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 9/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R10+）：批 534+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R10 | 2026-12-30 | **GAP-25/GL-11j 批 534：平方三角数 4 O 级**：`b28-r10-square-triangular-numbers-opt-levels-2026-12-30.md`——9 形：1、201、89、2、37、4、126、6、27；矩阵 r605/批 534；`miscompile_probes` **551/551**；tests **2477**；evidence OK（131/2481/6/2475/2477）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/10；B28 10/40 | miscompile 551/551；clippy 0；tests 2477；evidence 131/2481/6/2475/2477；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r10-square-triangular-numbers-opt-levels-2026-12-30.md`；`b28r10/` |

## B28-R10（2026-12-30，B28 第十轮；GAP-25/GL-11j 批 534：平方三角数 4 O 级）
- 报告 `b28-r10-square-triangular-numbers-opt-levels-2026-12-30.md`；探针 `b28r10/`（9 `.man` + README）；新 `miscompile_probes::b28_r10_square_triangular_opt_levels`（9 形：1/201/89/2/37/4/126/6/27；4 O 级，逐次 stderr 空）。
- 可用：平方三角数（OEIS A001110）：1,36,1225,41616,1413721,48024900,1631432881,…；递推 a_n=34a_{n−1}−a_{n−2}+2；第 1/3/5 个=1/1225→201/1413721→89；≤100：2 个和→37；≤100000：4 个和→126；≤1e9：6 个和→27。
- 矩阵 JSON r605 + MD 批534；行数 129 不变；`miscompile_probes` 550→**551/551**；tests **2477**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 10/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- **全量 checkpoint（R10）**：`cargo test -p lanc --test miscompile_probes`（默认并行）→ **551 passed / 0 failed**（1648.25s）；B28 10/40。
- 下一步（B28-R11+）：批 535+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R11 | 2026-12-30 | **GAP-25/GL-11j 批 535：三进制回文数 4 O 级**：`b28-r11-base3-palindromes-opt-levels-2026-12-30.md`——9 形：19、208、62、230、202、243、140、215、0；矩阵 r606/批 535；`miscompile_probes` **552/552**；tests **2478**；evidence OK（131/2482/6/2476/2478）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/11；B28 11/40 | miscompile 552/552；clippy 0；tests 2478；evidence 131/2482/6/2476/2478；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r11-base3-palindromes-opt-levels-2026-12-30.md`；`b28r11/` |

## B28-R11（2026-12-30，B28 第十一轮；GAP-25/GL-11j 批 535：三进制回文数 4 O 级）
- 报告 `b28-r11-base3-palindromes-opt-levels-2026-12-30.md`；探针 `b28r11/`（9 `.man` + README）；新 `miscompile_probes::b28_r11_base3_palindromes_opt_levels`（9 形：19/208/62/230/202/243/140/215/0；4 O 级，逐次 stderr 空）。
- 可用：三进制回文数（OEIS A014190）：1,2,4,8,10,13,16,20,23,26,28,40,52,56,68,80,82,91,100,112,…；≤100：19 个和→208；≤1000：62 个和→230；≤10000：202 个和→243；≤100000：652→140 个和→215。
- 矩阵 JSON r606 + MD 批535；行数 129 不变；`miscompile_probes` 551→**552/552**；tests **2478**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 11/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R12+）：批 536+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R12 | 2026-12-30 | **GAP-25/GL-11j 批 536：哈夫曼编码 4 O 级**：`b28-r12-huffman-coding-opt-levels-2026-12-30.md`——9 形：132、102、24、210、224、246、102、173、220；矩阵 r607/批 536；`miscompile_probes` **553/553**；tests **2479**；evidence OK（131/2483/6/2477/2479）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/12；B28 12/40 | miscompile 553/553；clippy 0；tests 2479；evidence 131/2483/6/2477/2479；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r12-huffman-coding-opt-levels-2026-12-30.md`；`b28r12/` |

## B28-R12（2026-12-30，B28 第十二轮；GAP-25/GL-11j 批 536：哈夫曼编码 4 O 级）
- 报告 `b28-r12-huffman-coding-opt-levels-2026-12-30.md`；探针 `b28r12/`（9 `.man` + README）；新 `miscompile_probes::b28_r12_huffman_opt_levels`（9 形：132/102/24/210/224/246/102/173/220；4 O 级，逐次 stderr 空）。
- 可用：哈夫曼编码合并代价 = 加权路径长（=Σ合并之和）：权值 [1,1,2,3,5,8,13,21]→132；[1..8]→102；八个 1→24；[2,3,5,7,11,13,17,19]→210；[5,9,12,13,16,45]→224；[1,2,4,8,16,32,64]→246；十个 3→102；[1..10]→173；[1,1,2,3,5,8,13,21,34]→220。
- 矩阵 JSON r607 + MD 批536；行数 129 不变；`miscompile_probes` 552→**553/553**；tests **2479**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 12/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R13+）：批 537+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R13 | 2026-12-30 | **GAP-25/GL-11j 批 537：生日悖论 4 O 级**：`b28-r13-birthday-paradox-opt-levels-2026-12-30.md`——9 形：9、123、74、154、220、255、137、235、41；矩阵 r608/批 537；`miscompile_probes` **554/554**；tests **2480**；evidence OK（131/2484/6/2478/2480）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/13；B28 13/40 | miscompile 554/554；clippy 0；tests 2480；evidence 131/2484/6/2478/2480；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r13-birthday-paradox-opt-levels-2026-12-30.md`；`b28r13/` |

## B28-R13（2026-12-30，B28 第十三轮；GAP-25/GL-11j 批 537：生日悖论 4 O 级）
- 报告 `b28-r13-birthday-paradox-opt-levels-2026-12-30.md`；探针 `b28r13/`（9 `.man` + README）；新 `miscompile_probes::b28_r13_birthday_paradox_opt_levels`（9 形：9/123/74/154/220/255/137/235/41；4 O 级，逐次 stderr 空）。
- 可用：生日悖论（无碰撞概率 mod 1000000007→%256）：k=10→9、20→123、23→74（258020682 < p/2 → 首次过半）、30→154、40→220、50→255、60→137、70→235、80→41。
- 矩阵 JSON r608 + MD 批537；行数 129 不变；`miscompile_probes` 553→**554/554**；tests **2480**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 13/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R14+）：批 538+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R14 | 2026-12-30 | **GAP-25/GL-11j 批 538：三平方和表示数 4 O 级**：`b28-r14-three-squares-opt-levels-2026-12-30.md`——9 形：6、12、24、24、48、54、30、85、162；矩阵 r609/批 538；`miscompile_probes` **555/555**；tests **2481**；evidence OK（131/2485/6/2479/2481）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/14；B28 14/40 | miscompile 555/555；clippy 0；tests 2481；evidence 131/2485/6/2479/2481；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r14-three-squares-opt-levels-2026-12-30.md`；`b28r14/` |

## B28-R14（2026-12-30，B28 第十四轮；GAP-25/GL-11j 批 538：三平方和表示数 4 O 级）
- 报告 `b28-r14-three-squares-opt-levels-2026-12-30.md`；探针 `b28r14/`（9 `.man` + README）；新 `miscompile_probes::b28_r14_three_squares_opt_levels`（9 形：6/12/24/24/48/54/30/85/162；4 O 级，逐次 stderr 空）。
- 可用：三平方和表示数 r3(n)（有序、带符号）：r3(1)=6、r3(2)=12、r3(5)=24、r3(10)=24、r3(14)=48、r3(49)=54、r3(100)=30；≤100 可表示 n 共 85 个、和→162（不可表示即 4^a(8b+7) 型）。
- 矩阵 JSON r609 + MD 批538；行数 129 不变；`miscompile_probes` 554→**555/555**；tests **2481**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 14/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R15+）：批 539+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R15 | 2026-12-30 | **GAP-25/GL-11j 批 539：完全立方数 4 O 级**：`b28-r15-perfect-cubes-opt-levels-2026-12-30.md`——9 形：4、100、10、209、46、177、100、36、64；矩阵 r610/批 539；`miscompile_probes` **556/556**；tests **2482**；evidence OK（131/2486/6/2480/2482）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/15；B28 15/40 | miscompile 556/556；clippy 0；tests 2482；evidence 131/2486/6/2480/2482；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r15-perfect-cubes-opt-levels-2026-12-30.md`；`b28r15/` |

## B28-R15（2026-12-30，B28 第十五轮；GAP-25/GL-11j 批 539：完全立方数 4 O 级）
- 报告 `b28-r15-perfect-cubes-opt-levels-2026-12-30.md`；探针 `b28r15/`（9 `.man` + README）；新 `miscompile_probes::b28_r15_perfect_cubes_opt_levels`（9 形：4/100/10/209/46/177/100/36/64；4 O 级，逐次 stderr 空）。
- 可用：完全立方数：1,8,27,64,125,216,343,512,729,1000,1331,1728,…；≤100：4 个和 100；≤1000：10 个和→209；≤100000：46 个和→177；≤1e6：100 个和→36（Σk³=(n(n+1)/2)²）；100³=1000000→64。
- 矩阵 JSON r610 + MD 批539；行数 129 不变；`miscompile_probes` 555→**556/556**；tests **2482**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 15/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R16+）：批 540+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R16 | 2026-12-30 | **GAP-25/GL-11j 批 540：整数边三角形 4 O 级**：`b28-r16-integer-triangles-opt-levels-2026-12-30.md`——9 形：1、0、1、3、12、52、72、193、136；矩阵 r611/批 540；`miscompile_probes` **557/557**；tests **2483**；evidence OK（131/2487/6/2481/2483）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/16；B28 16/40 | miscompile 557/557；clippy 0；tests 2483；evidence 131/2487/6/2481/2483；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r16-integer-triangles-opt-levels-2026-12-30.md`；`b28r16/` |

## B28-R16（2026-12-30，B28 第十六轮；GAP-25/GL-11j 批 540：整数边三角形 4 O 级）
- 报告 `b28-r16-integer-triangles-opt-levels-2026-12-30.md`；探针 `b28r16/`（9 `.man` + README）；新 `miscompile_probes::b28_r16_integer_triangles_opt_levels`（9 形：1/0/1/3/12/52/72/193/136；4 O 级，逐次 stderr 空）。
- 可用：整数边三角形计数（OEIS A005044/A069905）：周长 3→1、4→0、5→1、6→1、12→3、24→12、50→52；周长≤20：72 个；≤100：7361→193；≤500：878472→136。
- 矩阵 JSON r611 + MD 批540；行数 129 不变；`miscompile_probes` 556→**557/557**；tests **2483**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 16/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R17+）：批 541+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R17 | 2026-12-30 | **GAP-25/GL-11j 批 541：数位和为素数 4 O 级**：`b28-r17-digit-sum-primes-opt-levels-2026-12-30.md`——9 形：37、136、84、132、194、35、127、114、1；矩阵 r612/批 541；`miscompile_probes` **558/558**；tests **2484**；evidence OK（131/2488/6/2482/2484）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/17；B28 17/40 | miscompile 558/558；clippy 0；tests 2484；evidence 131/2488/6/2482/2484；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r17-digit-sum-primes-opt-levels-2026-12-30.md`；`b28r17/` |

## B28-R17（2026-12-30，B28 第十七轮；GAP-25/GL-11j 批 541：数位和为素数 4 O 级）
- 报告 `b28-r17-digit-sum-primes-opt-levels-2026-12-30.md`；探针 `b28r17/`（9 `.man` + README）；新 `miscompile_probes::b28_r17_digit_sum_primes_opt_levels`（9 形：37/136/84/132/194/35/127/114/1；4 O 级，逐次 stderr 空）。
- 可用：数位和为素数（OEIS A028834）：2,3,5,7,11,12,14,16,20,21,23,25,29,30,32,34,38,41,43,47,49,50,52,56,58,61,65,67,70,74,76,83,85,89,92,94,98,…；≤100：37 个和→136；≤1000：340→84 个和→132；≤10000：3010→194 个和→35；≤100000：26751→127 个和→114；11 的位和 2 为素数。
- 矩阵 JSON r612 + MD 批541；行数 129 不变；`miscompile_probes` 557→**558/558**；tests **2484**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 17/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R18+）：批 542+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R18 | 2026-12-30 | **GAP-25/GL-11j 批 542：lcm(1..n) mod 256 4 O 级**：`b28-r18-lcm-1-to-n-opt-levels-2026-12-30.md`——9 形：1、6、60、164、216、240、176、96、192；矩阵 r613/批 542；`miscompile_probes` **559/559**；tests **2485**；evidence OK（131/2489/6/2483/2485）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/18；B28 18/40 | miscompile 559/559；clippy 0；tests 2485；evidence 131/2489/6/2483/2485；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r18-lcm-1-to-n-opt-levels-2026-12-30.md`；`b28r18/` |

## B28-R18（2026-12-30，B28 第十八轮；GAP-25/GL-11j 批 542：lcm(1..n) mod 256 4 O 级）
- 报告 `b28-r18-lcm-1-to-n-opt-levels-2026-12-30.md`；探针 `b28r18/`（9 `.man` + README）；新 `miscompile_probes::b28_r18_lcm_range_opt_levels`（9 形：1/6/60/164/216/240/176/96/192；4 O 级，逐次 stderr 空）。
- 可用：lcm(1..n) mod 256：n=1→1、3→6、5→60、7→420→164、10→2520→216、20→240、30→176、50→96、100→192。
- 矩阵 JSON r613 + MD 批542；行数 129 不变；`miscompile_probes` 558→**559/559**；tests **2485**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 18/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R19+）：批 543+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R19 | 2026-12-30 | **GAP-25/GL-11j 批 543：素数的幂和 4 O 级**：`b28-r19-prime-power-sums-opt-levels-2026-12-30.md`——9 形：226、4、99、248、171、130、61、74、191；矩阵 r614/批 543；`miscompile_probes` **560/560**；tests **2486**；evidence OK（131/2490/6/2484/2486）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/19；B28 19/40 | miscompile 560/560；clippy 0；tests 2486；evidence 131/2490/6/2484/2486；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r19-prime-power-sums-opt-levels-2026-12-30.md`；`b28r19/` |

## B28-R19（2026-12-30，B28 第十九轮；GAP-25/GL-11j 批 543：素数的幂和 4 O 级）
- 报告 `b28-r19-prime-power-sums-opt-levels-2026-12-30.md`；探针 `b28r19/`（9 `.man` + README）；新 `miscompile_probes::b28_r19_prime_power_sums_opt_levels`（9 形：226/4/99/248/171/130/61/74/191；4 O 级，逐次 stderr 空）。
- 可用：素数的幂和 mod256：Σp²：≤50→226、≤100→4、≤1000→99、≤10000→248、≤100000→171；Σp³：≤100→130、≤1000→61、≤10000→74、≤100000→191。
- 矩阵 JSON r614 + MD 批543；行数 129 不变；`miscompile_probes` 559→**560/560**；tests **2486**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 19/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R20+）：批 544+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R20 | 2026-12-30 | **GAP-25/GL-11j 批 544：项链计数 4 O 级**：`b28-r20-necklace-counting-opt-levels-2026-12-30.md`——9 形：130、108、80、36、147、208、20、46、96；矩阵 r615/批 544；`miscompile_probes` **561/561**；tests **2487**；evidence OK（131/2491/6/2485/2487）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/20；B28 20/40 | miscompile 561/561；clippy 0；tests 2487；evidence 131/2491/6/2485/2487；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r20-necklace-counting-opt-levels-2026-12-30.md`；`b28r20/` |

## B28-R20（2026-12-30，B28 第二十轮；GAP-25/GL-11j 批 544：项链计数 4 O 级）
- 报告 `b28-r20-necklace-counting-opt-levels-2026-12-30.md`；探针 `b28r20/`（9 `.man` + README）；新 `miscompile_probes::b28_r20_necklaces_opt_levels`（9 形：130/108/80/36/147/208/20/46/96；4 O 级，逐次 stderr 空）。
- 可用：项链计数（Burnside/A000031 等）：N(6,3)=130、N(10,2)=108、N(12,3)=44368→80、N(8,2)=36、N(9,3)=2195→147、N(5,4)=208、N(7,2)=20、N(10,3)=5934→46、N(12,2)=352→96。
- 矩阵 JSON r615 + MD 批544；行数 129 不变；`miscompile_probes` 560→**561/561**；tests **2487**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 20/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- **全量 checkpoint（R20）**：`cargo test -p lanc --test miscompile_probes`（默认并行）→ **561 passed / 0 failed**（1767.57s）；B28 20/40。
- 下一步（B28-R21+）：批 545+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R21 | 2026-12-30 | **GAP-25/GL-11j 批 545：反序相加 4 O 级**：`b28-r21-reverse-and-add-opt-levels-2026-12-30.md`——9 形：2、24、0、0、178、24、13、101、30；矩阵 r616/批 545；`miscompile_probes` **562/562**；tests **2488**；evidence OK（131/2492/6/2486/2488）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/21；B28 21/40 | miscompile 562/562；clippy 0；tests 2488；evidence 131/2492/6/2486/2488；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r21-reverse-and-add-opt-levels-2026-12-30.md`；`b28r21/` |

## B28-R21（2026-12-30，B28 第二十一轮；GAP-25/GL-11j 批 545：反序相加 4 O 级）
- 报告 `b28-r21-reverse-and-add-opt-levels-2026-12-30.md`；探针 `b28r21/`（9 `.man` + README）；新 `miscompile_probes::b28_r21_reverse_and_add_opt_levels`（9 形：2/24/0/0/178/24/13/101/30；4 O 级，逐次 stderr 空）。
- 可用：反序相加：19→2 步（19+91=110→121）、89→24 步、1/11→0 步；≤100 步数和→178、最大 24；≤1000 步数和（cap30）→101、30 步内未收敛 13 个（含 196）；196→30（cap）未收敛。
- 矩阵 JSON r616 + MD 批545；行数 129 不变；`miscompile_probes` 561→**562/562**；tests **2488**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 21/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R22+）：批 546+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R22 | 2026-12-30 | **GAP-25/GL-11j 批 546：公约数之和 4 O 级**：`b28-r22-gcd-sums-opt-levels-2026-12-30.md`——9 形：1、3、27、40、72、135、8、145、182；矩阵 r617/批 546；`miscompile_probes` **563/563**；tests **2489**；evidence OK（131/2493/6/2487/2489）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/22；B28 22/40 | miscompile 563/563；clippy 0；tests 2489；evidence 131/2493/6/2487/2489；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r22-gcd-sums-opt-levels-2026-12-30.md`；`b28r22/` |

## B28-R22（2026-12-30，B28 第二十二轮；GAP-25/GL-11j 批 546：公约数之和 4 O 级）
- 报告 `b28-r22-gcd-sums-opt-levels-2026-12-30.md`；探针 `b28r22/`（9 `.man` + README）；新 `miscompile_probes::b28_r22_gcd_sums_opt_levels`（9 形：1/3/27/40/72/135/8/145/182；4 O 级，逐次 stderr 空）。
- 可用：公约数之和 G(n)=Σ_{k=1..n}gcd(k,n)（=Σ_{d|n} d·φ(n/d)）：G(1)=1、G(2)=3、G(10)=27、G(12)=40、G(20)=72、G(30)=135、G(100)=520→8；Σ_{n≤100}→145、Σ_{n≤1000}→182。
- 矩阵 JSON r617 + MD 批546；行数 129 不变；`miscompile_probes` 562→**563/563**；tests **2489**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 22/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R23+）：批 547+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R23 | 2026-12-30 | **GAP-25/GL-11j 批 547：高斯整数 4 O 级**：`b28-r23-gaussian-integers-opt-levels-2026-12-30.md`——9 形：2、1、3、4、2、11、19、212、249；矩阵 r618/批 547；`miscompile_probes` **564/564**；tests **2490**；evidence OK（131/2494/6/2488/2490）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/23；B28 23/40 | miscompile 564/564；clippy 0；tests 2490；evidence 131/2494/6/2488/2490；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r23-gaussian-integers-opt-levels-2026-12-30.md`；`b28r23/` |

## B28-R23（2026-12-30，B28 第二十三轮；GAP-25/GL-11j 批 547：高斯整数 4 O 级）
- 报告 `b28-r23-gaussian-integers-opt-levels-2026-12-30.md`；探针 `b28r23/`（9 `.man` + README）；新 `miscompile_probes::b28_r23_gaussian_powers_opt_levels`（9 形：2/1/3/4/2/11/19/212/249；4 O 级，逐次 stderr 空）。
- 可用：高斯整数幂 (2+i)^n：n=1→2+i（2,1）；n=2→3+4i（3,4）；n=3→2+11i（2,11）；n=4→−7+24i→(249,24)；n=5→−38+41i→(218,41)；n=10→−237−3116i→(19,212)；n=20→(−9653287,1476984)→(217,120)；范数 5^n：5^10→249。
- 矩阵 JSON r618 + MD 批547；行数 129 不变；`miscompile_probes` 563→**564/564**；tests **2490**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 23/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R24+）：批 548+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R24 | 2026-12-30 | **GAP-25/GL-11j 批 548：阶乘和 4 O 级**：`b28-r24-factorial-sums-opt-levels-2026-12-30.md`——9 形：1、9、153、105、25、153、25、25、25；矩阵 r619/批 548；`miscompile_probes` **565/565**；tests **2491**；evidence OK（131/2495/6/2489/2491）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/24；B28 24/40 | miscompile 565/565；clippy 0；tests 2491；evidence 131/2495/6/2489/2491；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r24-factorial-sums-opt-levels-2026-12-30.md`；`b28r24/` |

## B28-R24（2026-12-30，B28 第二十四轮；GAP-25/GL-11j 批 548：阶乘和 4 O 级）
- 报告 `b28-r24-factorial-sums-opt-levels-2026-12-30.md`；探针 `b28r24/`（9 `.man` + README）；新 `miscompile_probes::b28_r24_factorial_sums_opt_levels`（9 形：1/9/153/105/25/153/25/25/25；4 O 级，逐次 stderr 空）。
- 可用：阶乘和 mod256：Σk!：n=1→1、3→9、5→153、6→105、7→25、8→153、9→25、n≥10→25（10! 含 2^8 → 0 mod256）；8!=40320→128、9!→128、10!→0。
- 矩阵 JSON r619 + MD 批548；行数 129 不变；`miscompile_probes` 564→**565/565**；tests **2491**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 24/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R25+）：批 549+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R25 | 2026-12-30 | **GAP-25/GL-11j 批 549：三素数之和 4 O 级**：`b28-r25-three-primes-opt-levels-2026-12-30.md`——9 形：1、2、1、3、2、5、9、5、30；矩阵 r620/批 549；`miscompile_probes` **566/566**；tests **2492**；evidence OK（131/2496/6/2490/2492）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/25；B28 25/40 | miscompile 566/566；clippy 0；tests 2492；evidence 131/2496/6/2490/2492；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r25-three-primes-opt-levels-2026-12-30.md`；`b28r25/` |

## B28-R25（2026-12-30，B28 第二十五轮；GAP-25/GL-11j 批 549：三素数之和 4 O 级）
- 报告 `b28-r25-three-primes-opt-levels-2026-12-30.md`；探针 `b28r25/`（9 `.man` + README）；新 `miscompile_probes::b28_r25_three_primes_opt_levels`（9 形：1/2/1/3/2/5/9/5/30；4 O 级，逐次 stderr 空）。
- 可用：三素数之和表示数（p≤q≤r）：7=2+2+3→1；9=2+2+5=3+3+3→2；10=2+3+5→1；15→3；20→2；23→5；33→9；50→5；99→30。
- 矩阵 JSON r620 + MD 批549；行数 129 不变；`miscompile_probes` 565→**566/566**；tests **2492**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 25/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R26+）：批 550+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R26 | 2026-12-30 | **GAP-25/GL-11j 批 550：二进制分拆 4 O 级**：`b28-r26-binary-partitions-opt-levels-2026-12-30.md`——9 形：1、4、14、60、166、18、100、90、89；矩阵 r621/批 550；`miscompile_probes` **567/567**；tests **2493**；evidence OK（131/2497/6/2491/2493）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/26；B28 26/40 | miscompile 567/567；clippy 0；tests 2493；evidence 131/2497/6/2491/2493；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r26-binary-partitions-opt-levels-2026-12-30.md`；`b28r26/` |

## B28-R26（2026-12-30，B28 第二十六轮；GAP-25/GL-11j 批 550：二进制分拆 4 O 级）
- 报告 `b28-r26-binary-partitions-opt-levels-2026-12-30.md`；探针 `b28r26/`（9 `.man` + README）；新 `miscompile_probes::b28_r26_binary_partitions_opt_levels`（9 形：1/4/14/60/166/18/100/90/89；4 O 级，逐次 stderr 空）。
- 可用：分拆为 2 的幂（OEIS A018819）：n=1→1,2→2,3→2,4→4,5→4,6→6,7→6,8→10,9→10,10→14,…,20→60,30→166,50→786→18,100→9828→100,200→205658→90；Σn≤100→89。
- 矩阵 JSON r621 + MD 批550；行数 129 不变；`miscompile_probes` 566→**567/567**；tests **2493**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 26/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R27+）：批 551+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R27 | 2026-12-30 | **GAP-25/GL-11j 批 551：素数末位数字 4 O 级**：`b28-r27-prime-last-digits-opt-levels-2026-12-30.md`——9 形：5、6、6、5、40、41、46、38、50；矩阵 r622/批 551；`miscompile_probes` **568/568**；tests **2494**；evidence OK（131/2498/6/2492/2494）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/27；B28 27/40 | miscompile 568/568；clippy 0；tests 2494；evidence 131/2498/6/2492/2494；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r27-prime-last-digits-opt-levels-2026-12-30.md`；`b28r27/` |

## B28-R27（2026-12-30，B28 第二十七轮；GAP-25/GL-11j 批 551：素数末位数字 4 O 级）
- 报告 `b28-r27-prime-last-digits-opt-levels-2026-12-30.md`；探针 `b28r27/`（9 `.man` + README）；新 `miscompile_probes::b28_r27_prime_last_digits_opt_levels`（9 形：5/6/6/5/40/41/46/38/50；4 O 级，逐次 stderr 空）。
- 可用：素数末位数字统计（p>5 素数末位只能是 1/3/7/9）：≤100：1→5、3→6、7→6、9→5（+2,3,5 共 25 个素数）；≤1000：40/41/46/38（+3=168）；≤10000：末位 1 共 306→50；≤100000：2387/2401/2411/2390→(83/97/107/86)。
- 矩阵 JSON r622 + MD 批551；行数 129 不变；`miscompile_probes` 567→**568/568**；tests **2494**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 27/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R28+）：批 552+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R28 | 2026-12-30 | **GAP-25/GL-11j 批 552：欧拉 φ 迭代链 4 O 级**：`b28-r28-phi-chains-opt-levels-2026-12-30.md`——9 形：0、1、3、6、9、22、3、230、216；矩阵 r623/批 552；`miscompile_probes` **569/569**；tests **2495**；evidence OK（131/2499/6/2493/2495）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/28；B28 28/40 | miscompile 569/569；clippy 0；tests 2495；evidence 131/2499/6/2493/2495；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r28-phi-chains-opt-levels-2026-12-30.md`；`b28r28/` |

## B28-R28（2026-12-30，B28 第二十八轮；GAP-25/GL-11j 批 552：欧拉 φ 迭代链 4 O 级）
- 报告 `b28-r28-phi-chains-opt-levels-2026-12-30.md`；探针 `b28r28/`（9 `.man` + README）；新 `miscompile_probes::b28_r28_phi_chains_opt_levels`（9 形：0/1/3/6/9/22/3/230/216；4 O 级，逐次 stderr 空）。
- 可用：欧拉 φ 迭代链长度：chain(1)=0、2→1、10→3（10→4→2→1）、100→6、1000→9；Σ_{n≤10}→22、最大 3；Σ≤100→230、最大 7；Σ≤1000→216、最大 10。
- 矩阵 JSON r623 + MD 批552；行数 129 不变；`miscompile_probes` 568→**569/569**；tests **2495**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 28/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R29+）：批 553+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R29 | 2026-12-30 | **GAP-25/GL-11j 批 553：连续合数段 4 O 级**：`b28-r29-consecutive-composites-opt-levels-2026-12-30.md`——9 形：5、13、7、23、13、93、35、203、63；矩阵 r624/批 553；`miscompile_probes` **570/570**；tests **2496**；evidence OK（131/2500/6/2494/2496）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/29；B28 29/40 | miscompile 570/570；clippy 0；tests 2496；evidence 131/2500/6/2494/2496；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r29-consecutive-composites-opt-levels-2026-12-30.md`；`b28r29/` |

## B28-R29（2026-12-30，B28 第二十九轮；GAP-25/GL-11j 批 553：连续合数段 4 O 级）
- 报告 `b28-r29-consecutive-composites-opt-levels-2026-12-30.md`；探针 `b28r29/`（9 `.man` + README）；新 `miscompile_probes::b28_r29_consecutive_composites_opt_levels`（9 形：5/13/7/23/13/93/35/203/63；4 O 级，逐次 stderr 空）。
- 可用：连续合数段：≤50 最长 5、13 段；≤100 最长 7、23 段；≤500 最长 13、93 段；≤1000 最长 19、166 段；≤10000 最长 35、1227→203 段（905–?）；2..1000 合数 831→63 个。
- 矩阵 JSON r624 + MD 批553；行数 129 不变；`miscompile_probes` 569→**570/570**；tests **2496**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 29/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R30+）：批 554+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R30 | 2026-12-30 | **GAP-25/GL-11j 批 554：平方数位和 4 O 级**：`b28-r30-square-digit-sums-opt-levels-2026-12-30.md`——9 形：200、31、105、46、78、63、1、9、18；矩阵 r625/批 554；`miscompile_probes` **571/571**；tests **2497**；evidence OK（131/2501/6/2495/2497）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/30；B28 30/40 | miscompile 571/571；clippy 0；tests 2497；evidence 131/2501/6/2495/2497；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r30-square-digit-sums-opt-levels-2026-12-30.md`；`b28r30/` |

## B28-R30（2026-12-30，B28 第三十轮；GAP-25/GL-11j 批 554：平方数位和 4 O 级）
- 报告 `b28-r30-square-digit-sums-opt-levels-2026-12-30.md`；探针 `b28r30/`（9 `.man` + README）；新 `miscompile_probes::b28_r30_square_digit_sums_opt_levels`（9 形：200/31/105/46/78/63/1/9/18；4 O 级，逐次 stderr 空）。
- 可用：平方数位和：Σ_{k≤100} s(k²)→200、最大 31；≤1000→105、最大 46；≤10000→78、最大 63；s(1²)=1、s(12²=144)=9、s(99²=9801)=18。
- 矩阵 JSON r625 + MD 批554；行数 129 不变；`miscompile_probes` 570→**571/571**；tests **2497**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 30/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- **全量 checkpoint（R30）**：`cargo test -p lanc --test miscompile_probes`（默认并行）→ **571 passed / 0 failed**（1842.21s）；B28 30/40。
- 下一步（B28-R31+）：批 555+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R31 | 2026-12-30 | **GAP-25/GL-11j 批 555：立方数位和 4 O 级**：`b28-r31-cube-digit-sums-opt-levels-2026-12-30.md`——9 形：122、44、163、63、189、82、1、18、36；矩阵 r626/批 555；`miscompile_probes` **572/572**；tests **2498**；evidence OK（131/2502/6/2496/2498）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/31；B28 31/40 | miscompile 572/572；clippy 0；tests 2498；evidence 131/2502/6/2496/2498；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r31-cube-digit-sums-opt-levels-2026-12-30.md`；`b28r31/` |

## B28-R31（2026-12-30，B28 第三十一轮；GAP-25/GL-11j 批 555：立方数位和 4 O 级）
- 报告 `b28-r31-cube-digit-sums-opt-levels-2026-12-30.md`；探针 `b28r31/`（9 `.man` + README）；新 `miscompile_probes::b28_r31_cube_digit_sums_opt_levels`（9 形：122/44/163/63/189/82/1/18/36；4 O 级，逐次 stderr 空）。
- 可用：立方数位和：Σ_{k≤100} s(k³)→122、最大 44；≤1000→163、最大 63；≤10000→189、最大 82；s(1)=1、s(1728)=18、s(970299)=36。
- 矩阵 JSON r626 + MD 批555；行数 129 不变；`miscompile_probes` 571→**572/572**；tests **2498**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 31/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R32+）：批 556+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R32 | 2026-12-30 | **GAP-25/GL-11j 批 556：素数倒数和 4 O 级**：`b28-r32-prime-reciprocal-sums-opt-levels-2026-12-30.md`——9 形：4、88、3、184、192、139、41、151、77；矩阵 r627/批 556；`miscompile_probes` **573/573**；tests **2499**；evidence OK（131/2503/6/2497/2499）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/32；B28 32/40 | miscompile 573/573；clippy 0；tests 2499；evidence 131/2503/6/2497/2499；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r32-prime-reciprocal-sums-opt-levels-2026-12-30.md`；`b28r32/` |

## B28-R32（2026-12-30，B28 第三十二轮；GAP-25/GL-11j 批 556：素数倒数和 4 O 级）
- 报告 `b28-r32-prime-reciprocal-sums-opt-levels-2026-12-30.md`；探针 `b28r32/`（9 `.man` + README）；新 `miscompile_probes::b28_r32_prime_reciprocal_sums_opt_levels`（9 形：4/88/3/184/192/139/41/151/77；4 O 级，逐次 stderr 空）。
- 可用：素数倒数和 mod 1e9+7（再 %256）：1/2→4、1/3→88、1/5→3、1/7→184、1/11→192、1/13→139；Σ_{p≤100}→41、Σ≤1000→151、Σ≤10000→77。
- 矩阵 JSON r627 + MD 批556；行数 129 不变；`miscompile_probes` 572→**573/573**；tests **2499**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 32/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R33+）：批 557+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R33 | 2026-12-30 | **GAP-25/GL-11j 批 557：四平方和表示数 4 O 级**：`b28-r33-four-squares-opt-levels-2026-12-30.md`——9 形：8、24、32、24、48、96、64、144、232；矩阵 r628/批 557；`miscompile_probes` **574/574**；tests **2500**；evidence OK（131/2504/6/2498/2500）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/33；B28 33/40 | miscompile 574/574；clippy 0；tests 2500；evidence 131/2504/6/2498/2500；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r33-four-squares-opt-levels-2026-12-30.md`；`b28r33/` |

## B28-R33（2026-12-30，B28 第三十三轮；GAP-25/GL-11j 批 557：四平方和表示数 4 O 级）
- 报告 `b28-r33-four-squares-opt-levels-2026-12-30.md`；探针 `b28r33/`（9 `.man` + README）；新 `miscompile_probes::b28_r33_four_squares_opt_levels`（9 形：8/24/32/24/48/96/64/144/232；4 O 级，逐次 stderr 空）。
- 可用：四平方和表示数 r4(n)=#{(a,b,c,d)∈Z⁴：a²+b²+c²+d²=n}（Jacobi 公式 8·Σ_{d|n,4∤d}d）：r4(1)=8、2→24、3→32、4→24、5→48、6→96、7→64、10→144、100→744→232；非零（四方定理）。
- 矩阵 JSON r628 + MD 批557；行数 129 不变；`miscompile_probes` 573→**574/574**；tests **2500**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 33/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R34+）：批 558+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R34 | 2026-12-30 | **GAP-25/GL-11j 批 558：三次剩余 4 O 级**：`b28-r34-cubic-residues-opt-levels-2026-12-30.md`——9 形：5、3、11、5、7、11、13、33、81；矩阵 r629/批 558；`miscompile_probes` **575/575**；tests **2501**；evidence OK（131/2505/6/2499/2501）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/34；B28 34/40 | miscompile 575/575；clippy 0；tests 2501；evidence 131/2505/6/2499/2501；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r34-cubic-residues-opt-levels-2026-12-30.md`；`b28r34/` |

## B28-R34（2026-12-30，B28 第三十四轮；GAP-25/GL-11j 批 558：三次剩余 4 O 级）
- 报告 `b28-r34-cubic-residues-opt-levels-2026-12-30.md`；探针 `b28r34/`（9 `.man` + README）；新 `miscompile_probes::b28_r34_cubic_residues_opt_levels`（9 形：5/3/11/5/7/11/13/33/81；4 O 级，逐次 stderr 空）。
- 可用：三次剩余计数（含 0）：cr(5)=5、cr(7)=3、cr(11)=11、cr(13)=5、cr(19)=7、cr(31)=11、cr(37)=13、cr(97)=33、cr(1009)=337→81；公式 (p−1)/gcd(3,p−1)+1。
- 矩阵 JSON r629 + MD 批558；行数 129 不变；`miscompile_probes` 574→**575/575**；tests **2501**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 34/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R35+）：批 559+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R35 | 2026-12-30 | **GAP-25/GL-11j 批 559：不含数字 4 的数 4 O 级**：`b28-r35-avoid-digit-4-opt-levels-2026-12-30.md`——9 形：81、63、217、223、161、167、169、127、1；矩阵 r630/批 559；`miscompile_probes` **576/576**；tests **2502**；evidence OK（131/2506/6/2500/2502）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/35；B28 35/40 | miscompile 576/576；clippy 0；tests 2502；evidence 131/2506/6/2500/2502；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r35-avoid-digit-4-opt-levels-2026-12-30.md`；`b28r35/` |

## B28-R35（2026-12-30，B28 第三十五轮；GAP-25/GL-11j 批 559：不含数字 4 的数 4 O 级）
- 报告 `b28-r35-avoid-digit-4-opt-levels-2026-12-30.md`；探针 `b28r35/`（9 `.man` + README）；新 `miscompile_probes::b28_r35_no_digit4_opt_levels`（9 形：81/63/217/223/161/167/169/127/1；4 O 级，逐次 stderr 空）。
- 可用：不含数字 4 的数（OEIS A052406 补集）：≤100：81 个和→63；≤1000：729→217 个和→223；≤10000：6561→161 个和→167；≤100000：59049→169 个和→127；14 含 4。
- 矩阵 JSON r630 + MD 批559；行数 129 不变；`miscompile_probes` 575→**576/576**；tests **2502**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 35/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R36+）：批 560+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R36 | 2026-12-30 | **GAP-25/GL-11j 批 560：恰好 k 个约数 4 O 级**：`b28-r36-exactly-k-divisors-opt-levels-2026-12-30.md`——9 形：168、11、36、3、110、180、97、48、16；矩阵 r631/批 560；`miscompile_probes` **577/577**；tests **2503**；evidence OK（131/2507/6/2501/2503）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/36；B28 36/40 | miscompile 577/577；clippy 0；tests 2503；evidence 131/2507/6/2501/2503；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r36-exactly-k-divisors-opt-levels-2026-12-30.md`；`b28r36/` |

## B28-R36（2026-12-30，B28 第三十六轮；GAP-25/GL-11j 批 560：恰好 k 个约数 4 O 级）
- 报告 `b28-r36-exactly-k-divisors-opt-levels-2026-12-30.md`；探针 `b28r36/`（9 `.man` + README）；新 `miscompile_probes::b28_r36_exactly_k_divisors_opt_levels`（9 形：168/11/36/3/110/180/97/48/16；4 O 级，逐次 stderr 空）。
- 可用：恰好 k 个正约数（≤1000 计数）：k=2（素数）168、k=3（素平方）11、k=4 292→36、k=5 3、k=6 110、k=8 180、k=12 97、k=16 48、k=24 16；k=2 时 ≤100 为 25、k=4 时 ≤100 为 32。
- 矩阵 JSON r631 + MD 批560；行数 129 不变；`miscompile_probes` 576→**577/577**；tests **2503**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 36/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R37+）：批 561+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R37 | 2026-12-30 | **GAP-25/GL-11j 批 561：数位和是平方数 4 O 级**：`b28-r37-digit-sum-perfect-squares-opt-levels-2026-12-30.md`——9 形：21、212、149、204、218、57、1、0、0；矩阵 r632/批 561；`miscompile_probes` **578/578**；tests **2504**；evidence OK（131/2508/6/2502/2504）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/37；B28 37/40 | miscompile 578/578；clippy 0；tests 2504；evidence 131/2508/6/2502/2504；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r37-digit-sum-perfect-squares-opt-levels-2026-12-30.md`；`b28r37/` |

## B28-R37（2026-12-30，B28 第三十七轮；GAP-25/GL-11j 批 561：数位和是平方数 4 O 级）
- 报告 `b28-r37-digit-sum-perfect-squares-opt-levels-2026-12-30.md`；探针 `b28r37/`（9 `.man` + README）；新 `miscompile_probes::b28_r37_digit_sum_squares_opt_levels`（9 形：21/212/149/204/218/57/1/0/0；4 O 级，逐次 stderr 空）。
- 可用：数位和为完全平方数：≤100：21 个和→212；≤1000：149 个和→204；≤10000：1242→218 个和→57；9 位和 9 是平方、2/11 位和 2 非平方。
- 矩阵 JSON r632 + MD 批561；行数 129 不变；`miscompile_probes` 577→**578/578**；tests **2504**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 37/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R38+）：批 562+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R38 | 2026-12-30 | **GAP-25/GL-11j 批 562：完全幂 4 O 级**：`b28-r38-perfect-powers-opt-levels-2026-12-30.md`——9 形：12、195、40、249、124、183、1、0、1；矩阵 r633/批 562；`miscompile_probes` **579/579**；tests **2505**；evidence OK（131/2509/6/2503/2505）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/38；B28 38/40 | miscompile 579/579；clippy 0；tests 2505；evidence 131/2509/6/2503/2505；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r38-perfect-powers-opt-levels-2026-12-30.md`；`b28r38/` |

## B28-R38（2026-12-30，B28 第三十八轮；GAP-25/GL-11j 批 562：完全幂 4 O 级）
- 报告 `b28-r38-perfect-powers-opt-levels-2026-12-30.md`；探针 `b28r38/`（9 `.man` + README）；新 `miscompile_probes::b28_r38_perfect_powers_opt_levels`（9 形：12/195/40/249/124/183/1/0/1；4 O 级，逐次 stderr 空）。
- 可用：完全幂（OEIS A001597，去重）：4,8,9,16,25,27,32,36,49,64,81,100,…；≤100：12 个和→195；≤1000：40 个和→249；≤10000：124 个和→183；64/36/8/100 是完全幂、72/12 不是。
- 矩阵 JSON r633 + MD 批562；行数 129 不变；`miscompile_probes` 578→**579/579**；tests **2505**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 38/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R39+）：批 563+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R39 | 2026-12-30 | **GAP-25/GL-11j 批 563：popcount 之和 4 O 级**：`b28-r39-sum-of-popcounts-opt-levels-2026-12-30.md`——9 形：17、63、74、101、182、3、8、1、10；矩阵 r634/批 563；`miscompile_probes` **580/580**；tests **2506**；evidence OK（131/2510/6/2504/2506）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/39；B28 39/40 | miscompile 580/580；clippy 0；tests 2506；evidence 131/2510/6/2504/2506；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r39-sum-of-popcounts-opt-levels-2026-12-30.md`；`b28r39/` |

## B28-R39（2026-12-30，B28 第三十九轮；GAP-25/GL-11j 批 563：popcount 之和 4 O 级）
- 报告 `b28-r39-sum-of-popcounts-opt-levels-2026-12-30.md`；探针 `b28r39/`（9 `.man` + README）；新 `miscompile_probes::b28_r39_sum_of_popcounts_opt_levels`（9 形：17/63/74/101/182/3/8/1/10；4 O 级，逐次 stderr 空）。
- 可用：popcount 之和：Σ_{n≤10}=17；≤100→63；≤1000→74；≤10000→101；≤100000→182；popcount(7)=3、255→8、256→1、1023→10。
- 矩阵 JSON r634 + MD 批563；行数 129 不变；`miscompile_probes` 579→**580/580**；tests **2506**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 39/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B28-R40+）：批 564+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
| B28-R40 | 2026-12-30 | **GAP-25/GL-11j 批 564：2 的幂数字和 4 O 级**：`b28-r40-digit-sums-of-powers-of-2-opt-levels-2026-12-30.md`——9 形：1、7、31、37、61、76、82、85、26；矩阵 r635/批 564；`miscompile_probes` **581/581**；tests **2507**；evidence OK（131/2511/6/2505/2507）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:05）B27 success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1（R3 linux-full；保留不 rerun）；clean 0/40；B28 40/40 | miscompile 581/581；clippy 0；tests 2507；evidence 131/2511/6/2505/2507；borrow 179；矩阵 129；R-12 11/11 | **CI（~19:05）：B27 success 29；in_progress 10；failure 1（R3 linux-full）**；全量门未跑 | `b28-r40-digit-sums-of-powers-of-2-opt-levels-2026-12-30.md`；`b28r40/`；终稿 `b28-final-2026-12-30.md` |

## B28-R40（2026-12-30，B28 第四十轮；GAP-25/GL-11j 批 564：2 的幂数字和 4 O 级）
- 报告 `b28-r40-digit-sums-of-powers-of-2-opt-levels-2026-12-30.md`；探针 `b28r40/`（9 `.man` + README）；新 `miscompile_probes::b28_r40_digit_sums_powers_of_2_opt_levels`（9 形：1/7/31/37/61/76/82/85/26；4 O 级，逐次 stderr 空）。
- 可用：2 的幂的数字和：s(2^0)=1、2^10=1024→7、2^20→31、2^30→37、2^40→61、2^50→76、2^60→82、2^62→85；Σ_{k=0..62}→26；最大 92。
- 矩阵 JSON r635 + MD 批564；行数 129 不变；`miscompile_probes` 580→**581/581**；tests **2507**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B28 40/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- **全量 checkpoint（R40）**：`cargo test -p lanc --test miscompile_probes`（默认并行）→ **581 passed / 0 failed**（1511.86s）；B28 40/40。
- 下一步（B29-R1+）：批 565+；B28 40/40 后不停、自动开 B29 40 轮，之后每 40 轮自动续下一批。
- **B28 收口轮**：R40（批 564）为 B28 第 40 轮；B28 = 40/40（R1–R40；外部主线 D470）；终稿 `b28-final-2026-12-30.md`；R10 551/0、R20 561/0、R30 571/0 已跑，R40 全量 checkpoint 见报告；不停，下一步自动开 B29 R1（批 565；矩阵 r636）。

## B28 收口（2026-12-30；B28 40/40；外部主线 D470）
- B28 = **40/40**（R1–R40；批 525–564；矩阵 r596–r635）；终稿 `docs/l9.5/b28-final-2026-12-30.md`；R40 = 批 564 2 的幂的数字和；全批由外部主线 AI 完成（D470；18:10 恢复后 R1–R40 连续）。
- 计数：tests 2467→**2507**（+40）；`miscompile_probes` 541→**581/581**（+40）；探针 280→**320 目录 / 2880 `.man`**（+40/+360）；矩阵 r595→**r635**；P-892→**P-932**；21 §1128→**§1168**；evidence 131/2511/6/2505/2507。
- 全量 checkpoint：R10 551/0；R20 561/0；R30 571/0；R40 581/0（各见报告/21）。
- **clean 0/40**（锁旧全量门未跑）；不称 clean；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；无新 IR/P0；不发布/P0 不 waiver/L2；无付费。
- 下一步（不停）：**B29 R1（批 565；矩阵 r636；P-933；21 §1169；tests 2508；miscompile 582/582；探针 321 目录/2889 `.man`）** 自动续；B29 40/40 后自动开 B30…；每 40/40 报 Lead ≤12 行并继续。

## B28 CI 回填（2026-12-30 ~22:20 查询；GitHub API；B28 R1–R40 共 40 run：52737329407–52766305749）
- **success 29**：R1–R21、R23–R30。
- **failure 1**：R22（run 52754259403；test (windows-latest)=completed/failure）（保留不 rerun；非测试断言）。
- **in_progress 10**：R31–R40（windows-latest in_progress；其余 3 job success）。
- 判读：未全绿 → **不称 clean**；全量门未跑（`ai-write.lock` 旧句柄被占，D407）→ **B28 clean 0/40**。B25/B26 CI 已全绿（success 40）；B27 success 29/in_progress 10/failure 1（R3 保留）。
