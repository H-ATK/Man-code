# 主线 40 轮台账 —— B26（2026-12-30 起；b25-takeover 唯一 core writer 连续制；B25 40/40 收口后不停直接开 B26）

> B26 R1–R40（GL-11j/GAP-25 批 445 起）；**B25 40/40 收口 `2600d518`（终稿 `b25-final-2026-12-30.md`；tests 2387；miscompile 461/461；探针 200 目录/1800 `.man`；矩阵 r515）**；B24 40/40 收口 `17a52a76`（终稿 `b24-final-2026-12-30.md`）；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`（D452）；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口 `cfc68bc3`；B16 6/40（暂停时）；B15/B14/B13 40/40；B9 clean 36/40 不变；**B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批，直至用户明确叫停/真阻塞/需用户决策**。当前值只认 `status/manifest.json` + `HANDOFF.md`。**不改 19/B17–B25 已收口历史**。
> 台账双写：本文件 + 同内容备份 `docs/l9.5/mainline-40-rounds-2026-12-30-b26.backup.md`（每轮同写）+ 仓外 `Man本地文件\b26-work\ledger-backup.md`（防丢失）。
| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门/CI） | 报告/探针 |
|---|---|---|---|---|

| B26-R1 | 2026-12-30 | **GAP-25/GL-11j 批 445：德兰诺伊数 4 O 级（B26 开批）**：`b26-r1-delannoy-opt-levels-2026-12-30.md`——9 形：63、147、29、255、1、35、173、13、121；矩阵 r516/批 445；`miscompile_probes` **462/462**；tests **2388**；evidence OK（131/2392/6/2386/2388）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~05:50）B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job in_progress）；failure 0；clean 0/1；B26 1/40 | miscompile 462/462；clippy 0；tests 2388；evidence 131/2392/6/2386/2388；borrow 179；矩阵 129；R-12 11/11 | **CI（~05:50）：B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job in_progress）；failure 0**；全量门未跑 | `b26-r1-delannoy-opt-levels-2026-12-30.md`；`b26r1/` |

## B26-R1（2026-12-30，B26 第一轮；GAP-25/GL-11j 批 445：德兰诺伊数 4 O 级（B26 开批））
- 报告 `b26-r1-delannoy-opt-levels-2026-12-30.md`；探针 `b26r1/`（9 `.man` + README）；新 `miscompile_probes::b26_r1_delannoy_opt_levels`（9 形：63/147/29/255/1/35/173/13/121；4 O 级，逐次 stderr 空）。
- 可用：D(m,n) 为 (0,0)→(m,n) 走 (1,0)/(0,1)/(1,1) 的路径数；D(0,n)=D(m,0)=1；中心 D(0..10,0..10)=1,3,13,63,321,1683,8989,48639,265729,1462563,8097453；mod 256：D3,3=63、D5,5=147、D6,6=29、D7,7=255、D8,8=1、D9,9=35、D10,10=173；D10,5=36365→13；D(0..10,0..10) 中奇数 121 个；Σj D(10,j)→155；D(20,20) mod 256=65；D(25,25) mod 256=99。
- 矩阵 JSON r516 + MD 批445；行数 129 不变；`miscompile_probes` 461→**462/462**；tests **2388**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~05:50）**：B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job 已 in_progress）；failure 0；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 1/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R2+）：批 446+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R2 | 2026-12-30 | **GAP-25/GL-11j 批 446：纳拉亚纳数 4 O 级**：`b26-r2-narayana-opt-levels-2026-12-30.md`——9 形：6、20、50、175、234、228、172、150、29；矩阵 r517/批 446；`miscompile_probes` **463/463**；tests **2389**；evidence OK（131/2393/6/2387/2389）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~05:50）B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job in_progress）；failure 0；clean 0/2；B26 2/40 | miscompile 463/463；clippy 0；tests 2389；evidence 131/2393/6/2387/2389；borrow 179；矩阵 129；R-12 11/11 | **CI（~05:50）：B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job in_progress）；failure 0**；全量门未跑 | `b26-r2-narayana-opt-levels-2026-12-30.md`；`b26r2/` |

## B26-R2（2026-12-30，B26 第二轮；GAP-25/GL-11j 批 446：纳拉亚纳数 4 O 级）
- 报告 `b26-r2-narayana-opt-levels-2026-12-30.md`；探针 `b26r2/`（9 `.man` + README）；新 `miscompile_probes::b26_r2_narayana_opt_levels`（9 形：6/20/50/175/234/228/172/150/29；4 O 级，逐次 stderr 空）。
- 可用：N(n,k)=C(n,k)·C(n,k−1)/n（1≤k≤n）；行 1..10：1；1,1；1,3,1；1,6,6,1；1,10,20,10,1；1,15,50,50,15,1；1,21,105,175,105,21,1；1,28,196,490,490,196,28,1；1,36,336,1176,1764,1176,336,36,1；1,45,540,2520,5292,5292,2520,540,45,1；行和 1,2,5,14,42,132,429,1430,4862,16796（=Catalan）；N4,2=6、N5,3=20、N6,3=50、N7,4=175、N8,4=490、N9,5=1764、N10,5=5292→172；N11,6=19404→204；N12,6=60984→56；行8 和 1430→150；n≤10 三角形奇数 29 个；Σk·N(8,k)=6435→35；行 9 最大 1764。
- 矩阵 JSON r517 + MD 批446；行数 129 不变；`miscompile_probes` 462→**463/463**；tests **2389**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~05:50）**：B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job 已 in_progress）；failure 0；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 2/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R3+）：批 447+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R3 | 2026-12-30 | **GAP-25/GL-11j 批 447：帕多瓦数列 4 O 级**：`b26-r3-padovan-opt-levels-2026-12-30.md`——9 形：12、49、200、48、1、13、109、46、24；矩阵 r518/批 447；`miscompile_probes` **464/464**；tests **2390**；evidence OK（131/2394/6/2388/2390）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~05:50）B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job in_progress）；failure 0；clean 0/3；B26 3/40 | miscompile 464/464；clippy 0；tests 2390；evidence 131/2394/6/2388/2390；borrow 179；矩阵 129；R-12 11/11 | **CI（~05:50）：B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job in_progress）；failure 0**；全量门未跑 | `b26-r3-padovan-opt-levels-2026-12-30.md`；`b26r3/` |

## B26-R3（2026-12-30，B26 第三轮；GAP-25/GL-11j 批 447：帕多瓦数列 4 O 级）
- 报告 `b26-r3-padovan-opt-levels-2026-12-30.md`；探针 `b26r3/`（9 `.man` + README）；新 `miscompile_probes::b26_r3_padovan_opt_levels`（9 形：12/49/200/48/1/13/109/46/24；4 O 级，逐次 stderr 空）。
- 可用：P0=P1=P2=1；P(n)=P(n−2)+P(n−3)；P0..P20=1,1,1,2,2,3,4,5,7,9,12,16,21,28,37,49,65,86,114,151,200；mod256：P25=48、P30=1、P35=13、P40=109、P45=238、P50=255、P55=176、P60=98；ΣP0..20=814→46、Σ0..30→11、Σ0..40→236；奇数(0..40)=24、偶数 17；P(i)%3==0（i≤40）12 个；P20..25 mod64=8,9,31,17,40,48。
- 矩阵 JSON r518 + MD 批447；行数 129 不变；`miscompile_probes` 463→**464/464**；tests **2390**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~05:50）**：B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job 已 in_progress）；failure 0；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 3/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R4+）：批 448+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R4 | 2026-12-30 | **GAP-25/GL-11j 批 448：佩兰数列 4 O 级**：`b26-r4-perrin-opt-levels-2026-12-30.md`——9 形：17、68、21、106、2、181、14、104、10；矩阵 r519/批 448；`miscompile_probes` **465/465**；tests **2391**；evidence OK（131/2395/6/2389/2391）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~05:50）B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job in_progress）；failure 0；clean 0/4；B26 4/40 | miscompile 465/465；clippy 0；tests 2391；evidence 131/2395/6/2389/2391；borrow 179；矩阵 129；R-12 11/11 | **CI（~05:50）：B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job in_progress）；failure 0**；全量门未跑 | `b26-r4-perrin-opt-levels-2026-12-30.md`；`b26r4/` |

## B26-R4（2026-12-30，B26 第四轮；GAP-25/GL-11j 批 448：佩兰数列 4 O 级）
- 报告 `b26-r4-perrin-opt-levels-2026-12-30.md`；探针 `b26r4/`（9 `.man` + README）；新 `miscompile_probes::b26_r4_perrin_opt_levels`（9 形：17/68/21/106/2/181/14/104/10；4 O 级，逐次 stderr 空）。
- 可用：q0=3,q1=0,q2=2；q(n)=q(n−2)+q(n−3)；q0..q25=3,0,2,3,2,5,5,7,10,12,17,22,29,39,51,68,90,119,158,209,277,367,486,644,853,1130；q10=17、q15=68、q20=277→21、q25=1130→106、q30=4610→2、q40=76725→181、q50=1276942→14；Σq0..20=1128→104、Σ0..30→117；奇数(0..30)=17；2..30 中 q(n)%n==0 恰为素数：2,3,5,7,11,13,17,19,23,29（10 个）；q(2..20)%n=0,0,2,0,5,0,2,3,7,0,5,0,9,8,10,0,14,0,17。
- 矩阵 JSON r519 + MD 批448；行数 129 不变；`miscompile_probes` 464→**465/465**；tests **2391**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~05:50）**：B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job 已 in_progress）；failure 0；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 4/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R5+）：批 449+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R5 | 2026-12-30 | **GAP-25/GL-11j 批 449：特里波纳契数列 4 O 级**：`b26-r5-tribonacci-opt-levels-2026-12-30.md`——9 形：81、169、50、20、127、177、24、60、15；矩阵 r520/批 449；`miscompile_probes` **466/466**；tests **2392**；evidence OK（131/2396/6/2390/2392）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~05:50）B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job in_progress）；failure 0；clean 0/5；B26 5/40 | miscompile 466/466；clippy 0；tests 2392；evidence 131/2396/6/2390/2392；borrow 179；矩阵 129；R-12 11/11 | **CI（~05:50）：B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job in_progress）；failure 0**；全量门未跑 | `b26-r5-tribonacci-opt-levels-2026-12-30.md`；`b26r5/` |

## B26-R5（2026-12-30，B26 第五轮；GAP-25/GL-11j 批 449：特里波纳契数列 4 O 级）
- 报告 `b26-r5-tribonacci-opt-levels-2026-12-30.md`；探针 `b26r5/`（9 `.man` + README）；新 `miscompile_probes::b26_r5_tribonacci_opt_levels`（9 形：81/169/50/20/127/177/24/60/15；4 O 级，逐次 stderr 空）。
- 可用：T0=T1=0、T2=1；T(n)=T(n−1)+T(n−2)+T(n−3)；T0..T20=0,0,1,1,2,4,7,13,24,44,81,149,274,504,927,1705,3136,5768,10609,19513,35890；T10=81、T15=1705→169、T20=35890→50、T25=755476→20、T30=15902591→127、T35=334745777→177、T40=7046319384→24、T50→17、T60→194；ΣT0..20→60、Σ0..30→31、Σ0..40→228；奇数(0..30)=15；T(n) mod 2 周期 4（0,0,1,1）；T(0..30)%7==0 8 个。
- 矩阵 JSON r520 + MD 批449；行数 129 不变；`miscompile_probes` 465→**466/466**；tests **2392**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~05:50）**：B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job 已 in_progress）；failure 0；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 5/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R6+）：批 450+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R6 | 2026-12-30 | **GAP-25/GL-11j 批 450：莱昂纳多数 4 O 级**：`b26-r6-leonardo-opt-levels-2026-12-30.md`——9 形：15、67、177、181、131、97、185、30、203；矩阵 r521/批 450；`miscompile_probes` **467/467**；tests **2393**；evidence OK（131/2397/6/2391/2393）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~05:50）B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job in_progress）；failure 0；clean 0/6；B26 6/40 | miscompile 467/467；clippy 0；tests 2393；evidence 131/2397/6/2391/2393；borrow 179；矩阵 129；R-12 11/11 | **CI（~05:50）：B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job in_progress）；failure 0**；全量门未跑 | `b26-r6-leonardo-opt-levels-2026-12-30.md`；`b26r6/` |

## B26-R6（2026-12-30，B26 第六轮；GAP-25/GL-11j 批 450：莱昂纳多数 4 O 级）
- 报告 `b26-r6-leonardo-opt-levels-2026-12-30.md`；探针 `b26r6/`（9 `.man` + README）；新 `miscompile_probes::b26_r6_leonardo_opt_levels`（9 形：15/67/177/181/131/97/185/30/203；4 O 级，逐次 stderr 空）。
- 可用：L0=L1=1；L(n)=L(n−1)+L(n−2)+1；L0..L20=1,1,3,5,9,15,25,41,67,109,177,287,465,753,1219,1973,3193,5167,8361,13529,21891；L5=15、L8=67、L10=177、L15=1973→181、L20=21891→131、L25=242785→97、L30=2692537→185、L35→95；ΣL0..15→30、Σ0..20→203；L(n)=2F(n+1)−1（F 为 Fibonacci）。
- 矩阵 JSON r521 + MD 批450；行数 129 不变；`miscompile_probes` 466→**467/467**；tests **2393**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~05:50）**：B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job 已 in_progress）；failure 0；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 6/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R7+）：批 451+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R7 | 2026-12-30 | **GAP-25/GL-11j 批 451：费马数 4 O 级**：`b26-r7-fermat-numbers-opt-levels-2026-12-30.md`——9 形：3、17、155、1、1、0、0、129、5；矩阵 r522/批 451；`miscompile_probes` **468/468**；tests **2394**；evidence OK（131/2398/6/2392/2394）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~05:50）B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job in_progress）；failure 0；clean 0/7；B26 7/40 | miscompile 468/468；clippy 0；tests 2394；evidence 131/2398/6/2392/2394；borrow 179；矩阵 129；R-12 11/11 | **CI（~05:50）：B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job in_progress）；failure 0**；全量门未跑 | `b26-r7-fermat-numbers-opt-levels-2026-12-30.md`；`b26r7/` |

## B26-R7（2026-12-30，B26 第七轮；GAP-25/GL-11j 批 451：费马数 4 O 级）
- 报告 `b26-r7-fermat-numbers-opt-levels-2026-12-30.md`；探针 `b26r7/`（9 `.man` + README）；新 `miscompile_probes::b26_r7_fermat_numbers_opt_levels`（9 形：3/17/155/1/1/0/0/129/5；4 O 级，逐次 stderr 空）。
- 可用：F(n)=2^(2^n)+1；F0..F5=3,5,17,257,65537,4294967297；F0..F4 为素数（3,5,17,257,65537），F5 合数=641×6700417；mod256：F0=3、F1=5、F2=17、F3=1、F4=1、F5=1；F4%641=155；F5%641=0；F5/641=6700417→129；F5%6700417=641→129；F(0..5) 素数个数 5。
- 矩阵 JSON r522 + MD 批451；行数 129 不变；`miscompile_probes` 467→**468/468**；tests **2394**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~05:50）**：B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job 已 in_progress）；failure 0；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 7/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R8+）：批 452+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R8 | 2026-12-30 | **GAP-25/GL-11j 批 452：卡罗尔/凯尼亚数 4 O 级**：`b26-r8-carol-kynea-opt-levels-2026-12-30.md`——9 形：223、191、127、255、31、63、127、6、6；矩阵 r523/批 452；`miscompile_probes` **469/469**；tests **2395**；evidence OK（131/2399/6/2393/2395）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~05:50）B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job in_progress）；failure 0；clean 0/8；B26 8/40 | miscompile 469/469；clippy 0；tests 2395；evidence 131/2399/6/2393/2395；borrow 179；矩阵 129；R-12 11/11 | **CI（~05:50）：B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job in_progress）；failure 0**；全量门未跑 | `b26-r8-carol-kynea-opt-levels-2026-12-30.md`；`b26r8/` |

## B26-R8（2026-12-30，B26 第八轮；GAP-25/GL-11j 批 452：卡罗尔/凯尼亚数 4 O 级）
- 报告 `b26-r8-carol-kynea-opt-levels-2026-12-30.md`；探针 `b26r8/`（9 `.man` + README）；新 `miscompile_probes::b26_r8_carol_kynea_opt_levels`（9 形：223/191/127/255/31/63/127/6/6；4 O 级，逐次 stderr 空）。
- 可用：Carol C(n)=(2^n−1)²−2：n=1..12 → −1,7,47,223,959,3967,16127,65023,261119,1046527,4190207,16769023；Kynea K(n)=(2^n+1)²−2：7,23,79,287,1087,4223,16639,66047,263167,1050623,4198399,16785407；mod256：C4=223、C5=191、C6=127、C7=255；K4=31、K5=63、K6=127；素数（试除）：Carol n∈{2,3,4,6,7,10,12,15}（n≤10 共 6 个）；Kynea n∈{1,2,3,5,8,9,12,15}（n≤10 共 6 个）。
- 矩阵 JSON r523 + MD 批452；行数 129 不变；`miscompile_probes` 468→**469/469**；tests **2395**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~05:50）**：B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job 已 in_progress）；failure 0；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 8/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R9+）：批 453+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R9 | 2026-12-30 | **GAP-25/GL-11j 批 453：伍德尔/卡伦数 4 O 级**：`b26-r9-woodall-cullen-opt-levels-2026-12-30.md`——9 形：23、159、127、255、65、161、129、3、1；矩阵 r524/批 453；`miscompile_probes` **470/470**；tests **2396**；evidence OK（131/2400/6/2394/2396）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~05:50）B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job in_progress）；failure 0；clean 0/9；B26 9/40 | miscompile 470/470；clippy 0；tests 2396；evidence 131/2400/6/2394/2396；borrow 179；矩阵 129；R-12 11/11 | **CI（~05:50）：B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job in_progress）；failure 0**；全量门未跑 | `b26-r9-woodall-cullen-opt-levels-2026-12-30.md`；`b26r9/` |

## B26-R9（2026-12-30，B26 第九轮；GAP-25/GL-11j 批 453：伍德尔/卡伦数 4 O 级）
- 报告 `b26-r9-woodall-cullen-opt-levels-2026-12-30.md`；探针 `b26r9/`（9 `.man` + README）；新 `miscompile_probes::b26_r9_woodall_cullen_opt_levels`（9 形：23/159/127/255/65/161/129/3/1；4 O 级，逐次 stderr 空）。
- 可用：W(n)=n·2^n−1：W1..W20=1,7,23,63,159,383,895,2047,4607,10239,22527,49151,106495,229375,491519,1048575,2228223,4718591,9961471,20971519；C(n)=n·2^n+1：3,9,25,65,161,385,897,2049,4609,10241,22529,49153,106497,229377,491521,1048577,2228225,4718593,9961473,20971521；mod256：W3=23、W5=159、W6=127、W8=255；C4=65、C5=161、C6=129；素数（试除）：Woodall n≤20 为 n=2,3,6（3 个）；Cullen n≤20 仅 n=1（1 个）。
- 矩阵 JSON r524 + MD 批453；行数 129 不变；`miscompile_probes` 469→**470/470**；tests **2396**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~05:50）**：B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job 已 in_progress）；failure 0；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 9/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R10+）：批 454+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R10 | 2026-12-30 | **GAP-25/GL-11j 批 454：哈沙德数 4 O 级**：`b26-r10-harshad-opt-levels-2026-12-30.md`——9 形：33、128、213、198、100、131、210、9、158；矩阵 r525/批 454；`miscompile_probes` **471/471**；tests **2397**；evidence OK（131/2401/6/2395/2397）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~05:50）B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job in_progress）；failure 0；clean 0/10；B26 10/40 | miscompile 471/471；clippy 0；tests 2397；evidence 131/2401/6/2395/2397；borrow 179；矩阵 129；R-12 11/11 | **CI（~05:50）：B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job in_progress）；failure 0**；全量门未跑 | `b26-r10-harshad-opt-levels-2026-12-30.md`；`b26r10/` |

## B26-R10（2026-12-30，B26 第十轮；GAP-25/GL-11j 批 454：哈沙德数 4 O 级）
- 报告 `b26-r10-harshad-opt-levels-2026-12-30.md`；探针 `b26r10/`（9 `.man` + README）；新 `miscompile_probes::b26_r10_harshad_opt_levels`（9 形：33/128/213/198/100/131/210/9/158；4 O 级，逐次 stderr 空）。
- 可用：n % digit_sum(n)==0；1..20 中 Harshad：1..10,12,18,20,21,24,27,30,36,40,42；≤100 33 个、≤500 128 个、≤1000 213 个；和 mod256：≤100→198、≤500→100、≤1000→131；≤1000 数位和之和 210；数位和=10 的 9 个；偶数 158 个；每百区间计数 33,26,25,22,22,20,16,18,17,14。
- 矩阵 JSON r525 + MD 批454；行数 129 不变；`miscompile_probes` 470→**471/471**；tests **2397**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~05:50）**：B25 success 39（R1–R39）；R40 queued（run 52620262547；4 job 已 in_progress）；failure 0；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 10/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- **全量 checkpoint（R10）**：`cargo test -p lanc --test miscompile_probes`（默认并行）→ **471 passed / 0 failed**（1039.45s）；B26 10/40。
- 下一步（B26-R11+）：批 455+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R11 | 2026-12-30 | **GAP-25/GL-11j 批 455：斯芬尼克数 4 O 级**：`b26-r11-sphenic-opt-levels-2026-12-30.md`——9 形：5、61、135、77、152、204、222、42、226；矩阵 r526/批 455；`miscompile_probes` **472/472**；tests **2398**；evidence OK（131/2402/6/2396/2398）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~06:02）B25 success 39；R40 in_progress；B26 R1–R9 in_progress（linux-full/windows-latest）；R10 queued；failure 0；clean 0/11；B26 11/40 | miscompile 472/472；clippy 0；tests 2398；evidence 131/2402/6/2396/2398；borrow 179；矩阵 129；R-12 11/11 | **CI（~06:02）：B25 success 39；R40 in_progress；B26 R1–R9 in_progress；R10 queued；failure 0**；全量门未跑 | `b26-r11-sphenic-opt-levels-2026-12-30.md`；`b26r11/` |

## B26-R11（2026-12-30，B26 第十一轮；GAP-25/GL-11j 批 455：斯芬尼克数 4 O 级）
- 报告 `b26-r11-sphenic-opt-levels-2026-12-30.md`；探针 `b26r11/`（9 `.man` + README）；新 `miscompile_probes::b26_r11_sphenic_opt_levels`（9 形：5/61/135/77/152/204/222/42/226；4 O 级，逐次 stderr 空）。
- 可用：恰为 3 个不同素因子之积；前 20 个=30,42,66,70,78,102,105,110,114,130,138,154,165,170,174,182,186,190,195,222；≤100=5、≤500=61、≤1000=135、≤5000=845（→77）；和 mod256：≤1000=152、≤5000=204；≤1000 中奇数 42 个、最大 994→226；第 20 个 222、第 30 个 285、第 100 个 762；≤1000 中偶数 93 个。
- 矩阵 JSON r526 + MD 批455；行数 129 不变；`miscompile_probes` 471→**472/472**；tests **2398**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~06:02）**：B25 success 39（R1–R39）；R40 in_progress（windows-latest 1 job 挂起；其余 3 job success）；B26 R1–R9 in_progress（ubuntu 2 job success；linux-full 与 windows-latest 未完成）；R10 queued；failure 0；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 11/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R12+）：批 456+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R12 | 2026-12-30 | **GAP-25/GL-11j 批 456：无平方因子数 4 O 级**：`b26-r12-squarefree-opt-levels-2026-12-30.md`——9 形：61、96、226、228、141、31、163、148、51；矩阵 r527/批 456；`miscompile_probes` **473/473**；tests **2399**；evidence OK（131/2403/6/2397/2399）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~06:02）B25 success 39；R40 in_progress；B26 R1–R9 in_progress（linux-full/windows-latest）；R10 queued；failure 0；clean 0/12；B26 12/40 | miscompile 473/473；clippy 0；tests 2399；evidence 131/2403/6/2397/2399；borrow 179；矩阵 129；R-12 11/11 | **CI（~06:02）：B25 success 39；R40 in_progress；B26 R1–R9 in_progress；R10 queued；failure 0**；全量门未跑 | `b26-r12-squarefree-opt-levels-2026-12-30.md`；`b26r12/` |

## B26-R12（2026-12-30，B26 第十二轮；GAP-25/GL-11j 批 456：无平方因子数 4 O 级）
- 报告 `b26-r12-squarefree-opt-levels-2026-12-30.md`；探针 `b26r12/`（9 `.man` + README）；新 `miscompile_probes::b26_r12_squarefree_opt_levels`（9 形：61/96/226/228/141/31/163/148/51；4 O 级，逐次 stderr 空）。
- 可用：无 p² 因子；前 20 个=1,2,3,5,6,7,10,11,13,14,15,17,19,21,22,23,26,29,30,31；≤100=61、≤1000=608→96、≤5000=3042→226；和 mod256：≤1000=228、≤5000=141；第 20 个 31、第 100 个 163；≤1000 奇数 404→148；≤1000 中 6 的倍数 51 个；≤1000 中 >900 的 61 个。
- 矩阵 JSON r527 + MD 批456；行数 129 不变；`miscompile_probes` 472→**473/473**；tests **2399**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~06:02）**：B25 success 39（R1–R39）；R40 in_progress（windows-latest 1 job 挂起；其余 3 job success）；B26 R1–R9 in_progress（ubuntu 2 job success；linux-full 与 windows-latest 未完成）；R10 queued；failure 0；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 12/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R13+）：批 457+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R13 | 2026-12-30 | **GAP-25/GL-11j 批 457：强力数 4 O 级**：`b26-r13-powerful-opt-levels-2026-12-30.md`——9 形：14、54、128、1、45、169、196、21、31；矩阵 r528/批 457；`miscompile_probes` **474/474**；tests **2400**；evidence OK（131/2404/6/2398/2400）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~06:02）B25 success 39；R40 in_progress；B26 R1–R9 in_progress（linux-full/windows-latest）；R10 queued；failure 0；clean 0/13；B26 13/40 | miscompile 474/474；clippy 0；tests 2400；evidence 131/2404/6/2398/2400；borrow 179；矩阵 129；R-12 11/11 | **CI（~06:02）：B25 success 39；R40 in_progress；B26 R1–R9 in_progress；R10 queued；failure 0**；全量门未跑 | `b26-r13-powerful-opt-levels-2026-12-30.md`；`b26r13/` |

## B26-R13（2026-12-30，B26 第十三轮；GAP-25/GL-11j 批 457：强力数 4 O 级）
- 报告 `b26-r13-powerful-opt-levels-2026-12-30.md`；探针 `b26r13/`（9 `.man` + README）；新 `miscompile_probes::b26_r13_powerful_opt_levels`（9 形：14/54/128/1/45/169/196/21/31；4 O 级，逐次 stderr 空）。
- 可用：每个素因子指数≥2（1 计入）；≤200 列表=1,4,8,9,16,25,27,32,36,49,64,72,81,100,108,121,125,128,144,169,196,200；≤100 14 个、≤1000 54 个、≤5000 128 个；和 mod256：≤1000=1、≤5000=45；第 20 个 169、第 21 个 196；≤1000 中奇数 21 个、平方数 31 个；≤1000 最大 1000（10³）→232。
- 矩阵 JSON r528 + MD 批457；行数 129 不变；`miscompile_probes` 473→**474/474**；tests **2400**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~06:02）**：B25 success 39（R1–R39）；R40 in_progress（windows-latest 1 job 挂起；其余 3 job success）；B26 R1–R9 in_progress（ubuntu 2 job success；linux-full 与 windows-latest 未完成）；R10 queued；failure 0；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 13/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R14+）：批 458+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R14 | 2026-12-30 | **GAP-25/GL-11j 批 458：吸血鬼数 4 O 级**：`b26-r14-vampire-opt-levels-2026-12-30.md`——9 形：7、130、236、224、250、35、139、229、243；矩阵 r529/批 458；`miscompile_probes` **475/475**；tests **2401**；evidence OK（131/2405/6/2399/2401）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~06:02）B25 success 39；R40 in_progress；B26 R1–R9 in_progress（linux-full/windows-latest）；R10 queued；failure 0；clean 0/14；B26 14/40 | miscompile 475/475；clippy 0；tests 2401；evidence 131/2405/6/2399/2401；borrow 179；矩阵 129；R-12 11/11 | **CI（~06:02）：B25 success 39；R40 in_progress；B26 R1–R9 in_progress；R10 queued；failure 0**；全量门未跑 | `b26-r14-vampire-opt-levels-2026-12-30.md`；`b26r14/` |

## B26-R14（2026-12-30，B26 第十四轮；GAP-25/GL-11j 批 458：吸血鬼数 4 O 级）
- 报告 `b26-r14-vampire-opt-levels-2026-12-30.md`；探针 `b26r14/`（9 `.man` + README）；新 `miscompile_probes::b26_r14_vampire_opt_levels`（9 形：7/130/236/224/250/35/139/229/243；4 O 级，逐次 stderr 空）。
- 可用：4 位吸血鬼数=1260=21×60、1395=15×93、1435=35×41、1530=30×51、1827=21×87、2187=27×81、6880=80×86；共 7 个；和=16514→130；min 1260→236、max 6880→224；第 4/5/6 个=1530→250、1827→35、2187→139；Σa=21+15+35+30+21+27+80=229；Σb=60+93+41+51+87+81+86=499→243；两因子可交换、不以 00 结尾；fangs 均 2 位。
- 矩阵 JSON r529 + MD 批458；行数 129 不变；`miscompile_probes` 474→**475/475**；tests **2401**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~06:02）**：B25 success 39（R1–R39）；R40 in_progress（windows-latest 1 job 挂起；其余 3 job success）；B26 R1–R9 in_progress（ubuntu 2 job success；linux-full 与 windows-latest 未完成）；R10 queued；failure 0；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 14/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R15+）：批 459+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R15 | 2026-12-30 | **GAP-25/GL-11j 批 459：素积数/幸运数 4 O 级**：`b26-r15-primorial-fortunate-opt-levels-2026-12-30.md`——9 形：210、6、78、46、106、13、23、61、110；矩阵 r530/批 459；`miscompile_probes` **476/476**；tests **2402**；evidence OK（131/2406/6/2400/2402）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~06:02）B25 success 39；R40 in_progress；B26 R1–R9 in_progress（linux-full/windows-latest）；R10 queued；failure 0；clean 0/15；B26 15/40 | miscompile 476/476；clippy 0；tests 2402；evidence 131/2406/6/2400/2402；borrow 179；矩阵 129；R-12 11/11 | **CI（~06:02）：B25 success 39；R40 in_progress；B26 R1–R9 in_progress；R10 queued；failure 0**；全量门未跑 | `b26-r15-primorial-fortunate-opt-levels-2026-12-30.md`；`b26r15/` |

## B26-R15（2026-12-30，B26 第十五轮；GAP-25/GL-11j 批 459：素积数/幸运数 4 O 级）
- 报告 `b26-r15-primorial-fortunate-opt-levels-2026-12-30.md`；探针 `b26r15/`（9 `.man` + README）；新 `miscompile_probes::b26_r15_primorial_fortunate_opt_levels`（9 形：210/6/78/46/106/13/23/61/110；4 O 级，逐次 stderr 空）。
- 可用：p_n#=2,6,30,210,2310,30030,510510,9699690,223092870,6469693230（n=1..10）；mod256：p4=210、p5=6、p6=78、p7=46、p8=106、p9=134、p10=46；fortunate(1..10)=3,5,7,13,23,17,19,23,37,61；fort4=13、fort5=23、fort10=61；Σfortunate(1..8)=3+5+7+13+23+17+19+23=110。
- 矩阵 JSON r530 + MD 批459；行数 129 不变；`miscompile_probes` 475→**476/476**；tests **2402**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~06:02）**：B25 success 39（R1–R39）；R40 in_progress（windows-latest 1 job 挂起；其余 3 job success）；B26 R1–R9 in_progress（ubuntu 2 job success；linux-full 与 windows-latest 未完成）；R10 queued；failure 0；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 15/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R16+）：批 460+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R16 | 2026-12-30 | **GAP-25/GL-11j 批 460：威佐夫对/贝蒂序列 4 O 级**：`b26-r16-wythoff-beatty-opt-levels-2026-12-30.md`——9 形：16、32、48、80、161、26、52、130、139；矩阵 r531/批 460；`miscompile_probes` **477/477**；tests **2403**；evidence OK（131/2407/6/2401/2403）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~06:02）B25 success 39；R40 in_progress；B26 R1–R9 in_progress（linux-full/windows-latest）；R10 queued；failure 0；clean 0/16；B26 16/40 | miscompile 477/477；clippy 0；tests 2403；evidence 131/2407/6/2401/2403；borrow 179；矩阵 129；R-12 11/11 | **CI（~06:02）：B25 success 39；R40 in_progress；B26 R1–R9 in_progress；R10 queued；failure 0**；全量门未跑 | `b26-r16-wythoff-beatty-opt-levels-2026-12-30.md`；`b26r16/` |

## B26-R16（2026-12-30，B26 第十六轮；GAP-25/GL-11j 批 460：威佐夫对/贝蒂序列 4 O 级）
- 报告 `b26-r16-wythoff-beatty-opt-levels-2026-12-30.md`；探针 `b26r16/`（9 `.man` + README）；新 `miscompile_probes::b26_r16_wythoff_beatty_opt_levels`（9 形：16/32/48/80/161/26/52/130/139；4 O 级，逐次 stderr 空）。
- 可用：a(n)=⌊nφ⌋、b(n)=a(n)+n；n=1..10 对=(1,2),(3,5),(4,7),(6,10),(8,13),(9,15),(11,18),(12,20),(14,23),(16,26)；a1..a20=1,3,4,6,8,9,11,12,14,16,17,19,21,22,24,25,27,29,30,32；b1..b20=2,5,7,10,13,15,18,20,23,26,28,31,34,36,39,41,44,47,49,52；a10=16、a20=32、a30=48、a50=80、a100=161；b10=26、b20=52、b50=130；Σb1..10=139；a(1..20) 中偶数 10 个；a(1..15) 和→187；a(1..30) 奇数 15 个。
- 矩阵 JSON r531 + MD 批460；行数 129 不变；`miscompile_probes` 476→**477/477**；tests **2403**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~06:02）**：B25 success 39（R1–R39）；R40 in_progress（windows-latest 1 job 挂起；其余 3 job success）；B26 R1–R9 in_progress（ubuntu 2 job success；linux-full 与 windows-latest 未完成）；R10 queued；failure 0；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 16/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R17+）：批 461+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R17 | 2026-12-30 | **GAP-25/GL-11j 批 461：格雷码 4 O 级**：`b26-r17-gray-code-opt-levels-2026-12-30.md`——9 形：7、15、30、43、86、128、100、4、120；矩阵 r532/批 461；`miscompile_probes` **478/478**；tests **2404**；evidence OK（131/2408/6/2402/2404）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~06:02）B25 success 39；R40 in_progress；B26 R1–R9 in_progress（linux-full/windows-latest）；R10 queued；failure 0；clean 0/17；B26 17/40 | miscompile 478/478；clippy 0；tests 2404；evidence 131/2408/6/2402/2404；borrow 179；矩阵 129；R-12 11/11 | **CI（~06:02）：B25 success 39；R40 in_progress；B26 R1–R9 in_progress；R10 queued；failure 0**；全量门未跑 | `b26-r17-gray-code-opt-levels-2026-12-30.md`；`b26r17/` |

## B26-R17（2026-12-30，B26 第十七轮；GAP-25/GL-11j 批 461：格雷码 4 O 级）
- 报告 `b26-r17-gray-code-opt-levels-2026-12-30.md`；探针 `b26r17/`（9 `.man` + README）；新 `miscompile_probes::b26_r17_gray_code_opt_levels`（9 形：7/15/30/43/86/128/100/4/120；4 O 级，逐次 stderr 空）。
- 可用：g(n)=n^(n>>1)：g(0..15)=0,1,3,2,6,7,5,4,12,13,15,14,10,11,9,8；g5=7、g10=15、g20=30、g50=43、g100=86、g255=128；igray(86)=100；popcount(g(100))=4；Σg(0..15)=120；Σg(0..31)=240、Σg(0..63)=224；g(0..15) 中奇数 8 个；相邻 g(i) 与 g(i+1) 恰 1 位不同（0..15 全成立）。
- 矩阵 JSON r532 + MD 批461；行数 129 不变；`miscompile_probes` 477→**478/478**；tests **2404**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~06:02）**：B25 success 39（R1–R39）；R40 in_progress（windows-latest 1 job 挂起；其余 3 job success）；B26 R1–R9 in_progress（ubuntu 2 job success；linux-full 与 windows-latest 未完成）；R10 queued；failure 0；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 17/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R18+）：批 462+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R18 | 2026-12-30 | **GAP-25/GL-11j 批 462：汉诺塔 4 O 级**：`b26-r18-tower-of-hanoi-opt-levels-2026-12-30.md`——9 形：15、31、63、127、255、122、49、167、158；矩阵 r533/批 462；`miscompile_probes` **479/479**；tests **2405**；evidence OK（131/2409/6/2403/2405）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~06:02）B25 success 39；R40 in_progress；B26 R1–R9 in_progress（linux-full/windows-latest）；R10 queued；failure 0；clean 0/18；B26 18/40 | miscompile 479/479；clippy 0；tests 2405；evidence 131/2409/6/2403/2405；borrow 179；矩阵 129；R-12 11/11 | **CI（~06:02）：B25 success 39；R40 in_progress；B26 R1–R9 in_progress；R10 queued；failure 0**；全量门未跑 | `b26-r18-tower-of-hanoi-opt-levels-2026-12-30.md`；`b26r18/` |

## B26-R18（2026-12-30，B26 第十八轮；GAP-25/GL-11j 批 462：汉诺塔 4 O 级）
- 报告 `b26-r18-tower-of-hanoi-opt-levels-2026-12-30.md`；探针 `b26r18/`（9 `.man` + README）；新 `miscompile_probes::b26_r18_tower_of_hanoi_opt_levels`（9 形：15/31/63/127/255/122/49/167/158；4 O 级，逐次 stderr 空）。
- 可用：T(n)=2^n−1：T4=15、T5=31、T6=63、T7=127、T8=255；标准递归（A→C→B 次序）移动序列校验和 Σ(disk·10+to_peg)：n=3→125、n=4→292→36、n=5→634→122、n=6→1329→49、n=7→2727→167、n=8→5534→158；n=1..8 的 T 已含；盘 k（1=最小）移动 2^(n−k) 次；n=6 到 2 号柱 24 次、到 3 号柱 21 次、到 1 号柱 18 次。
- 矩阵 JSON r533 + MD 批462；行数 129 不变；`miscompile_probes` 478→**479/479**；tests **2405**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~06:02）**：B25 success 39（R1–R39）；R40 in_progress（windows-latest 1 job 挂起；其余 3 job success）；B26 R1–R9 in_progress（ubuntu 2 job success；linux-full 与 windows-latest 未完成）；R10 queued；failure 0；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 18/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R19+）：批 463+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R19 | 2026-12-30 | **GAP-25/GL-11j 批 463：Nim/减法游戏 SG 4 O 级**：`b26-r19-nim-subtraction-sg-opt-levels-2026-12-30.md`——9 形：2、6、7、17、1、3、11、30、29；矩阵 r534/批 463；`miscompile_probes` **480/480**；tests **2406**；evidence OK（131/2410/6/2404/2406）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~06:02）B25 success 39；R40 in_progress；B26 R1–R9 in_progress（linux-full/windows-latest）；R10 queued；failure 0；clean 0/19；B26 19/40 | miscompile 480/480；clippy 0；tests 2406；evidence 131/2410/6/2404/2406；borrow 179；矩阵 129；R-12 11/11 | **CI（~06:02）：B25 success 39；R40 in_progress；B26 R1–R9 in_progress；R10 queued；failure 0**；全量门未跑 | `b26-r19-nim-subtraction-sg-opt-levels-2026-12-30.md`；`b26r19/` |

## B26-R19（2026-12-30，B26 第十九轮；GAP-25/GL-11j 批 463：Nim/减法游戏 SG 4 O 级）
- 报告 `b26-r19-nim-subtraction-sg-opt-levels-2026-12-30.md`；探针 `b26r19/`（9 `.man` + README）；新 `miscompile_probes::b26_r19_nim_subtraction_sg_opt_levels`（9 形：2/6/7/17/1/3/11/30/29；4 O 级，逐次 stderr 空）。
- 可用：三堆 xor：xor(1,2,3)=0（P）、xor(3,4,5)=2、xor(7,8,9)=6、xor(1,2,4)=7、xor(5,6,7)=4、xor(12,15,18)=17、xor(10,20,30)=0；必胜走法数：(3,4,5)=1、(1,2,4)=1、(5,6,7)=3、(12,15,18)=1、(1,2,3)=0；xor 0..n：0..5=1、0..10=11、0..15=0、0..20=20、0..50=51、0..100=100、0..255=0；减法集 {1,3,4}：G0..30=0,1,0,1,2,3,2,0,1,0,1,2,3,2,0,1,0,1,2,3,2,0,1,0,1,2,3,2,0,1,0（周期 7）；P 位置 ≤100=0,2,7,9,14,16,21,23,28,30,35,37,42,44,49,51,56,58,63,65,70,72,77,79,84,86,91,93,98,100（30 个）；G=1 位置 29 个；G(50)=1、G(100)=0。
- 矩阵 JSON r534 + MD 批463；行数 129 不变；`miscompile_probes` 479→**480/480**；tests **2406**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~06:02）**：B25 success 39（R1–R39）；R40 in_progress（windows-latest 1 job 挂起；其余 3 job success）；B26 R1–R9 in_progress（ubuntu 2 job success；linux-full 与 windows-latest 未完成）；R10 queued；failure 0；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 19/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R20+）：批 464+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R20 | 2026-12-30 | **GAP-25/GL-11j 批 464：帕斯卡三角 mod 2 4 O 级**：`b26-r20-pascal-mod2-opt-levels-2026-12-30.md`——9 形：4、16、32、64、8、128、37、243、217；矩阵 r535/批 464；`miscompile_probes` **481/481**；tests **2407**；evidence OK（131/2411/6/2405/2407）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~06:02）B25 success 39；R40 in_progress；B26 R1–R9 in_progress（linux-full/windows-latest）；R10 queued；failure 0；clean 0/20；B26 20/40 | miscompile 481/481；clippy 0；tests 2407；evidence 131/2411/6/2405/2407；borrow 179；矩阵 129；R-12 11/11 | **CI（~06:02）：B25 success 39；R40 in_progress；B26 R1–R9 in_progress；R10 queued；failure 0**；全量门未跑 | `b26-r20-pascal-mod2-opt-levels-2026-12-30.md`；`b26r20/` |

## B26-R20（2026-12-30，B26 第二十轮；GAP-25/GL-11j 批 464：帕斯卡三角 mod 2 4 O 级）
- 报告 `b26-r20-pascal-mod2-opt-levels-2026-12-30.md`；探针 `b26r20/`（9 `.man` + README）；新 `miscompile_probes::b26_r20_pascal_mod2_opt_levels`（9 形：4/16/32/64/8/128/37/243/217；4 O 级，逐次 stderr 空）。
- 可用：C(n,k) 奇 iff k&n==k（Lucas）；行 n 奇数个数=2^popcount(n)：row0..15=1,2,2,4,2,4,4,8,2,4,4,8,4,8,8,16；row10=4、row15=16、row31=32、row63=64、row100=8、row127=128；三角 0..10=37、0..15=81、0..31=243、0..63=729→217；C(100,50) 偶、C(45,20) 偶、C(50,25) 偶；row50 奇数 8 个。
- 矩阵 JSON r535 + MD 批464；行数 129 不变；`miscompile_probes` 480→**481/481**；tests **2407**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~06:02）**：B25 success 39（R1–R39）；R40 in_progress（windows-latest 1 job 挂起；其余 3 job success）；B26 R1–R9 in_progress（ubuntu 2 job success；linux-full 与 windows-latest 未完成）；R10 queued；failure 0；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 20/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- **全量 checkpoint（R20）**：`cargo test -p lanc --test miscompile_probes`（默认并行）→ **481 passed / 0 failed**（1058.43s）；B26 20/40。
- 下一步（B26-R21+）：批 465+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R21 | 2026-12-30 | **GAP-25/GL-11j 批 465：鲁丁–夏皮罗序列 4 O 级**：`b26-r21-rudin-shapiro-opt-levels-2026-12-30.md`——9 形：12、28、44、56、17、52、16、28、206；矩阵 r536/批 465；`miscompile_probes` **482/482**；tests **2408**；evidence OK（131/2412/6/2406/2408）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~06:46）B25 success 40（R1–R40）；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20，windows-latest 挂起）；failure 0；clean 0/21；B26 21/40 | miscompile 482/482；clippy 0；tests 2408；evidence 131/2412/6/2406/2408；borrow 179；矩阵 129；R-12 11/11 | **CI（~06:46）：B25 success 40；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20）；failure 0**；全量门未跑 | `b26-r21-rudin-shapiro-opt-levels-2026-12-30.md`；`b26r21/` |

## B26-R21（2026-12-30，B26 第二十一轮；GAP-25/GL-11j 批 465：鲁丁–夏皮罗序列 4 O 级）
- 报告 `b26-r21-rudin-shapiro-opt-levels-2026-12-30.md`；探针 `b26r21/`（9 `.man` + README）；新 `miscompile_probes::b26_r21_rudin_shapiro_opt_levels`（9 形：12/28/44/56/17/52/16/28/206；4 O 级，逐次 stderr 空）。
- 可用：r(n)=bin(n) 中重叠「11」出现次数 mod 2：r(0..31)=00010010000111010001001011100010；0..31 的 1 计数 12、0..63 28、0..100 44、0..127 56；32..63 中 16 个、64..127 中 28 个；游程 0..31=17、0..63=32、0..100=52、0..127=65；0..31 中 r=1 下标和=206；r(50)=1、r(64)=0、r(100)=1。
- 矩阵 JSON r536 + MD 批465；行数 129 不变；`miscompile_probes` 481→**482/482**；tests **2408**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~06:46）**：B25 success 40（R1–R40 全绿）；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20；windows-latest 多挂起）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 21/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R22+）：批 466+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R22 | 2026-12-30 | **GAP-25/GL-11j 批 466：纸折叠序列 4 O 级**：`b26-r22-paperfolding-opt-levels-2026-12-30.md`——9 形：17、33、52、64、32、51、9、240、0；矩阵 r537/批 466；`miscompile_probes` **483/483**；tests **2409**；evidence OK（131/2413/6/2407/2409）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~06:46）B25 success 40（R1–R40）；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20，windows-latest 挂起）；failure 0；clean 0/22；B26 22/40 | miscompile 483/483；clippy 0；tests 2409；evidence 131/2413/6/2407/2409；borrow 179；矩阵 129；R-12 11/11 | **CI（~06:46）：B25 success 40；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20）；failure 0**；全量门未跑 | `b26-r22-paperfolding-opt-levels-2026-12-30.md`；`b26r22/` |

## B26-R22（2026-12-30，B26 第二十二轮；GAP-25/GL-11j 批 466：纸折叠序列 4 O 级）
- 报告 `b26-r22-paperfolding-opt-levels-2026-12-30.md`；探针 `b26r22/`（9 `.man` + README）；新 `miscompile_probes::b26_r22_paperfolding_opt_levels`（9 形：17/33/52/64/32/51/9/240/0；4 O 级，逐次 stderr 空）。
- 可用：f(1..48)=110110011100100111011000110010011101100111001000；1..32 的 1 计数 17、1..64 33、1..100 52、1..127 64；1..16 为 9；游程 1..63=32、1..100=51；Σn·f(n) 1..32→0、1..64→240；f(10)=1、f(20)=1、f(30)=0、f(50)=1、f(64)=1、f(100)=1、f(127)=0。
- 矩阵 JSON r537 + MD 批466；行数 129 不变；`miscompile_probes` 482→**483/483**；tests **2409**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~06:46）**：B25 success 40（R1–R40 全绿）；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20；windows-latest 多挂起）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 22/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R23+）：批 467+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R23 | 2026-12-30 | **GAP-25/GL-11j 批 467：范埃克序列 4 O 级**：`b26-r23-van-eck-opt-levels-2026-12-30.md`——9 形：6、4、17、1、23、25、56、193、24；矩阵 r538/批 467；`miscompile_probes` **484/484**；tests **2410**；evidence OK（131/2414/6/2408/2410）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~06:46）B25 success 40（R1–R40）；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20，windows-latest 挂起）；failure 0；clean 0/23；B26 23/40 | miscompile 484/484；clippy 0；tests 2410；evidence 131/2414/6/2408/2410；borrow 179；矩阵 129；R-12 11/11 | **CI（~06:46）：B25 success 40；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20）；failure 0**；全量门未跑 | `b26-r23-van-eck-opt-levels-2026-12-30.md`；`b26r23/` |

## B26-R23（2026-12-30，B26 第二十三轮；GAP-25/GL-11j 批 467：范埃克序列 4 O 级）
- 报告 `b26-r23-van-eck-opt-levels-2026-12-30.md`；探针 `b26r23/`（9 `.man` + README）；新 `miscompile_probes::b26_r23_van_eck_opt_levels`（9 形：6/4/17/1/23/25/56/193/24；4 O 级，逐次 stderr 空）。
- 可用：v0=0；v(n)=0 若 v(n−1) 此前未出现，否则 n−1 与其上次出现位置之差；v0..v40=0,0,1,0,2,0,2,2,1,6,0,5,0,2,6,5,4,0,5,3,0,3,2,9,0,4,9,3,6,14,0,6,3,5,15,0,5,3,5,2,17；v9=6、v16=4、v40=17、v50=1、v100=23；前 100 项（v0..v99）零 25 个、最大 56、和 705→193、不同值 24 个；零的下标 0,1,3,5,10,12,17,20,24,30,35,41,44,47,52,56,59,63,66,72,81,84,89,92,98。
- 矩阵 JSON r538 + MD 批467；行数 129 不变；`miscompile_probes` 483→**484/484**；tests **2410**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~06:46）**：B25 success 40（R1–R40 全绿）；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20；windows-latest 多挂起）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 23/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R24+）：批 468+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R24 | 2026-12-30 | **GAP-25/GL-11j 批 468：霍夫施塔特 Q 序列 4 O 级**：`b26-r24-hofstadter-q-opt-levels-2026-12-30.md`——9 形：6、12、16、25、40、56、17、9、32；矩阵 r539/批 468；`miscompile_probes` **485/485**；tests **2411**；evidence OK（131/2415/6/2409/2411）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~06:46）B25 success 40（R1–R40）；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20，windows-latest 挂起）；failure 0；clean 0/24；B26 24/40 | miscompile 485/485；clippy 0；tests 2411；evidence 131/2415/6/2409/2411；borrow 179；矩阵 129；R-12 11/11 | **CI（~06:46）：B25 success 40；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20）；failure 0**；全量门未跑 | `b26-r24-hofstadter-q-opt-levels-2026-12-30.md`；`b26r24/` |

## B26-R24（2026-12-30，B26 第二十四轮；GAP-25/GL-11j 批 468：霍夫施塔特 Q 序列 4 O 级）
- 报告 `b26-r24-hofstadter-q-opt-levels-2026-12-30.md`；探针 `b26r24/`（9 `.man` + README）；新 `miscompile_probes::b26_r24_hofstadter_q_opt_levels`（9 形：6/12/16/25/40/56/17/9/32；4 O 级，逐次 stderr 空）。
- 可用：Q1=Q2=1；Q(n)=Q(n−Q(n−1))+Q(n−Q(n−2))；Q1..Q30=1,1,2,3,3,4,5,5,6,6,6,8,8,8,10,9,10,11,11,12,12,12,12,16,14,14,16,16,16,16；Q10=6、Q20=12、Q30=16、Q50=25、Q70=40、Q100=56、Q150=79、Q200=93；ΣQ1..30→17、ΣQ1..50→207；奇数 Q1..30 共 9 个；max Q1..50=32、max Q1..100=64。
- 矩阵 JSON r539 + MD 批468；行数 129 不变；`miscompile_probes` 484→**485/485**；tests **2411**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~06:46）**：B25 success 40（R1–R40 全绿）；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20；windows-latest 多挂起）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 24/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R25+）：批 469+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R25 | 2026-12-30 | **GAP-25/GL-11j 批 469：米安–乔拉序列 4 O 级**：`b26-r25-mian-chowla-opt-levels-2026-12-30.md`——9 形：81、204、252、34、219、54、32、2、245；矩阵 r540/批 469；`miscompile_probes` **486/486**；tests **2412**；evidence OK（131/2416/6/2410/2412）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~06:46）B25 success 40（R1–R40）；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20，windows-latest 挂起）；failure 0；clean 0/25；B26 25/40 | miscompile 486/486；clippy 0；tests 2412；evidence 131/2416/6/2410/2412；borrow 179；矩阵 129；R-12 11/11 | **CI（~06:46）：B25 success 40；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20）；failure 0**；全量门未跑 | `b26-r25-mian-chowla-opt-levels-2026-12-30.md`；`b26r25/` |

## B26-R25（2026-12-30，B26 第二十五轮；GAP-25/GL-11j 批 469：米安–乔拉序列 4 O 级）
- 报告 `b26-r25-mian-chowla-opt-levels-2026-12-30.md`；探针 `b26r25/`（9 `.man` + README）；新 `miscompile_probes::b26_r25_mian_chowla_opt_levels`（9 形：81/204/252/34/219/54/32/2/245；4 O 级，逐次 stderr 空）。
- 可用：a1..a30=1,2,4,8,13,21,31,45,66,81,97,123,148,182,204,252,290,361,401,475,565,593,662,775,822,916,970,1016,1159,1312；a10=81、a15=204、a16=252、a17=290→34、a20=475→219、a25=822→54、a30=1312→32；Σa1..15=1278→2、Σa1..20→245；任意 i≤j 的 a_i+a_j 互异（Sidon）。
- 矩阵 JSON r540 + MD 批469；行数 129 不变；`miscompile_probes` 485→**486/486**；tests **2412**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~06:46）**：B25 success 40（R1–R40 全绿）；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20；windows-latest 多挂起）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 25/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R26+）：批 470+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R26 | 2026-12-30 | **GAP-25/GL-11j 批 470：斯坦利序列 4 O 级**：`b26-r26-stanley-cantor-opt-levels-2026-12-30.md`——9 形：24、64、106、252、147、28、85、118、94；矩阵 r541/批 470；`miscompile_probes` **487/487**；tests **2413**；evidence OK（131/2417/6/2411/2413）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~06:46）B25 success 40（R1–R40）；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20，windows-latest 挂起）；failure 0；clean 0/26；B26 26/40 | miscompile 487/487；clippy 0；tests 2413；evidence 131/2417/6/2411/2413；borrow 179；矩阵 129；R-12 11/11 | **CI（~06:46）：B25 success 40；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20）；failure 0**；全量门未跑 | `b26-r26-stanley-cantor-opt-levels-2026-12-30.md`；`b26r26/` |

## B26-R26（2026-12-30，B26 第二十六轮；GAP-25/GL-11j 批 470：斯坦利序列 4 O 级）
- 报告 `b26-r26-stanley-cantor-opt-levels-2026-12-30.md`；探针 `b26r26/`（9 `.man` + README）；新 `miscompile_probes::b26_r26_stanley_cantor_opt_levels`（9 形：24/64/106/252/147/28/85/118/94；4 O 级，逐次 stderr 空）。
- 可用：三进制只含 0/1（含 0）：前 20 个=0,1,3,4,9,10,12,13,27,28,30,31,36,37,39,40,81,82,84,85；≤100 共 24 个、≤500 64 个、≤1000 106 个；和 mod256：≤100=252、≤1000=147；第 10/20/30 个=28/85/118；≤100 最大 94；该序列是 3-free（无三项等差数列）。
- 矩阵 JSON r541 + MD 批470；行数 129 不变；`miscompile_probes` 486→**487/487**；tests **2413**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~06:46）**：B25 success 40（R1–R40 全绿）；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20；windows-latest 多挂起）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 26/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R27+）：批 471+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R27 | 2026-12-30 | **GAP-25/GL-11j 批 471：斐波那契词 4 O 级**：`b26-r27-fibonacci-word-opt-levels-2026-12-30.md`——9 形：144、55、111、33、121、144、33、88、21；矩阵 r542/批 471；`miscompile_probes` **488/488**；tests **2414**；evidence OK（131/2418/6/2412/2414）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~06:46）B25 success 40（R1–R40）；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20，windows-latest 挂起）；failure 0；clean 0/27；B26 27/40 | miscompile 488/488；clippy 0；tests 2414；evidence 131/2418/6/2412/2414；borrow 179；矩阵 129；R-12 11/11 | **CI（~06:46）：B25 success 40；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20）；failure 0**；全量门未跑 | `b26-r27-fibonacci-word-opt-levels-2026-12-30.md`；`b26r27/` |

## B26-R27（2026-12-30，B26 第二十七轮；GAP-25/GL-11j 批 471：斐波那契词 4 O 级）
- 报告 `b26-r27-fibonacci-word-opt-levels-2026-12-30.md`；探针 `b26r27/`（9 `.man` + README）；新 `miscompile_probes::b26_r27_fibonacci_word_opt_levels`（9 形：144/55/111/33/121/144/33/88/21；4 O 级，逐次 stderr 空）。
- 可用：F0=0、F1=01、F(n)=F(n−1)F(n−2)；F0..F6=0,01,010,01001,01001010,0100101001001,010010100100101001010；长度 1,2,3,5,8,13,21,34,55,89,144,233,377（F10=144、F12=377）；1 计数=0,1,1,2,3,5,8,13,21,34,55,89,144（F10=55、F12=144、F8=21）；游程 F10=111、F12=289→33；00 对 F10=33、F12=88；11 对恒 0。
- 矩阵 JSON r542 + MD 批471；行数 129 不变；`miscompile_probes` 487→**488/488**；tests **2414**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~06:46）**：B25 success 40（R1–R40 全绿）；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20；windows-latest 多挂起）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 27/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R28+）：批 472+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R28 | 2026-12-30 | **GAP-25/GL-11j 批 472：雅各布斯塔尔数 4 O 级**：`b26-r28-jacobsthal-opt-levels-2026-12-30.md`——9 形：11、43、85、171、85、85、21、170、7；矩阵 r543/批 472；`miscompile_probes` **489/489**；tests **2415**；evidence OK（131/2419/6/2413/2415）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~06:46）B25 success 40（R1–R40）；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20，windows-latest 挂起）；failure 0；clean 0/28；B26 28/40 | miscompile 489/489；clippy 0；tests 2415；evidence 131/2419/6/2413/2415；borrow 179；矩阵 129；R-12 11/11 | **CI（~06:46）：B25 success 40；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20）；failure 0**；全量门未跑 | `b26-r28-jacobsthal-opt-levels-2026-12-30.md`；`b26r28/` |

## B26-R28（2026-12-30，B26 第二十八轮；GAP-25/GL-11j 批 472：雅各布斯塔尔数 4 O 级）
- 报告 `b26-r28-jacobsthal-opt-levels-2026-12-30.md`；探针 `b26r28/`（9 `.man` + README）；新 `miscompile_probes::b26_r28_jacobsthal_opt_levels`（9 形：11/43/85/171/85/85/21/170/7；4 O 级，逐次 stderr 空）。
- 可用：J0=0、J1=1；J(n)=J(n−1)+2J(n−2)；J0..J15=0,1,1,3,5,11,21,43,85,171,341,683,1365,2731,5461,10923；J5=11、J7=43、J8=85、J9=171、J10=341→85、J12=1365→85、J15→171、J20→85、J25→171、J30→85；ΣJ0..5=21、ΣJ0..8=170、ΣJ0..12→170；J0..20 中 J%3==0 共 7 个；J(n) 全为奇数，仅 J0=0 偶；J(n)%4==3 有 9 个（0..20）。
- 矩阵 JSON r543 + MD 批472；行数 129 不变；`miscompile_probes` 488→**489/489**；tests **2415**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~06:46）**：B25 success 40（R1–R40 全绿）；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20；windows-latest 多挂起）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 28/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R29+）：批 473+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R29 | 2026-12-30 | **GAP-25/GL-11j 批 473：佩尔数 4 O 级**：`b26-r29-pell-numbers-opt-levels-2026-12-30.md`——9 形：29、152、74、36、209、146、60、219、10；矩阵 r544/批 473；`miscompile_probes` **490/490**；tests **2416**；evidence OK（131/2420/6/2414/2416）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~06:46）B25 success 40（R1–R40）；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20，windows-latest 挂起）；failure 0；clean 0/29；B26 29/40 | miscompile 490/490；clippy 0；tests 2416；evidence 131/2420/6/2414/2416；borrow 179；矩阵 129；R-12 11/11 | **CI（~06:46）：B25 success 40；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20）；failure 0**；全量门未跑 | `b26-r29-pell-numbers-opt-levels-2026-12-30.md`；`b26r29/` |

## B26-R29（2026-12-30，B26 第二十九轮；GAP-25/GL-11j 批 473：佩尔数 4 O 级）
- 报告 `b26-r29-pell-numbers-opt-levels-2026-12-30.md`；探针 `b26r29/`（9 `.man` + README）；新 `miscompile_probes::b26_r29_pell_numbers_opt_levels`（9 形：29/152/74/36/209/146/60/219/10；4 O 级，逐次 stderr 空）。
- 可用：P0=0、P1=1；P(n)=2P(n−1)+P(n−2)；P0..P15=0,1,2,5,12,29,70,169,408,985,2378,5741,13860,33461,80782,195025；P5=29、P8=408→152、P10=2378→74、P12=13860→36、P15=195025→209、P18=2744210→146、P20=15994428→60、P25→9、P30→30；ΣP0..10→219、ΣP0..15→128；P(0..20) 奇数 10 个、偶数 11 个；P(n) 奇偶周期 2（偶,奇）。
- 矩阵 JSON r544 + MD 批473；行数 129 不变；`miscompile_probes` 489→**490/490**；tests **2416**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~06:46）**：B25 success 40（R1–R40 全绿）；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20；windows-latest 多挂起）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 29/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R30+）：批 474+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R30 | 2026-12-30 | **GAP-25/GL-11j 批 474：NSW 数 4 O 级**：`b26-r30-nsw-numbers-opt-levels-2026-12-30.md`——9 形：41、65、35、145、95、195、145、109、16；矩阵 r545/批 474；`miscompile_probes` **491/491**；tests **2417**；evidence OK（131/2421/6/2415/2417）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~06:46）B25 success 40（R1–R40）；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20，windows-latest 挂起）；failure 0；clean 0/30；B26 30/40 | miscompile 491/491；clippy 0；tests 2417；evidence 131/2421/6/2415/2417；borrow 179；矩阵 129；R-12 11/11 | **CI（~06:46）：B25 success 40；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20）；failure 0**；全量门未跑 | `b26-r30-nsw-numbers-opt-levels-2026-12-30.md`；`b26r30/` |

## B26-R30（2026-12-30，B26 第三十轮；GAP-25/GL-11j 批 474：NSW 数 4 O 级）
- 报告 `b26-r30-nsw-numbers-opt-levels-2026-12-30.md`；探针 `b26r30/`（9 `.man` + README）；新 `miscompile_probes::b26_r30_nsw_numbers_opt_levels`（9 形：41/65/35/145/95/195/145/109/16；4 O 级，逐次 stderr 空）。
- 可用：S0=S1=1；S(n)=2S(n−1)+S(n−2)；S0..S15=1,1,3,7,17,41,99,239,577,1393,3363,8119,19601,47321,114243,275807；S5=41、S8=577→65、S10=3363→35、S12=19601→145、S15=275807→95、S18=3880899→195、S20=22619537→145、S25→209；ΣS0..10=5741→109、ΣS0..15→48；S(0..15) 全为奇数（16 个）；S(n) 与 Pell–Lucas 相关。
- 矩阵 JSON r545 + MD 批474；行数 129 不变；`miscompile_probes` 490→**491/491**；tests **2417**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~06:46）**：B25 success 40（R1–R40 全绿）；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20；windows-latest 多挂起）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 30/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- **全量 checkpoint（R30）**：`cargo test -p lanc --test miscompile_probes`（默认并行）→ **491 passed / 0 failed**（1096.21s）；B26 30/40。
- 下一步（B26-R31+）：批 475+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R31 | 2026-12-30 | **GAP-25/GL-11j 批 475：欧拉锯齿数 4 O 级**：`b26-r31-euler-zigzag-opt-levels-2026-12-30.md`——9 形：5、16、61、105、89、173、213、81、214；矩阵 r546/批 475；`miscompile_probes` **492/492**；tests **2418**；evidence OK（131/2422/6/2416/2418）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~07:10）B25 success 40；B26 success 11（R1–R10、R12）；in_progress 14（R11、R13–R25，windows-latest 挂起）；queued 5（R26–R30）；failure 0；clean 0/31；B26 31/40 | miscompile 492/492；clippy 0；tests 2418；evidence 131/2422/6/2416/2418；borrow 179；矩阵 129；R-12 11/11 | **CI（~07:10）：B25 success 40；B26 success 11；in_progress 14（R11、R13–R25）；queued 5（R26–R30）；failure 0**；全量门未跑 | `b26-r31-euler-zigzag-opt-levels-2026-12-30.md`；`b26r31/` |

## B26-R31（2026-12-30，B26 第三十一轮；GAP-25/GL-11j 批 475：欧拉锯齿数 4 O 级）
- 报告 `b26-r31-euler-zigzag-opt-levels-2026-12-30.md`；探针 `b26r31/`（9 `.man` + README）；新 `miscompile_probes::b26_r31_euler_zigzag_opt_levels`（9 形：5/16/61/105/89/173/213/81/214；4 O 级，逐次 stderr 空）。
- 可用：E0..E16=1,1,1,2,5,16,61,272,1385,7936,50521,353792,2702765,22368256,199360981,1903757312,19391512145；mod256：E4=5、E5=16、E6=61、E7=16、E8=105、E9=0、E10=89、E11=0、E12=173、E13=0、E14=213、E15=0、E16=81；ΣE0..12=214；奇数 E0..15 共 9 个。
- 矩阵 JSON r546 + MD 批475；行数 129 不变；`miscompile_probes` 491→**492/492**；tests **2418**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~07:10）**：B25 success 40（R1–R40 全绿）；B26 success 11（R1–R10、R12）；in_progress 14（R11、R13–R25；windows-latest 多挂起）；queued 5（R26–R30）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 31/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R32+）：批 476+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R32 | 2026-12-30 | **GAP-25/GL-11j 批 476：双阶乘/超阶乘/超超阶乘 4 O 级**：`b26-r32-factorials-double-super-hyper-opt-levels-2026-12-30.md`——9 形：105、177、155、223、128、203、170、215、75；矩阵 r547/批 476；`miscompile_probes` **493/493**；tests **2419**；evidence OK（131/2423/6/2417/2419）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~07:10）B25 success 40；B26 success 11（R1–R10、R12）；in_progress 14（R11、R13–R25，windows-latest 挂起）；queued 5（R26–R30）；failure 0；clean 0/32；B26 32/40 | miscompile 493/493；clippy 0；tests 2419；evidence 131/2423/6/2417/2419；borrow 179；矩阵 129；R-12 11/11 | **CI（~07:10）：B25 success 40；B26 success 11；in_progress 14（R11、R13–R25）；queued 5（R26–R30）；failure 0**；全量门未跑 | `b26-r32-factorials-double-super-hyper-opt-levels-2026-12-30.md`；`b26r32/` |

## B26-R32（2026-12-30，B26 第三十二轮；GAP-25/GL-11j 批 476：双阶乘/超阶乘/超超阶乘 4 O 级）
- 报告 `b26-r32-factorials-double-super-hyper-opt-levels-2026-12-30.md`；探针 `b26r32/`（9 `.man` + README）；新 `miscompile_probes::b26_r32_double_super_hyper_factorial_opt_levels`（9 形：105/177/155/223/128/203/170/215/75；4 O 级，逐次 stderr 空）。
- 可用：n!!（奇）：1,3,15,105,945,10395,135135,2027025 → mod256 1,3,15,105,177,155,223,17；偶 n!!：2,8,48,384,3840 → mod256 2,8,48,128,0；超阶乘 sf(n)=Πk! mod257：n=1..15 → 1,2,12,31,122,203,3,170,91,215,233,19,115,114,209；超超阶乘 hf(n)=Πk^k mod257：1,4,108,149,198,23,75,182,3,131,164,86,12,97,182；sf6=203、sf8=170、sf10=215、hf7=75。
- 矩阵 JSON r547 + MD 批476；行数 129 不变；`miscompile_probes` 492→**493/493**；tests **2419**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~07:10）**：B25 success 40（R1–R40 全绿）；B26 success 11（R1–R10、R12）；in_progress 14（R11、R13–R25；windows-latest 多挂起）；queued 5（R26–R30）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 32/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R33+）：批 477+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R33 | 2026-12-30 | **GAP-25/GL-11j 批 477：扩展欧几里得 4 O 级**：`b26-r33-extended-gcd-opt-levels-2026-12-30.md`——9 形：21、2、247、47、253、7、167、143、7；矩阵 r548/批 477；`miscompile_probes` **494/494**；tests **2420**；evidence OK（131/2424/6/2418/2420）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~07:10）B25 success 40；B26 success 11（R1–R10、R12）；in_progress 14（R11、R13–R25，windows-latest 挂起）；queued 5（R26–R30）；failure 0；clean 0/33；B26 33/40 | miscompile 494/494；clippy 0；tests 2420；evidence 131/2424/6/2418/2420；borrow 179；矩阵 129；R-12 11/11 | **CI（~07:10）：B25 success 40；B26 success 11；in_progress 14（R11、R13–R25）；queued 5（R26–R30）；failure 0**；全量门未跑 | `b26-r33-extended-gcd-opt-levels-2026-12-30.md`；`b26r33/` |

## B26-R33（2026-12-30，B26 第三十三轮；GAP-25/GL-11j 批 477：扩展欧几里得 4 O 级）
- 报告 `b26-r33-extended-gcd-opt-levels-2026-12-30.md`；探针 `b26r33/`（9 `.man` + README）；新 `miscompile_probes::b26_r33_extended_gcd_opt_levels`（9 形：21/2/247/47/253/7/167/143/7；4 O 级，逐次 stderr 空）。
- 可用：egcd(240,46)：g=2, x=−9, y=47（240·(−9)+46·47=2）；egcd(1071,462)：g=21, x=−3, y=7；egcd(35,15)：g=5, x=1, y=−2；模逆：3⁻¹ mod 250=167、7⁻¹ mod 200=143、17⁻¹ mod 256=241、13⁻¹ mod 100=77；3x+5y=100 非负解 7 个；5x+7y=100 非负解 3 个；7x+11y=1000 非负解 13 个。
- 矩阵 JSON r548 + MD 批477；行数 129 不变；`miscompile_probes` 493→**494/494**；tests **2420**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~07:10）**：B25 success 40（R1–R40 全绿）；B26 success 11（R1–R10、R12）；in_progress 14（R11、R13–R25；windows-latest 多挂起）；queued 5（R26–R30）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 33/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R34+）：批 478+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R34 | 2026-12-30 | **GAP-25/GL-11j 批 478：中国剩余定理 4 O 级**：`b26-r34-crt-opt-levels-2026-12-30.md`——9 形：23、23、187、52、17、17、57、1、76；矩阵 r549/批 478；`miscompile_probes` **495/495**；tests **2421**；evidence OK（131/2425/6/2419/2421）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~07:10）B25 success 40；B26 success 11（R1–R10、R12）；in_progress 14（R11、R13–R25，windows-latest 挂起）；queued 5（R26–R30）；failure 0；clean 0/34；B26 34/40 | miscompile 495/495；clippy 0；tests 2421；evidence 131/2425/6/2419/2421；borrow 179；矩阵 129；R-12 11/11 | **CI（~07:10）：B25 success 40；B26 success 11；in_progress 14（R11、R13–R25）；queued 5（R26–R30）；failure 0**；全量门未跑 | `b26-r34-crt-opt-levels-2026-12-30.md`；`b26r34/` |

## B26-R34（2026-12-30，B26 第三十四轮；GAP-25/GL-11j 批 478：中国剩余定理 4 O 级）
- 报告 `b26-r34-crt-opt-levels-2026-12-30.md`；探针 `b26r34/`（9 `.man` + README）；新 `miscompile_probes::b26_r34_crt_opt_levels`（9 形：23/23/187/52/17/17/57/1/76；4 O 级，逐次 stderr 空）。
- 可用：合并两/三同余式（模数互素）：(2,3,3,5,2,7)→23 mod105；(1,2,2,3,3,5)→23 mod30；(3,4,5,7,7,9)→187 mod252；(1,3,2,5,3,7)→52 mod105；(5,6,4,11,3,17)→785 mod1122→17；(2,5,3,7)→17 mod35；(1,7,2,11)→57 mod77；(1,4,1,9,1,25)→1 mod900；(2,5,3,7,2,11)→332 mod385→76；(1,7,2,11,3,13)→211 mod1001→211。
- 矩阵 JSON r549 + MD 批478；行数 129 不变；`miscompile_probes` 494→**495/495**；tests **2421**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~07:10）**：B25 success 40（R1–R40 全绿）；B26 success 11（R1–R10、R12）；in_progress 14（R11、R13–R25；windows-latest 多挂起）；queued 5（R26–R30）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 34/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R35+）：批 479+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R35 | 2026-12-30 | **GAP-25/GL-11j 批 479：两平方和表示计数 4 O 级**：`b26-r35-sum-of-two-squares-opt-levels-2026-12-30.md`——9 形：4、8、12、16、16、24、43、217、79；矩阵 r550/批 479；`miscompile_probes` **496/496**；tests **2422**；evidence OK（131/2426/6/2420/2422）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~07:10）B25 success 40；B26 success 11（R1–R10、R12）；in_progress 14（R11、R13–R25，windows-latest 挂起）；queued 5（R26–R30）；failure 0；clean 0/35；B26 35/40 | miscompile 496/496；clippy 0；tests 2422；evidence 131/2426/6/2420/2422；borrow 179；矩阵 129；R-12 11/11 | **CI（~07:10）：B25 success 40；B26 success 11；in_progress 14（R11、R13–R25）；queued 5（R26–R30）；failure 0**；全量门未跑 | `b26-r35-sum-of-two-squares-opt-levels-2026-12-30.md`；`b26r35/` |

## B26-R35（2026-12-30，B26 第三十五轮；GAP-25/GL-11j 批 479：两平方和表示计数 4 O 级）
- 报告 `b26-r35-sum-of-two-squares-opt-levels-2026-12-30.md`；探针 `b26r35/`（9 `.man` + README）；新 `miscompile_probes::b26_r35_sum_of_two_squares_opt_levels`（9 形：4/8/12/16/16/24/43/217/79；4 O 级，逐次 stderr 空）。
- 可用：r2(n)=#{(a,b)∈Z²：a²+b²=n}：r2(1)=4、r2(2)=4、r2(4)=4、r2(5)=8、r2(9)=4、r2(13)=8、r2(25)=12、r2(45)=8、r2(49)=4、r2(50)=12、r2(65)=16、r2(85)=16、r2(100)=12、r2(125)=16、r2(169)=12、r2(325)=24；≤100 可表示 43 个、和 217；≤200 79 个；Σ_{n≤100} r2(n)=60；r2(65)=16（65=1²+8²=4²+7² 及其对称）。
- 矩阵 JSON r550 + MD 批479；行数 129 不变；`miscompile_probes` 495→**496/496**；tests **2422**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~07:10）**：B25 success 40（R1–R40 全绿）；B26 success 11（R1–R10、R12）；in_progress 14（R11、R13–R25；windows-latest 多挂起）；queued 5（R26–R30）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 35/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R36+）：批 480+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R36 | 2026-12-30 | **GAP-25/GL-11j 批 480：卡迈克尔数 4 O 级**：`b26-r36-carmichael-opt-levels-2026-12-30.md`——9 形：7、129、49、81、193、161、5、201、207；矩阵 r551/批 480；`miscompile_probes` **497/497**；tests **2423**；evidence OK（131/2427/6/2421/2423）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~07:10）B25 success 40；B26 success 11（R1–R10、R12）；in_progress 14（R11、R13–R25，windows-latest 挂起）；queued 5（R26–R30）；failure 0；clean 0/36；B26 36/40 | miscompile 497/497；clippy 0；tests 2423；evidence 131/2427/6/2421/2423；borrow 179；矩阵 129；R-12 11/11 | **CI（~07:10）：B25 success 40；B26 success 11；in_progress 14（R11、R13–R25）；queued 5（R26–R30）；failure 0**；全量门未跑 | `b26-r36-carmichael-opt-levels-2026-12-30.md`；`b26r36/` |

## B26-R36（2026-12-30，B26 第三十六轮；GAP-25/GL-11j 批 480：卡迈克尔数 4 O 级）
- 报告 `b26-r36-carmichael-opt-levels-2026-12-30.md`；探针 `b26r36/`（9 `.man` + README）；新 `miscompile_probes::b26_r36_carmichael_opt_levels`（9 形：7/129/49/81/193/161/5/201/207；4 O 级，逐次 stderr 空）。
- 可用：Korselt 判据：n 无平方因子且 ∀素数 p|n 有 (p−1)|(n−1)；≤10000 卡迈克尔数=561,1105,1729,2465,2821,6601,8911（7 个；和 24193→129）；mod256：561→49、1105→81、1729→193、2465→161、2821→5、6601→201、8911→207；≤20000 共 9 个；561=3·11·17、1105=5·13·17、1729=7·13·19（Ramanujan 数）、2465=5·17·29、2821=7·13·31、6601=7·23·41、8911=7·19·67。
- 矩阵 JSON r551 + MD 批480；行数 129 不变；`miscompile_probes` 496→**497/497**；tests **2423**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~07:10）**：B25 success 40（R1–R40 全绿）；B26 success 11（R1–R10、R12）；in_progress 14（R11、R13–R25；windows-latest 多挂起）；queued 5（R26–R30）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 36/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R37+）：批 481+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R37 | 2026-12-30 | **GAP-25/GL-11j 批 481：史密斯数 4 O 级**：`b26-r37-smith-numbers-opt-levels-2026-12-30.md`——9 形：6、20、49、4、4、85、9、122、227；矩阵 r552/批 481；`miscompile_probes` **498/498**；tests **2424**；evidence OK（131/2428/6/2422/2424）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~07:10）B25 success 40；B26 success 11（R1–R10、R12）；in_progress 14（R11、R13–R25，windows-latest 挂起）；queued 5（R26–R30）；failure 0；clean 0/37；B26 37/40 | miscompile 498/498；clippy 0；tests 2424；evidence 131/2428/6/2422/2424；borrow 179；矩阵 129；R-12 11/11 | **CI（~07:10）：B25 success 40；B26 success 11；in_progress 14（R11、R13–R25）；queued 5（R26–R30）；failure 0**；全量门未跑 | `b26-r37-smith-numbers-opt-levels-2026-12-30.md`；`b26r37/` |

## B26-R37（2026-12-30，B26 第三十七轮；GAP-25/GL-11j 批 481：史密斯数 4 O 级）
- 报告 `b26-r37-smith-numbers-opt-levels-2026-12-30.md`；探针 `b26r37/`（9 `.man` + README）；新 `miscompile_probes::b26_r37_smith_numbers_opt_levels`（9 形：6/20/49/4/4/85/9/122/227；4 O 级，逐次 stderr 空）。
- 可用：合数 n 且 digitsum(n)=Σdigitsum(p)（素因子计重数）；前 20 个=4,22,27,58,85,94,121,166,202,265,274,319,346,355,378,382,391,438,454,483；≤100=6、≤500=20、≤1000=49；和≤1000=25860→mod256=4；4=2·2（4=2+2）、22=2·11（4=2+2）、27=3^3（9=3+3+3）、58=2·29（13=2+11）、85=5·17（13=5+8）、94=2·47（13=2+11）。
- 矩阵 JSON r552 + MD 批481；行数 129 不变；`miscompile_probes` 497→**498/498**；tests **2424**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~07:10）**：B25 success 40（R1–R40 全绿）；B26 success 11（R1–R10、R12）；in_progress 14（R11、R13–R25；windows-latest 多挂起）；queued 5（R26–R30）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 37/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R38+）：批 482+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R38 | 2026-12-30 | **GAP-25/GL-11j 批 482：蒙乔森/杜德尼数 4 O 级**：`b26-r38-munchausen-dudeney-opt-levels-2026-12-30.md`——9 形：2、107、108、6、49、200、168、227、133；矩阵 r553/批 482；`miscompile_probes` **499/499**；tests **2425**；evidence OK（131/2429/6/2423/2425）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~07:10）B25 success 40；B26 success 11（R1–R10、R12）；in_progress 14（R11、R13–R25，windows-latest 挂起）；queued 5（R26–R30）；failure 0；clean 0/38；B26 38/40 | miscompile 499/499；clippy 0；tests 2425；evidence 131/2429/6/2423/2425；borrow 179；矩阵 129；R-12 11/11 | **CI（~07:10）：B25 success 40；B26 success 11；in_progress 14（R11、R13–R25）；queued 5（R26–R30）；failure 0**；全量门未跑 | `b26-r38-munchausen-dudeney-opt-levels-2026-12-30.md`；`b26r38/` |

## B26-R38（2026-12-30，B26 第三十八轮；GAP-25/GL-11j 批 482：蒙乔森/杜德尼数 4 O 级）
- 报告 `b26-r38-munchausen-dudeney-opt-levels-2026-12-30.md`；探针 `b26r38/`（9 `.man` + README）；新 `miscompile_probes::b26_r38_munchausen_dudeney_opt_levels`（9 形：2/107/108/6/49/200/168/227/133；4 O 级，逐次 stderr 空）。
- 可用：蒙乔森数 n=Σ d^d（数字 0 贡献 0）：≤5000 为 1,3435（2 个；1=1¹、3435=3³+4⁴+3³+5⁵）；和 3436→108；杜德尼数 n=digit_sum(n)³：≤100000 为 1,512,4913,5832,17576,19683（6 个）；和 48517→133；512=8³、4913=17³、5832=18³、17576=26³、19683=27³；mod256：3435→107、4913→49、5832→200、17576→168、19683→227。
- 矩阵 JSON r553 + MD 批482；行数 129 不变；`miscompile_probes` 498→**499/499**；tests **2425**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~07:10）**：B25 success 40（R1–R40 全绿）；B26 success 11（R1–R10、R12）；in_progress 14（R11、R13–R25；windows-latest 多挂起）；queued 5（R26–R30）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 38/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R39+）：批 483+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R39 | 2026-12-30 | **GAP-25/GL-11j 批 483：普洛尼克/中心多边形数 4 O 级**：`b26-r39-pronic-centered-polygonal-opt-levels-2026-12-30.md`——9 形：32、160、124、18、109、16、176、14、13；矩阵 r554/批 483；`miscompile_probes` **500/500**；tests **2426**；evidence OK（131/2430/6/2424/2426）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~07:10）B25 success 40；B26 success 11（R1–R10、R12）；in_progress 14（R11、R13–R25，windows-latest 挂起）；queued 5（R26–R30）；failure 0；clean 0/39；B26 39/40 | miscompile 500/500；clippy 0；tests 2426；evidence 131/2430/6/2424/2426；borrow 179；矩阵 129；R-12 11/11 | **CI（~07:10）：B25 success 40；B26 success 11；in_progress 14（R11、R13–R25）；queued 5（R26–R30）；failure 0**；全量门未跑 | `b26-r39-pronic-centered-polygonal-opt-levels-2026-12-30.md`；`b26r39/` |

## B26-R39（2026-12-30，B26 第三十九轮；GAP-25/GL-11j 批 483：普洛尼克/中心多边形数 4 O 级）
- 报告 `b26-r39-pronic-centered-polygonal-opt-levels-2026-12-30.md`；探针 `b26r39/`（9 `.man` + README）；新 `miscompile_probes::b26_r39_pronic_centered_polygonal_opt_levels`（9 形：32/160/124/18/109/16/176/14/13；4 O 级，逐次 stderr 空）。
- 可用：普洛尼克数 n(n+1)：0,2,6,12,20,30,42,56,72,90,110,132,156,182,210,240,272,306,342,380,420…（第 20 个 380→mod256=124、第 30 个 870）；≤1000 共 32 个、和 160；中心三角 1,4,10,19,31,46,64,85,109,136…（≤500 18 个、和 109）；中心正方 1,5,13,25,41,61,85,113,145,181…（≤500 16 个、和 176）；中心五边 1,6,16,31,51,76,106,141,181,226…（≤500 14 个、和 241）；中心六边 1,7,19,37,61,91,127,169,217,271…（≤500 13 个、和 149）。
- 矩阵 JSON r554 + MD 批483；行数 129 不变；`miscompile_probes` 499→**500/500**；tests **2426**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~07:10）**：B25 success 40（R1–R40 全绿）；B26 success 11（R1–R10、R12）；in_progress 14（R11、R13–R25；windows-latest 多挂起）；queued 5（R26–R30）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 39/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B26-R40+）：批 484+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
| B26-R40 | 2026-12-30 | **GAP-25/GL-11j 批 484：佩尔–卢卡斯数 4 O 级（B26 收口轮）**：`b26-r40-pell-lucas-opt-levels-2026-12-30.md`——9 形：82、222、130、226、70、110、178、190、218；矩阵 r555/批 484；`miscompile_probes` **501/501**；tests **2427**；evidence OK（131/2431/6/2425/2427）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~07:10）B25 success 40；B26 success 11（R1–R10、R12）；in_progress 14（R11、R13–R25，windows-latest 挂起）；queued 5（R26–R30）；failure 0；clean 0/40；B26 40/40 | miscompile 501/501；clippy 0；tests 2427；evidence 131/2431/6/2425/2427；borrow 179；矩阵 129；R-12 11/11 | **CI（~07:10）：B25 success 40；B26 success 11；in_progress 14（R11、R13–R25）；queued 5（R26–R30）；failure 0**；全量门未跑 | `b26-r40-pell-lucas-opt-levels-2026-12-30.md`；`b26r40/`；终稿 `b26-final-2026-12-30.md` |

## B26-R40（2026-12-30，B26 第四十轮；GAP-25/GL-11j 批 484：佩尔–卢卡斯数 4 O 级（B26 收口轮））
- 报告 `b26-r40-pell-lucas-opt-levels-2026-12-30.md`；探针 `b26r40/`（9 `.man` + README）；新 `miscompile_probes::b26_r40_pell_lucas_opt_levels`（9 形：82/222/130/226/70/110/178/190/218；4 O 级，逐次 stderr 空）。
- 可用：Q0=Q1=2；Q(n)=2Q(n−1)+Q(n−2)；Q0..Q20=2,2,6,14,34,82,198,478,1154,2786,6726,16238,39202,94642,228486,551614,1331714,3215042,7761798,18738638,45239074；mod256：Q0=2、Q1=2、Q2=6、Q3=14、Q4=34、Q5=82、Q6=198、Q7=222、Q8=130、Q9=226、Q10=70、Q11=110、Q12=34、Q13=178、Q14=134、Q15=190、Q16=2、Q17=194、Q18=134、Q19=206、Q20=34；Q25→162、Q30→6；ΣQ0..10=218、ΣQ0..15=96；Q(0..20) 全偶（0 个奇数）。
- 矩阵 JSON r555 + MD 批484；行数 129 不变；`miscompile_probes` 500→**501/501**；tests **2427**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~07:10）**：B25 success 40（R1–R40 全绿）；B26 success 11（R1–R10、R12）；in_progress 14（R11、R13–R25；windows-latest 多挂起）；queued 5（R26–R30）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B26 40/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- **全量 checkpoint（R40）**：`cargo test -p lanc --test miscompile_probes`（默认并行）→ **501 passed / 0 failed**（1131.96s）；B26 40/40。
- 下一步（B26-R41+）：批 485+；B26 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批。
- **B26 收口轮**：R40（批 484）为 B26 第 40 轮；B26 = 40/40（R1–R40；b25-takeover 连续）；终稿 `b26-final-2026-12-30.md`；R10 471/0、R20 481/0、R30 491/0 已跑，R40 全量 checkpoint 见报告；不停，下一步自动开 B27 R1（批 485；矩阵 r556）。

## B26 收口（2026-12-30；B26 40/40；b25-takeover 连续）
- B26 = **40/40**（R1–R40；批 445–484；矩阵 r516–r555）；终稿 `docs/l9.5/b26-final-2026-12-30.md`；R40 = 批 484 佩尔–卢卡斯数；B26 R1–R40 全部由 b25-takeover 完成（D462）。
- 计数：tests 2387→**2427**（+40）；`miscompile_probes` 461→**501/501**（+40）；探针 200→**240 目录 / 2160 `.man`**（+40/+360）；矩阵 r515→**r555**；P-812→**P-852**；21 §1048→**§1088**；evidence 131/2431/6/2425/2427。
- 全量 checkpoint：R10 471/0（1039.45s）；R20 481/0（1058.43s）；R30 491/0（1096.21s）；R40 501/0（1131.96s）。
- **clean 0/40**（锁旧全量门未跑）；不称 clean；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；无新 IR/P0；不发布/P0 不 waiver/L2；无付费。
- 下一步（不停）：**B27 R1（批 485；矩阵 r556）** 自动续；B27 40/40 后自动开 B28…；每 40/40 报 Lead ≤12 行并继续。

## B26 CI 回填（2026-12-30 ~08:06 查询；GitHub API；B26 R1–R40 共 40 run：52620860539–52639679739）
- **success 29**：R1–R29。
- **in_progress 11**：R30–R40。
- 判读：未全绿 → **不称 clean**；全量门未跑（`ai-write.lock` 旧句柄被占，D407）→ **B26 clean 0/40**。B25 CI 已全绿：success 40（R1–R40）。
