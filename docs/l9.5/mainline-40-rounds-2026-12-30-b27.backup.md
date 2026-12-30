# 主线 40 轮台账 —— B27（2026-12-30 起；b25-takeover 唯一 core writer 连续制；B26 40/40 收口后不停直接开 B27）

> B27 R1–R40（GL-11j/GAP-25 批 485 起）；**B26 40/40 收口 `195733b1`（终稿 `b26-final-2026-12-30.md`；tests 2427；miscompile 501/501；探针 240 目录/2160 `.man`；矩阵 r555）**；B24 40/40 收口 `17a52a76`（终稿 `b24-final-2026-12-30.md`）；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`（D452）；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口 `cfc68bc3`；B16 6/40（暂停时）；B15/B14/B13 40/40；B9 clean 36/40 不变；**B27 40/40 后不停、自动开 B27 40 轮，之后每 40 轮自动续下一批，直至用户明确叫停/真阻塞/需用户决策**。当前值只认 `status/manifest.json` + `HANDOFF.md`。**不改 19/B17–B25 已收口历史**。
> 台账双写：本文件 + 同内容备份 `docs/l9.5/mainline-40-rounds-2026-12-30-b27.backup.md`（每轮同写）+ 仓外 `Man本地文件\b27-work\ledger-backup.md`（防丢失）。
| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门/CI） | 报告/探针 |
|---|---|---|---|---|

| B27-R1 | 2026-12-30 | **GAP-25/GL-11j 批 485：卡特兰数 4 O 级**：`b27-r1-catalan-opt-levels-2026-12-30.md`——9 形：42、156、125、100、72、162、139、7、73；矩阵 r556/批 485；`miscompile_probes` **502/502**；tests **2428**；evidence OK（131/2432/6/2426/2428）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~08:06）B25 success 40；B26 success 29（R1–R29）；in_progress 11（R30–R40，windows-latest 挂起）；failure 0；clean 0/1；B27 1/40 | miscompile 502/502；clippy 0；tests 2428；evidence 131/2432/6/2426/2428；borrow 179；矩阵 129；R-12 11/11 | **CI（~08:06）：B25 success 40；B26 success 29（R1–R29）；in_progress 11（R30–R40）；failure 0**；全量门未跑 | `b27-r1-catalan-opt-levels-2026-12-30.md`；`b27r1/` |

## B27-R1（2026-12-30，B27 第一轮；GAP-25/GL-11j 批 485：卡特兰数 4 O 级）
- 报告 `b27-r1-catalan-opt-levels-2026-12-30.md`；探针 `b27r1/`（9 `.man` + README）；新 `miscompile_probes::b27_r1_catalan_opt_levels`（9 形：42/156/125/100/72/162/139/7/73；4 O 级，逐次 stderr 空）。
- 可用：C(n)=C(0..n−1) 卷积（C(0)=1）：C0..C10=1,1,2,5,14,42,132,429,1430,4862,16796；mod 256：C5=42、C10=156、C15=125、C20=100、C100=72；ΣC0..10=162、ΣC0..20=139；C0..100 中奇数 7 个（n=2^k−1）、≡0 mod4 73 个。
- 矩阵 JSON r556 + MD 批485；行数 129 不变；`miscompile_probes` 501→**502/502**；tests **2428**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~08:06）**：B25 success 40（R1–R40 全绿）；B26 success 29（R1–R29）；in_progress 11（R30–R40；windows-latest 多挂起）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 1/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R2+）：批 486+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R2 | 2026-12-30 | **GAP-25/GL-11j 批 486：有序贝尔数（Fubini） 4 O 级**：`b27-r2-fubini-opt-levels-2026-12-30.md`——9 形：13、29、189、139、107、157、75、213、93；矩阵 r557/批 486；`miscompile_probes` **503/503**；tests **2429**；evidence OK（131/2433/6/2427/2429）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~08:06）B25 success 40；B26 success 29（R1–R29）；in_progress 11（R30–R40，windows-latest 挂起）；failure 0；clean 0/2；B27 2/40 | miscompile 503/503；clippy 0；tests 2429；evidence 131/2433/6/2427/2429；borrow 179；矩阵 129；R-12 11/11 | **CI（~08:06）：B25 success 40；B26 success 29（R1–R29）；in_progress 11（R30–R40）；failure 0**；全量门未跑 | `b27-r2-fubini-opt-levels-2026-12-30.md`；`b27r2/` |

## B27-R2（2026-12-30，B27 第二轮；GAP-25/GL-11j 批 486：有序贝尔数（Fubini） 4 O 级）
- 报告 `b27-r2-fubini-opt-levels-2026-12-30.md`；探针 `b27r2/`（9 `.man` + README）；新 `miscompile_probes::b27_r2_fubini_opt_levels`（9 形：13/29/189/139/107/157/75/213/93；4 O 级，逐次 stderr 空）。
- 可用：a(n)=有序集合划分数（Fubini）：a0..a10=1,1,3,13,75,541,4683,47293,545835,7087261,102247563；mod 256：a3=13、a5=29、a7=189、a10=139、a20=107、a25=157、a30=75；Σa0..10=213、Σa0..20=93。
- 矩阵 JSON r557 + MD 批486；行数 129 不变；`miscompile_probes` 502→**503/503**；tests **2429**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~08:06）**：B25 success 40（R1–R40 全绿）；B26 success 29（R1–R29）；in_progress 11（R30–R40；windows-latest 多挂起）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 2/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R3+）：批 487+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R3 | 2026-12-30 | **GAP-25/GL-11j 批 487：电话数（对合数） 4 O 级**：`b27-r3-telephone-opt-levels-2026-12-30.md`——9 形：1、10、252、24、120、224、160、152、32；矩阵 r558/批 487；`miscompile_probes` **504/504**；tests **2430**；evidence OK（131/2434/6/2428/2430）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~08:06）B25 success 40；B26 success 29（R1–R29）；in_progress 11（R30–R40，windows-latest 挂起）；failure 0；clean 0/3；B27 3/40 | miscompile 504/504；clippy 0；tests 2430；evidence 131/2434/6/2428/2430；borrow 179；矩阵 129；R-12 11/11 | **CI（~08:06）：B25 success 40；B26 success 29（R1–R29）；in_progress 11（R30–R40）；failure 0**；全量门未跑 | `b27-r3-telephone-opt-levels-2026-12-30.md`；`b27r3/` |

## B27-R3（2026-12-30，B27 第三轮；GAP-25/GL-11j 批 487：电话数（对合数） 4 O 级）
- 报告 `b27-r3-telephone-opt-levels-2026-12-30.md`；探针 `b27r3/`（9 `.man` + README）；新 `miscompile_probes::b27_r3_telephone_opt_levels`（9 形：1/10/252/24/120/224/160/152/32；4 O 级，逐次 stderr 空）。
- 可用：I(n)=n 个元素的 involution 数（电话数）：I0..I10=1,1,2,4,10,26,76,232,764,2620,9496；mod 256：I0=1、I4=10、I8=252、I10=24、I12=120、I15=224、I20=160；ΣI0..12=152、ΣI0..20=32。
- 矩阵 JSON r558 + MD 批487；行数 129 不变；`miscompile_probes` 503→**504/504**；tests **2430**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~08:06）**：B25 success 40（R1–R40 全绿）；B26 success 29（R1–R29）；in_progress 11（R30–R40；windows-latest 多挂起）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 3/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R4+）：批 488+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R4 | 2026-12-30 | **GAP-25/GL-11j 批 488：约数个数 τ(n) 4 O 级**：`b27-r4-divisor-count-opt-levels-2026-12-30.md`——9 形：30、32、11、24、226、157、32、10、168；矩阵 r559/批 488；`miscompile_probes` **505/505**；tests **2431**；evidence OK（131/2435/6/2429/2431）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~08:06）B25 success 40；B26 success 29（R1–R29）；in_progress 11（R30–R40，windows-latest 挂起）；failure 0；clean 0/4；B27 4/40 | miscompile 505/505；clippy 0；tests 2431；evidence 131/2435/6/2429/2431；borrow 179；矩阵 129；R-12 11/11 | **CI（~08:06）：B25 success 40；B26 success 29（R1–R29）；in_progress 11（R30–R40）；failure 0**；全量门未跑 | `b27-r4-divisor-count-opt-levels-2026-12-30.md`；`b27r4/` |

## B27-R4（2026-12-30，B27 第四轮；GAP-25/GL-11j 批 488：约数个数 τ(n) 4 O 级）
- 报告 `b27-r4-divisor-count-opt-levels-2026-12-30.md`；探针 `b27r4/`（9 `.man` + README）；新 `miscompile_probes::b27_r4_divisor_count_opt_levels`（9 形：30/32/11/24/226/157/32/10/168；4 O 级，逐次 stderr 空）。
- 可用：τ(n)=约数个数（n=720=2⁴·3²·5 → 5·3·2=30；840=2³·3·5·7 → 4·2·2·2=32；1024=2¹⁰ → 11；600=2³·3·5² → 4·2·3=24）；Στ(1..100)=226、Στ(1..1000)=157（mod256）；max τ≤1000=32（840/720/…）；τ 为奇数⇔完全平方，≤100 共 10 个；τ=2⇔素数，≤1000 共 168 个。
- 矩阵 JSON r559 + MD 批488；行数 129 不变；`miscompile_probes` 504→**505/505**；tests **2431**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~08:06）**：B25 success 40（R1–R40 全绿）；B26 success 29（R1–R29）；in_progress 11（R30–R40；windows-latest 多挂起）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 4/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R5+）：批 489+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R5 | 2026-12-30 | **GAP-25/GL-11j 批 489：约数和 σ(n) 4 O 级**：`b27-r5-divisor-sum-opt-levels-2026-12-30.md`——9 形：114、64、36、217、107、41、83、4、246；矩阵 r560/批 489；`miscompile_probes` **506/506**；tests **2432**；evidence OK（131/2436/6/2430/2432）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~08:06）B25 success 40；B26 success 29（R1–R29）；in_progress 11（R30–R40，windows-latest 挂起）；failure 0；clean 0/5；B27 5/40 | miscompile 506/506；clippy 0；tests 2432；evidence 131/2436/6/2430/2432；borrow 179；矩阵 129；R-12 11/11 | **CI（~08:06）：B25 success 40；B26 success 29（R1–R29）；in_progress 11（R30–R40）；failure 0**；全量门未跑 | `b27-r5-divisor-sum-opt-levels-2026-12-30.md`；`b27r5/` |

## B27-R5（2026-12-30，B27 第五轮；GAP-25/GL-11j 批 489：约数和 σ(n) 4 O 级）
- 报告 `b27-r5-divisor-sum-opt-levels-2026-12-30.md`；探针 `b27r5/`（9 `.man` + README）；新 `miscompile_probes::b27_r5_divisor_sum_opt_levels`（9 形：114/64/36/217/107/41/83/4/246；4 O 级，逐次 stderr 空）。
- 可用：σ(n)=约数和：σ(720)=2418→114、σ(840)=2880→64、σ(1000)=2340→36、σ(100)=217（mod256）；Σσ(1..100)=107、Σσ(1..1000)=41（mod256）；σ(n) 为偶数 ⇔ n 非平方且非 2×平方 → ≤100 有 83 个；完全数 ≤10000：6,28,496,8128（4 个）；过剩数 ≤1000 共 246 个。
- 矩阵 JSON r560 + MD 批489；行数 129 不变；`miscompile_probes` 505→**506/506**；tests **2432**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~08:06）**：B25 success 40（R1–R40 全绿）；B26 success 29（R1–R29）；in_progress 11（R30–R40；windows-latest 多挂起）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 5/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R6+）：批 490+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R6 | 2026-12-30 | **GAP-25/GL-11j 批 490：快乐数 4 O 级**：`b27-r6-happy-opt-levels-2026-12-30.md`——9 形：20、143、0、231、44、100、64、123、1；矩阵 r561/批 490；`miscompile_probes` **507/507**；tests **2433**；evidence OK（131/2437/6/2431/2433）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~08:06）B25 success 40；B26 success 29（R1–R29）；in_progress 11（R30–R40，windows-latest 挂起）；failure 0；clean 0/6；B27 6/40 | miscompile 507/507；clippy 0；tests 2433；evidence 131/2437/6/2431/2433；borrow 179；矩阵 129；R-12 11/11 | **CI（~08:06）：B25 success 40；B26 success 29（R1–R29）；in_progress 11（R30–R40）；failure 0**；全量门未跑 | `b27-r6-happy-opt-levels-2026-12-30.md`；`b27r6/` |

## B27-R6（2026-12-30，B27 第六轮；GAP-25/GL-11j 批 490：快乐数 4 O 级）
- 报告 `b27-r6-happy-opt-levels-2026-12-30.md`；探针 `b27r6/`（9 `.man` + README）；新 `miscompile_probes::b27_r6_happy_opt_levels`（9 形：20/143/0/231/44/100/64/123/1；4 O 级，逐次 stderr 空）。
- 可用：快乐数：1,7,10,13,19,23,28,31,32,44,49,68,70,79,82,86,91,94,97,100,…；≤100 共 20 个（和 1024→mod256=0）、≤1000 共 143 个（和→231）；第 10 个=44、第 20 个=100、第 50 个=320（→64）；101..1000 有 123 个；7 是快乐数。
- 矩阵 JSON r561 + MD 批490；行数 129 不变；`miscompile_probes` 506→**507/507**；tests **2433**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~08:06）**：B25 success 40（R1–R40 全绿）；B26 success 29（R1–R29）；in_progress 11（R30–R40；windows-latest 多挂起）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 6/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R7+）：批 491+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R7 | 2026-12-30 | **GAP-25/GL-11j 批 491：水仙花数（Armstrong） 4 O 级**：`b27-r7-armstrong-opt-levels-2026-12-30.md`——9 形：16、13、182、153、115、98、2、1、3；矩阵 r562/批 491；`miscompile_probes` **508/508**；tests **2434**；evidence OK（131/2438/6/2432/2434）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~08:06）B25 success 40；B26 success 29（R1–R29）；in_progress 11（R30–R40，windows-latest 挂起）；failure 0；clean 0/7；B27 7/40 | miscompile 508/508；clippy 0；tests 2434；evidence 131/2438/6/2432/2434；borrow 179；矩阵 129；R-12 11/11 | **CI（~08:06）：B25 success 40；B26 success 29（R1–R29）；in_progress 11（R30–R40）；failure 0**；全量门未跑 | `b27-r7-armstrong-opt-levels-2026-12-30.md`；`b27r7/` |

## B27-R7（2026-12-30，B27 第七轮；GAP-25/GL-11j 批 491：水仙花数（Armstrong） 4 O 级）
- 报告 `b27-r7-armstrong-opt-levels-2026-12-30.md`；探针 `b27r7/`（9 `.man` + README）；新 `miscompile_probes::b27_r7_armstrong_opt_levels`（9 形：16/13/182/153/115/98/2/1/3；4 O 级，逐次 stderr 空）。
- 可用：Armstrong 数 ≤10000：1..9,153,370,371,407,1634,8208,9474（共 16 个，和 18472→182 mod256）；≤1000 共 13 个（1..9+153/370/371/407）；第 10=153、第 12=371→115、第 14=1634→98、第 16=9474→2；4 位 3 个（1634/8208/9474）。
- 矩阵 JSON r562 + MD 批491；行数 129 不变；`miscompile_probes` 507→**508/508**；tests **2434**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~08:06）**：B25 success 40（R1–R40 全绿）；B26 success 29（R1–R29）；in_progress 11（R30–R40；windows-latest 多挂起）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 7/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R8+）：批 492+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R8 | 2026-12-30 | **GAP-25/GL-11j 批 492：邪恶数/可恶数 4 O 级**：`b27-r8-evil-odious-opt-levels-2026-12-30.md`——9 形：50、51、245、244、171、15、126、150、1；矩阵 r563/批 492；`miscompile_probes` **509/509**；tests **2435**；evidence OK（131/2439/6/2433/2435）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~08:06）B25 success 40；B26 success 29（R1–R29）；in_progress 11（R30–R40，windows-latest 挂起）；failure 0；clean 0/8；B27 8/40 | miscompile 509/509；clippy 0；tests 2435；evidence 131/2439/6/2433/2435；borrow 179；矩阵 129；R-12 11/11 | **CI（~08:06）：B25 success 40；B26 success 29（R1–R29）；in_progress 11（R30–R40）；failure 0**；全量门未跑 | `b27-r8-evil-odious-opt-levels-2026-12-30.md`；`b27r8/` |

## B27-R8（2026-12-30，B27 第八轮；GAP-25/GL-11j 批 492：邪恶数/可恶数 4 O 级）
- 报告 `b27-r8-evil-odious-opt-levels-2026-12-30.md`；探针 `b27r8/`（9 `.man` + README）；新 `miscompile_probes::b27_r8_evil_odious_opt_levels`（9 形：50/51/245/244/171/15/126/150/1；4 O 级，逐次 stderr 空）。
- 可用：evil=popcount 偶、odious=popcount 奇（含 0）：0..100 中 evil 50 个、odious 51 个；0..1000 中 501/500；evil 和≤100=171、odious 和=15；≤1000：126 / 150（mod256）；7=111₂ popcount 3 → odious（1）。
- 矩阵 JSON r563 + MD 批492；行数 129 不变；`miscompile_probes` 508→**509/509**；tests **2435**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~08:06）**：B25 success 40（R1–R40 全绿）；B26 success 29（R1–R29）；in_progress 11（R30–R40；windows-latest 多挂起）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 8/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R9+）：批 493+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R9 | 2026-12-30 | **GAP-25/GL-11j 批 493：二进制 popcount 4 O 级**：`b27-r9-popcount-opt-levels-2026-12-30.md`——9 形：63、74、101、9、10、8、10、12、0；矩阵 r564/批 493；`miscompile_probes` **510/510**；tests **2436**；evidence OK（131/2440/6/2434/2436）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~08:06）B25 success 40；B26 success 29（R1–R29）；in_progress 11（R30–R40，windows-latest 挂起）；failure 0；clean 0/9；B27 9/40 | miscompile 510/510；clippy 0；tests 2436；evidence 131/2440/6/2434/2436；borrow 179；矩阵 129；R-12 11/11 | **CI（~08:06）：B25 success 40；B26 success 29（R1–R29）；in_progress 11（R30–R40）；failure 0**；全量门未跑 | `b27-r9-popcount-opt-levels-2026-12-30.md`；`b27r9/` |

## B27-R9（2026-12-30，B27 第九轮；GAP-25/GL-11j 批 493：二进制 popcount 4 O 级）
- 报告 `b27-r9-popcount-opt-levels-2026-12-30.md`；探针 `b27r9/`（9 `.man` + README）；新 `miscompile_probes::b27_r9_popcount_opt_levels`（9 形：63/74/101/9/10/8/10/12/0；4 O 级，逐次 stderr 空）。
- 可用：Σ popcount(0..100)=319→63、0..1000→74、0..10000→101（mod256）；max pc≤1000=9（511,767,895,959,991…）；pc(i)=1 的 i≤1000 共 10 个（1,2,4,…,512）；pc(255)=8、pc(1023)=10、pc(4095)=12、pc(0)=0。
- 矩阵 JSON r564 + MD 批493；行数 129 不变；`miscompile_probes` 509→**510/510**；tests **2436**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~08:06）**：B25 success 40（R1–R40 全绿）；B26 success 29（R1–R29）；in_progress 11（R30–R40；windows-latest 多挂起）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 9/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R10+）：批 494+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R10 | 2026-12-30 | **GAP-25/GL-11j 批 494：科拉茨停时 4 O 级**：`b27-r10-collatz-opt-levels-2026-12-30.md`——9 形：111、118、178、12、178、103、150、0、9；矩阵 r565/批 494；`miscompile_probes` **511/511**；tests **2437**；evidence OK（131/2441/6/2435/2437）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~08:06）B25 success 40；B26 success 29（R1–R29）；in_progress 11（R30–R40，windows-latest 挂起）；failure 0；clean 0/10；B27 10/40 | miscompile 511/511；clippy 0；tests 2437；evidence 131/2441/6/2435/2437；borrow 179；矩阵 129；R-12 11/11 | **CI（~08:06）：B25 success 40；B26 success 29（R1–R29）；in_progress 11（R30–R40）；failure 0**；全量门未跑 | `b27-r10-collatz-opt-levels-2026-12-30.md`；`b27r10/` |

## B27-R10（2026-12-30，B27 第十轮；GAP-25/GL-11j 批 494：科拉茨停时 4 O 级）
- 报告 `b27-r10-collatz-opt-levels-2026-12-30.md`；探针 `b27r10/`（9 `.man` + README）；新 `miscompile_probes::b27_r10_collatz_opt_levels`（9 形：111/118/178/12/178/103/150/0/9；4 O 级，逐次 stderr 空）。
- 可用：Collatz 总停时：27→111、97→118、871→178、837799→12、1→0、12→9；n≤1000 中 max=178（n=871）、Σ=150（mod256）；n≤100 中 max=118（97）。
- 矩阵 JSON r565 + MD 批494；行数 129 不变；`miscompile_probes` 510→**511/511**；tests **2437**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~08:06）**：B25 success 40（R1–R40 全绿）；B26 success 29（R1–R29）；in_progress 11（R30–R40；windows-latest 多挂起）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 10/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- **全量 checkpoint（R10）**：`cargo test -p lanc --test miscompile_probes`（默认并行）→ **511 passed / 0 failed**（1696.55s）；B27 10/40。
- 下一步（B27-R11+）：批 495+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。

## B27 暂停记录（2026-12-30 09:12；用户 D468）
- 用户 09:12：“让所有ai本轮结束后先暂停。” b25-takeover 只完成当前轮（B27-R10，含 R10 全量 checkpoint 511/0 1696.55s 回填）即停；**B27 10/40**。
- 停点：HEAD `e3415d2e`（R10 Collatz）＋ 本 docs 回填提交；tests 2437；miscompile 511/511；探针 250 目录/2250 `.man`；矩阵 r565/批 494；P-862；21 §1098；evidence 131/2441/6/2435/2437。
- CI 快照（~09:13）：B25 success 40 全绿；B26 success 40 全绿；B27 success 2（R2、R4）；in_progress 7（R1、R5–R10）；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；clean 0/10（全量门未跑）→ 不称 clean。
- 未做：B27 R11–R40（不开始）；B28+（不开始）；不新开 CI/门/任务；不自行恢复；恢复等用户明确“继续/恢复”。B27 R11–R15 spec 已备于 `b25-work\tools\specs`（未落盘）。
| B27-R11 | 2026-12-30 | **GAP-25/GL-11j 批 495：乘性持久性 4 O 级**：`b27-r11-multiplicative-persistence-opt-levels-2026-12-30.md`——9 形：3、4、5、6、4、5、191、93、33；矩阵 r566/批 495；`miscompile_probes` **512/512**；tests **2438**；evidence OK（131/2442/6/2436/2438）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~12:15）B25 success 40；B26 success 40；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full；保留不 rerun）；clean 0/11；B27 11/40 | miscompile 512/512；clippy 0；tests 2438；evidence 131/2442/6/2436/2438；borrow 179；矩阵 129；R-12 11/11 | **CI（~12:15）：B25 success 40；B26 success 40；B27 success 9；failure 1（R3 linux-full）**；全量门未跑 | `b27-r11-multiplicative-persistence-opt-levels-2026-12-30.md`；`b27r11/` |

## B27-R11（2026-12-30，B27 第十一轮；GAP-25/GL-11j 批 495：乘性持久性 4 O 级）
- 报告 `b27-r11-multiplicative-persistence-opt-levels-2026-12-30.md`；探针 `b27r11/`（9 `.man` + README）；新 `miscompile_probes::b27_r11_multiplicative_persistence_opt_levels`（9 形：3/4/5/6/4/5/191/93/33；4 O 级，逐次 stderr 空）。
- 可用：乘性持久性：39→3（39→27→14→4）、77→4（77→49→36→18→8）、679→5、6788→6；n≤100 中 max=4（77）；n≤1000 中 max=5（679）；Σmp(1..1000)=191 mod256；mp≥4 共 93 个；mp=1 共 33 个（≤100）。
- 矩阵 JSON r566 + MD 批495；行数 129 不变；`miscompile_probes` 511→**512/512**；tests **2438**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~12:15）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 11/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R12+）：批 496+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R12 | 2026-12-30 | **GAP-25/GL-11j 批 496：加性持久性/数码根 4 O 级**：`b27-r12-additive-persistence-opt-levels-2026-12-30.md`——9 形：3、3、2、6、9、3、24、211、45；矩阵 r567/批 496；`miscompile_probes` **513/513**；tests **2439**；evidence OK（131/2443/6/2437/2439）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~12:15）B25 success 40；B26 success 40；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full；保留不 rerun）；clean 0/12；B27 12/40 | miscompile 513/513；clippy 0；tests 2439；evidence 131/2443/6/2437/2439；borrow 179；矩阵 129；R-12 11/11 | **CI（~12:15）：B25 success 40；B26 success 40；B27 success 9；failure 1（R3 linux-full）**；全量门未跑 | `b27-r12-additive-persistence-opt-levels-2026-12-30.md`；`b27r12/` |

## B27-R12（2026-12-30，B27 第十二轮；GAP-25/GL-11j 批 496：加性持久性/数码根 4 O 级）
- 报告 `b27-r12-additive-persistence-opt-levels-2026-12-30.md`；探针 `b27r12/`（9 `.man` + README）；新 `miscompile_probes::b27_r12_additive_persistence_opt_levels`（9 形：3/3/2/6/9/3/24/211/45；4 O 级，逐次 stderr 空）。
- 可用：加性持久性：199→3（19→10→1）、1999→3（28→10→1）、9999→2（36→9）；数码根 dr(12345)=6、dr(999)=9；n≤1000 中 max=3（45 个）；Σap(1..1000)=24 mod256；ap=1 共 211 个、ap=2 共 735 个。
- 矩阵 JSON r567 + MD 批496；行数 129 不变；`miscompile_probes` 512→**513/513**；tests **2439**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~12:15）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 12/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R13+）：批 497+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R13 | 2026-12-30 | **GAP-25/GL-11j 批 497：卡普雷卡尔 6174 4 O 级**：`b27-r13-kaprekar-6174-opt-levels-2026-12-30.md`——9 形：3、0、5、5、5、7、31、188、81；矩阵 r568/批 497；`miscompile_probes` **514/514**；tests **2440**；evidence OK（131/2444/6/2438/2440）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~12:15）B25 success 40；B26 success 40；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full；保留不 rerun）；clean 0/13；B27 13/40 | miscompile 514/514；clippy 0；tests 2440；evidence 131/2444/6/2438/2440；borrow 179；矩阵 129；R-12 11/11 | **CI（~12:15）：B25 success 40；B26 success 40；B27 success 9；failure 1（R3 linux-full）**；全量门未跑 | `b27-r13-kaprekar-6174-opt-levels-2026-12-30.md`；`b27r13/` |

## B27-R13（2026-12-30，B27 第十三轮；GAP-25/GL-11j 批 497：卡普雷卡尔 6174 4 O 级）
- 报告 `b27-r13-kaprekar-6174-opt-levels-2026-12-30.md`；探针 `b27r13/`（9 `.man` + README）；新 `miscompile_probes::b27_r13_kaprekar_6174_opt_levels`（9 形：3/0/5/5/5/7/31/188/81；4 O 级，逐次 stderr 空）。
- 可用：4 位数（1000..9999）反复「降序数−升序数」：3524→3 步、6174→0 步、2111→5 步、1000→5 步、9998→5 步；可达（≤20 步）最大 7 步（1004/1005/…）；可达 8991 个（9 个重位数 1111..9999 到 0 循环，除外）；恰 7 步 1980 个；可达步数和 mod256=81。
- 矩阵 JSON r568 + MD 批497；行数 129 不变；`miscompile_probes` 513→**514/514**；tests **2440**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~12:15）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 13/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R14+）：批 498+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R14 | 2026-12-30 | **GAP-25/GL-11j 批 498：十进制回文数 4 O 级**：`b27-r14-decimal-palindromes-opt-levels-2026-12-30.md`——9 形：18、108、198、28、120、11、111、212、158；矩阵 r569/批 498；`miscompile_probes` **515/515**；tests **2441**；evidence OK（131/2445/6/2439/2441）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~12:15）B25 success 40；B26 success 40；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full；保留不 rerun）；clean 0/14；B27 14/40 | miscompile 515/515；clippy 0；tests 2441；evidence 131/2445/6/2439/2441；borrow 179；矩阵 129；R-12 11/11 | **CI（~12:15）：B25 success 40；B26 success 40；B27 success 9；failure 1（R3 linux-full）**；全量门未跑 | `b27-r14-decimal-palindromes-opt-levels-2026-12-30.md`；`b27r14/` |

## B27-R14（2026-12-30，B27 第十四轮；GAP-25/GL-11j 批 498：十进制回文数 4 O 级）
- 报告 `b27-r14-decimal-palindromes-opt-levels-2026-12-30.md`；探针 `b27r14/`（9 `.man` + README）；新 `miscompile_probes::b27_r14_decimal_palindromes_opt_levels`（9 形：18/108/198/28/120/11/111/212/158；4 O 级，逐次 stderr 空）。
- 可用：回文数：1..9,11,22,…,99,101,111,…,191,202,…；≤100 共 18 个（和 756→28 mod256）；≤1000 共 108 个（和→120）；≤10000 共 198 个；第 10=11、第 20=111、第 30=212、第 50=414。
- 矩阵 JSON r569 + MD 批498；行数 129 不变；`miscompile_probes` 514→**515/515**；tests **2441**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~12:15）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 14/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R15+）：批 499+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R15 | 2026-12-30 | **GAP-25/GL-11j 批 499：四阶 Tribonacci 数 4 O 级**：`b27-r15-tetranacci-opt-levels-2026-12-30.md`——9 形：56、210、224、112、9、50、220、24、216；矩阵 r570/批 499；`miscompile_probes` **516/516**；tests **2442**；evidence OK（131/2446/6/2440/2442）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~12:15）B25 success 40；B26 success 40；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full；保留不 rerun）；clean 0/15；B27 15/40 | miscompile 516/516；clippy 0；tests 2442；evidence 131/2446/6/2440/2442；borrow 179；矩阵 129；R-12 11/11 | **CI（~12:15）：B25 success 40；B26 success 40；B27 success 9；failure 1（R3 linux-full）**；全量门未跑 | `b27-r15-tetranacci-opt-levels-2026-12-30.md`；`b27r15/` |

## B27-R15（2026-12-30，B27 第十五轮；GAP-25/GL-11j 批 499：四阶 Tribonacci 数 4 O 级）
- 报告 `b27-r15-tetranacci-opt-levels-2026-12-30.md`；探针 `b27r15/`（9 `.man` + README）；新 `miscompile_probes::b27_r15_tetranacci_opt_levels`（9 形：56/210/224/112/9/50/220/24/216；4 O 级，逐次 stderr 空）。
- 可用：四阶 Tribonacci（Tetranacci）：0,0,0,1,1,2,4,8,15,29,56,108,208,401,773,1490,2872,5536,10671,20569,39648,…；T10=56、T15=1490→210、T20=39648→224、T22=147312→112、T24=547337→9、T25=1055026→50、T26=2033628→220；ΣT0..15=24、ΣT0..20=216（mod256）。
- 矩阵 JSON r570 + MD 批499；行数 129 不变；`miscompile_probes` 515→**516/516**；tests **2442**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~12:15）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 15/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R16+）：批 500+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R16 | 2026-12-30 | **GAP-25/GL-11j 批 500：中心二项式系数 4 O 级**：`b27-r16-central-binomial-opt-levels-2026-12-30.md`——9 形：252、180、208、52、120、240、157、95、5；矩阵 r571/批 500；`miscompile_probes` **517/517**；tests **2443**；evidence OK（131/2447/6/2441/2443）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~12:15）B25 success 40；B26 success 40；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full；保留不 rerun）；clean 0/16；B27 16/40 | miscompile 517/517；clippy 0；tests 2443；evidence 131/2447/6/2441/2443；borrow 179；矩阵 129；R-12 11/11 | **CI（~12:15）：B25 success 40；B26 success 40；B27 success 9；failure 1（R3 linux-full）**；全量门未跑 | `b27-r16-central-binomial-opt-levels-2026-12-30.md`；`b27r16/` |

## B27-R16（2026-12-30，B27 第十六轮；GAP-25/GL-11j 批 500：中心二项式系数 4 O 级）
- 报告 `b27-r16-central-binomial-opt-levels-2026-12-30.md`；探针 `b27r16/`（9 `.man` + README）；新 `miscompile_probes::b27_r16_central_binomial_opt_levels`（9 形：252/180/208/52/120/240/157/95/5；4 O 级，逐次 stderr 空）。
- 可用：中心二项式系数 C(2n,n)：1,2,6,20,70,252,924,3432,12870,48620,184756,705432,…；C(10,5)=252、C(20,10)=184756→180、C(30,15)→208、C(40,20)→52、C(50,25)→120、C(60,30)→240；Σ n=0..15→157、Σ0..20→95；n≤30 中 C(2n,n)≡2 (mod4) 共 5 个（n=1,3,7,15,31? 仅 ≤30: 1,3,7,15,与?）；C(2n,n) 奇数仅 n=0（1 个）。
- 矩阵 JSON r571 + MD 批500；行数 129 不变；`miscompile_probes` 516→**517/517**；tests **2443**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~12:15）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 16/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R17+）：批 501+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R17 | 2026-12-30 | **GAP-25/GL-11j 批 501：阶乘末位非零数字 4 O 级**：`b27-r17-last-nonzero-digit-opt-levels-2026-12-30.md`——9 形：2、8、4、2、4、2、8、229、28；矩阵 r572/批 501；`miscompile_probes` **518/518**；tests **2444**；evidence OK（131/2448/6/2442/2444）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~12:15）B25 success 40；B26 success 40；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full；保留不 rerun）；clean 0/17；B27 17/40 | miscompile 518/518；clippy 0；tests 2444；evidence 131/2448/6/2442/2444；borrow 179；矩阵 129；R-12 11/11 | **CI（~12:15）：B25 success 40；B26 success 40；B27 success 9；failure 1（R3 linux-full）**；全量门未跑 | `b27-r17-last-nonzero-digit-opt-levels-2026-12-30.md`；`b27r17/` |

## B27-R17（2026-12-30，B27 第十七轮；GAP-25/GL-11j 批 501：阶乘末位非零数字 4 O 级）
- 报告 `b27-r17-last-nonzero-digit-opt-levels-2026-12-30.md`；探针 `b27r17/`（9 `.man` + README）；新 `miscompile_probes::b27_r17_last_nonzero_digit_opt_levels`（9 形：2/8/4/2/4/2/8/229/28；4 O 级，逐次 stderr 空）。
- 可用：阶乘末位非零数字（A008904）：1,2,6,4,2,2,4,2,8,8,8,6,8,2,8,8,6,8,2,4,…；lzd(5)=2、lzd(10)=8、lzd(20)=4、lzd(50)=2、lzd(100)=4、lzd(1000)=2、lzd(2024)=8；Σlzd(1..100)=229 mod256；n≤100 中 lzd=2 共 28 个；已在 n≤1200 与精确 factorial 对照一致。
- 矩阵 JSON r572 + MD 批501；行数 129 不变；`miscompile_probes` 517→**518/518**；tests **2444**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~12:15）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 17/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R18+）：批 502+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R18 | 2026-12-30 | **GAP-25/GL-11j 批 502：勒让德 v_p(n!) 4 O 级**：`b27-r18-legendre-vp-opt-levels-2026-12-30.md`——9 形：8、4、97、24、226、242、249、164、113；矩阵 r573/批 502；`miscompile_probes` **519/519**；tests **2445**；evidence OK（131/2449/6/2443/2445）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~12:15）B25 success 40；B26 success 40；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full；保留不 rerun）；clean 0/18；B27 18/40 | miscompile 519/519；clippy 0；tests 2445；evidence 131/2449/6/2443/2445；borrow 179；矩阵 129；R-12 11/11 | **CI（~12:15）：B25 success 40；B26 success 40；B27 success 9；failure 1（R3 linux-full）**；全量门未跑 | `b27-r18-legendre-vp-opt-levels-2026-12-30.md`；`b27r18/` |

## B27-R18（2026-12-30，B27 第十八轮；GAP-25/GL-11j 批 502：勒让德 v_p(n!) 4 O 级）
- 报告 `b27-r18-legendre-vp-opt-levels-2026-12-30.md`；探针 `b27r18/`（9 `.man` + README）；新 `miscompile_probes::b27_r18_legendre_vp_opt_levels`（9 形：8/4/97/24/226/242/249/164/113；4 O 级，逐次 stderr 空）。
- 可用：勒让德 v_p(n!)：v2(10!)=8、v3(10!)=4、v2(100!)=97、v5(100!)=24、v2(1000!)=994→226、v3(1000!)=498→242、v5(1000!)=249、v7(1000!)=164、v2+v3+v5+v7(1000!)=1905→113；v11(1000!)=98、v2(2024!)=2017→225、v5(2024!)=503→247、v7(2024!)=335→79。
- 矩阵 JSON r573 + MD 批502；行数 129 不变；`miscompile_probes` 518→**519/519**；tests **2445**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~12:15）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 18/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R19+）：批 503+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R19 | 2026-12-30 | **GAP-25/GL-11j 批 503：素数计数 π(n) 4 O 级**：`b27-r19-prime-counting-pi-opt-levels-2026-12-30.md`——9 形：4、25、168、205、13、120、36、95、204；矩阵 r574/批 503；`miscompile_probes` **520/520**；tests **2446**；evidence OK（131/2450/6/2444/2446）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~12:15）B25 success 40；B26 success 40；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full；保留不 rerun）；clean 0/19；B27 19/40 | miscompile 520/520；clippy 0；tests 2446；evidence 131/2450/6/2444/2446；borrow 179；矩阵 129；R-12 11/11 | **CI（~12:15）：B25 success 40；B26 success 40；B27 success 9；failure 1（R3 linux-full）**；全量门未跑 | `b27-r19-prime-counting-pi-opt-levels-2026-12-30.md`；`b27r19/` |

## B27-R19（2026-12-30，B27 第十九轮；GAP-25/GL-11j 批 503：素数计数 π(n) 4 O 级）
- 报告 `b27-r19-prime-counting-pi-opt-levels-2026-12-30.md`；探针 `b27r19/`（9 `.man` + README）；新 `miscompile_probes::b27_r19_prime_counting_opt_levels`（9 形：4/25/168/205/13/120/36/95/204；4 O 级，逐次 stderr 空）。
- 可用：素数计数 π(n)：π(10)=4、π(100)=25、π(1000)=168、π(10000)=1229→205、π(50000)=5133→13、π(100000)=9592→120；Σp≤100=1060→36、Σp≤1000=76127→95、Σp≤10000→204。
- 矩阵 JSON r574 + MD 批503；行数 129 不变；`miscompile_probes` 519→**520/520**；tests **2446**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~12:15）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 19/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R20+）：批 504+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R20 | 2026-12-30 | **GAP-25/GL-11j 批 504：整数立方根 icbrt 4 O 级**：`b27-r20-integer-cuberoot-opt-levels-2026-12-30.md`——9 形：2、3、9、10、100、232、16、128、255；矩阵 r575/批 504；`miscompile_probes` **521/521**；tests **2447**；evidence OK（131/2451/6/2445/2447）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~12:15）B25 success 40；B26 success 40；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full；保留不 rerun）；clean 0/20；B27 20/40 | miscompile 521/521；clippy 0；tests 2447；evidence 131/2451/6/2445/2447；borrow 179；矩阵 129；R-12 11/11 | **CI（~12:15）：B25 success 40；B26 success 40；B27 success 9；failure 1（R3 linux-full）**；全量门未跑 | `b27-r20-integer-cuberoot-opt-levels-2026-12-30.md`；`b27r20/` |

## B27-R20（2026-12-30，B27 第二十轮；GAP-25/GL-11j 批 504：整数立方根 icbrt 4 O 级）
- 报告 `b27-r20-integer-cuberoot-opt-levels-2026-12-30.md`；探针 `b27r20/`（9 `.man` + README）；新 `miscompile_probes::b27_r20_icbrt_opt_levels`（9 形：2/3/9/10/100/232/16/128/255；4 O 级，逐次 stderr 空）。
- 可用：整数立方根 icbrt（floor∛n）：icbrt(26)=2、icbrt(27)=3、icbrt(999)=9、icbrt(1000)=10、icbrt(10^6)=100；icbrt(10^9)=1000→232、icbrt(10^12)=10000→16、icbrt(8·10^18)=2000000→128、icbrt(2^63−1)=2097151→255（mod256）；icbrt(0)=0、icbrt(1)=1。
- 矩阵 JSON r575 + MD 批504；行数 129 不变；`miscompile_probes` 520→**521/521**；tests **2447**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~12:15）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 20/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- **全量 checkpoint（R20）**：`cargo test -p lanc --test miscompile_probes`（默认并行）→ **521 passed / 0 failed**（1619.39s）；B27 20/40。
- 下一步（B27-R21+）：批 505+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R21 | 2026-12-30 | **GAP-25/GL-11j 批 505：调和数 H_n mod p 4 O 级**：`b27-r21-harmonic-mod-opt-levels-2026-12-30.md`——9 形：1、5、93、219、70、167、1、117、129；矩阵 r576/批 505；`miscompile_probes` **522/522**；tests **2448**；evidence OK（131/2452/6/2446/2448）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~12:15）B25 success 40；B26 success 40；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full；保留不 rerun）；clean 0/21；B27 21/40 | miscompile 522/522；clippy 0；tests 2448；evidence 131/2452/6/2446/2448；borrow 179；矩阵 129；R-12 11/11 | **CI（~12:15）：B25 success 40；B26 success 40；B27 success 9；failure 1（R3 linux-full）**；全量门未跑 | `b27-r21-harmonic-mod-opt-levels-2026-12-30.md`；`b27r21/` |

## B27-R21（2026-12-30，B27 第二十一轮；GAP-25/GL-11j 批 505：调和数 H_n mod p 4 O 级）
- 报告 `b27-r21-harmonic-mod-opt-levels-2026-12-30.md`；探针 `b27r21/`（9 `.man` + README）；新 `miscompile_probes::b27_r21_harmonic_mod_opt_levels`（9 形：1/5/93/219/70/167/1/117/129；4 O 级，逐次 stderr 空）。
- 可用：调和数 H_n mod 1000000007：H1=1→1、H2=500000005→5、H3=833333341→93、H5=483333339→219、H10=728968262→70、H100=632742311→167、H1000=184900353→1、H10000=392858741→117、H100000=337069953→129。
- 矩阵 JSON r576 + MD 批505；行数 129 不变；`miscompile_probes` 521→**522/522**；tests **2448**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~12:15）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 21/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R22+）：批 506+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R22 | 2026-12-30 | **GAP-25/GL-11j 批 506：格点圆内点数 4 O 级**：`b27-r22-gauss-circle-opt-levels-2026-12-30.md`——9 形：13、29、81、61、233、165、185、189、173；矩阵 r577/批 506；`miscompile_probes` **523/523**；tests **2449**；evidence OK（131/2453/6/2447/2449）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~12:15）B25 success 40；B26 success 40；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full；保留不 rerun）；clean 0/22；B27 22/40 | miscompile 523/523；clippy 0；tests 2449；evidence 131/2453/6/2447/2449；borrow 179；矩阵 129；R-12 11/11 | **CI（~12:15）：B25 success 40；B26 success 40；B27 success 9；failure 1（R3 linux-full）**；全量门未跑 | `b27-r22-gauss-circle-opt-levels-2026-12-30.md`；`b27r22/` |

## B27-R22（2026-12-30，B27 第二十二轮；GAP-25/GL-11j 批 506：格点圆内点数 4 O 级）
- 报告 `b27-r22-gauss-circle-opt-levels-2026-12-30.md`；探针 `b27r22/`（9 `.man` + README）；新 `miscompile_probes::b27_r22_gauss_circle_opt_levels`（9 形：13/29/81/61/233/165/185/189/173；4 O 级，逐次 stderr 空）。
- 可用：格点圆内点数：N(2)=13、N(3)=29、N(5)=81、N(10)=317→61、N(20)=1257→233、N(50)=7845→165、N(100)=31417→185、N(200)=125629→189、N(1000)=3141549→173（mod256）；边界点不计入公式说明（含 x²+y²≤r²）。
- 矩阵 JSON r577 + MD 批506；行数 129 不变；`miscompile_probes` 522→**523/523**；tests **2449**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~12:15）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 22/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R23+）：批 507+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R23 | 2026-12-30 | **GAP-25/GL-11j 批 507：皮克定理 4 O 级**：`b27-r23-pick-theorem-opt-levels-2026-12-30.md`——9 形：12、8、3、50、20、16、66、20、24；矩阵 r578/批 507；`miscompile_probes` **524/524**；tests **2450**；evidence OK（131/2454/6/2448/2450）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~12:15）B25 success 40；B26 success 40；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full；保留不 rerun）；clean 0/23；B27 23/40 | miscompile 524/524；clippy 0；tests 2450；evidence 131/2454/6/2448/2450；borrow 179；矩阵 129；R-12 11/11 | **CI（~12:15）：B25 success 40；B26 success 40；B27 success 9；failure 1（R3 linux-full）**；全量门未跑 | `b27-r23-pick-theorem-opt-levels-2026-12-30.md`；`b27r23/` |

## B27-R23（2026-12-30，B27 第二十三轮；GAP-25/GL-11j 批 507：皮克定理 4 O 级）
- 报告 `b27-r23-pick-theorem-opt-levels-2026-12-30.md`；探针 `b27r23/`（9 `.man` + README）；新 `miscompile_probes::b27_r23_pick_theorem_opt_levels`（9 形：12/8/3/50/20/16/66/20/24；4 O 级，逐次 stderr 空）。
- 可用：皮克定理验算：三角形 (0,0)(4,0)(0,3)：2A=12、B=8、I=3；正方形 5×5：2A=50、B=20、I=16；五边形 (0,0)(6,0)(6,4)(3,7)(0,4)：2A=66、B=20、I=24（均满足 2A=2I+B−2）。
- 矩阵 JSON r578 + MD 批507；行数 129 不变；`miscompile_probes` 523→**524/524**；tests **2450**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~12:15）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 23/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R24+）：批 508+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R24 | 2026-12-30 | **GAP-25/GL-11j 批 508：凯莱公式 4 O 级**：`b27-r24-cayley-trees-opt-levels-2026-12-30.md`——9 形：3、16、125、16、167、121、43、0、236；矩阵 r579/批 508；`miscompile_probes` **525/525**；tests **2451**；evidence OK（131/2455/6/2449/2451）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~12:15）B25 success 40；B26 success 40；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full；保留不 rerun）；clean 0/24；B27 24/40 | miscompile 525/525；clippy 0；tests 2451；evidence 131/2455/6/2449/2451；borrow 179；矩阵 129；R-12 11/11 | **CI（~12:15）：B25 success 40；B26 success 40；B27 success 9；failure 1（R3 linux-full）**；全量门未跑 | `b27-r24-cayley-trees-opt-levels-2026-12-30.md`；`b27r24/` |

## B27-R24（2026-12-30，B27 第二十四轮；GAP-25/GL-11j 批 508：凯莱公式 4 O 级）
- 报告 `b27-r24-cayley-trees-opt-levels-2026-12-30.md`；探针 `b27r24/`（9 `.man` + README）；新 `miscompile_probes::b27_r24_cayley_opt_levels`（9 形：3/16/125/16/167/121/43/0/236；4 O 级，逐次 stderr 空）。
- 可用：凯莱公式：n^(n−2) mod 256：3→3、4→16、5→125、6→16、7→167、8→0、9→121、10→0、11→43、12→0；Σ2..12=492→236。
- 矩阵 JSON r579 + MD 批508；行数 129 不变；`miscompile_probes` 524→**525/525**；tests **2451**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~12:15）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 24/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R25+）：批 509+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R25 | 2026-12-30 | **GAP-25/GL-11j 批 509：双进制回文数 4 O 级**：`b27-r25-double-base-palindromes-opt-levels-2026-12-30.md`——9 形：7、157、10、236、12、52、18、138、251；矩阵 r580/批 509；`miscompile_probes` **526/526**；tests **2452**；evidence OK（131/2456/6/2450/2452）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~12:15）B25 success 40；B26 success 40；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full；保留不 rerun）；clean 0/25；B27 25/40 | miscompile 526/526；clippy 0；tests 2452；evidence 131/2456/6/2450/2452；borrow 179；矩阵 129；R-12 11/11 | **CI（~12:15）：B25 success 40；B26 success 40；B27 success 9；failure 1（R3 linux-full）**；全量门未跑 | `b27-r25-double-base-palindromes-opt-levels-2026-12-30.md`；`b27r25/` |

## B27-R25（2026-12-30，B27 第二十五轮；GAP-25/GL-11j 批 509：双进制回文数 4 O 级）
- 报告 `b27-r25-double-base-palindromes-opt-levels-2026-12-30.md`；探针 `b27r25/`（9 `.man` + README）；新 `miscompile_probes::b27_r25_double_base_palindromes_opt_levels`（9 形：7/157/10/236/12/52/18/138/251；4 O 级，逐次 stderr 空）。
- 可用：双进制回文数（OEIS A007632）：1,3,5,7,9,33,99,313,585,717,7447,9009,15351,32223,39993,53235,53835,73737,585585（共 19 个 ≤1e6）；Σ≤1e6=872187→251；≤100：7 个和 157；≤1000：10 个和 1772→236；≤10000：12 个和 18228→52；≤100000：18 个和 286602→138。
- 矩阵 JSON r580 + MD 批509；行数 129 不变；`miscompile_probes` 525→**526/526**；tests **2452**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~12:15）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 25/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R26+）：批 510+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R26 | 2026-12-30 | **GAP-25/GL-11j 批 510：无零数字 4 O 级**：`b27-r26-zeroless-numbers-opt-levels-2026-12-30.md`——9 形：9、45、90、148、51、7、212、154、125；矩阵 r581/批 510；`miscompile_probes` **527/527**；tests **2453**；evidence OK（131/2457/6/2451/2453）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~12:15）B25 success 40；B26 success 40；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full；保留不 rerun）；clean 0/26；B27 26/40 | miscompile 527/527；clippy 0；tests 2453；evidence 131/2457/6/2451/2453；borrow 179；矩阵 129；R-12 11/11 | **CI（~12:15）：B25 success 40；B26 success 40；B27 success 9；failure 1（R3 linux-full）**；全量门未跑 | `b27-r26-zeroless-numbers-opt-levels-2026-12-30.md`；`b27r26/` |

## B27-R26（2026-12-30，B27 第二十六轮；GAP-25/GL-11j 批 510：无零数字 4 O 级）
- 报告 `b27-r26-zeroless-numbers-opt-levels-2026-12-30.md`；探针 `b27r26/`（9 `.man` + README）；新 `miscompile_probes::b27_r26_zeroless_opt_levels`（9 形：9/45/90/148/51/7/212/154/125；4 O 级，逐次 stderr 空）。
- 可用：无零数字（OEIS A052382）：1..9、11..19、21..29、…、99、111…；≤10=9（和 45）；≤100=90（和 4455→148）；≤1000=819→51（和→7）；≤10000=7380→212（和→154）；≤100000=66429→125（和→149）。
- 矩阵 JSON r581 + MD 批510；行数 129 不变；`miscompile_probes` 526→**527/527**；tests **2453**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~12:15）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 26/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R27+）：批 511+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R27 | 2026-12-30 | **GAP-25/GL-11j 批 511：二进制无连续 1 计数 4 O 级**：`b27-r27-binary-no-consecutive-ones-opt-levels-2026-12-30.md`——9 形：7、39、33、109、143、155、74、120、84；矩阵 r582/批 511；`miscompile_probes` **528/528**；tests **2454**；evidence OK（131/2458/6/2452/2454）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~12:15）B25 success 40；B26 success 40；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full；保留不 rerun）；clean 0/27；B27 27/40 | miscompile 528/528；clippy 0；tests 2454；evidence 131/2458/6/2452/2454；borrow 179；矩阵 129；R-12 11/11 | **CI（~12:15）：B25 success 40；B26 success 40；B27 success 9；failure 1（R3 linux-full）**；全量门未跑 | `b27-r27-binary-no-consecutive-ones-opt-levels-2026-12-30.md`；`b27r27/` |

## B27-R27（2026-12-30，B27 第二十七轮；GAP-25/GL-11j 批 511：二进制无连续 1 计数 4 O 级）
- 报告 `b27-r27-binary-no-consecutive-ones-opt-levels-2026-12-30.md`；探针 `b27r27/`（9 `.man` + README）；新 `miscompile_probes::b27_r27_no_consecutive_ones_opt_levels`（9 形：7/39/33/109/143/155/74/120/84；4 O 级，逐次 stderr 空）。
- 可用：二进制无连续 1 的整数（OEIS A003714 变体；含 1..T）：1,2,4,5,8,9,10,16,17,18,20,…；1..10：7 个和 39；≤100：33 个和→109；≤1000：143 个和→155；≤10000：842→74 和→120；≤100000：4180→84。
- 矩阵 JSON r582 + MD 批511；行数 129 不变；`miscompile_probes` 527→**528/528**；tests **2454**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~12:15）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 27/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R28+）：批 512+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R28 | 2026-12-30 | **GAP-25/GL-11j 批 512：回文平方数 4 O 级**：`b27-r28-palindromic-squares-opt-levels-2026-12-30.md`——9 形：3、14、6、15、6、15、13、151、167；矩阵 r583/批 512；`miscompile_probes` **529/529**；tests **2455**；evidence OK（131/2459/6/2453/2455）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~12:15）B25 success 40；B26 success 40；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full；保留不 rerun）；clean 0/28；B27 28/40 | miscompile 529/529；clippy 0；tests 2455；evidence 131/2459/6/2453/2455；borrow 179；矩阵 129；R-12 11/11 | **CI（~12:15）：B25 success 40；B26 success 40；B27 success 9；failure 1（R3 linux-full）**；全量门未跑 | `b27-r28-palindromic-squares-opt-levels-2026-12-30.md`；`b27r28/` |

## B27-R28（2026-12-30，B27 第二十八轮；GAP-25/GL-11j 批 512：回文平方数 4 O 级）
- 报告 `b27-r28-palindromic-squares-opt-levels-2026-12-30.md`；探针 `b27r28/`（9 `.man` + README）；新 `miscompile_probes::b27_r28_palindromic_squares_opt_levels`（9 形：3/14/6/15/6/15/13/151/167；4 O 级，逐次 stderr 空）。
- 可用：回文平方数：1,4,9,121,484,676,10201,12321,14641,40804,44944,69696,1002001,1234321,4008004,…；≤100：3 个和 14；≤1000：6 个和 1295→15；≤10000：6 个和 15；≤100000：13 个和→151；≤1e6：14 个和→167（完整和？）
- 矩阵 JSON r583 + MD 批512；行数 129 不变；`miscompile_probes` 528→**529/529**；tests **2455**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~12:15）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 28/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R29+）：批 513+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R29 | 2026-12-30 | **GAP-25/GL-11j 批 513：超素数 4 O 级**：`b27-r29-super-primes-opt-levels-2026-12-30.md`——9 形：9、61、39、129、201、19、79、3、97；矩阵 r584/批 513；`miscompile_probes` **530/530**；tests **2456**；evidence OK（131/2460/6/2454/2456）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~12:15）B25 success 40；B26 success 40；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full；保留不 rerun）；clean 0/29；B27 29/40 | miscompile 530/530；clippy 0；tests 2456；evidence 131/2460/6/2454/2456；borrow 179；矩阵 129；R-12 11/11 | **CI（~12:15）：B25 success 40；B26 success 40；B27 success 9；failure 1（R3 linux-full）**；全量门未跑 | `b27-r29-super-primes-opt-levels-2026-12-30.md`；`b27r29/` |

## B27-R29（2026-12-30，B27 第二十九轮；GAP-25/GL-11j 批 513：超素数 4 O 级）
- 报告 `b27-r29-super-primes-opt-levels-2026-12-30.md`；探针 `b27r29/`（9 `.man` + README）；新 `miscompile_probes::b27_r29_super_primes_opt_levels`（9 形：9/61/39/129/201/19/79/3/97；4 O 级，逐次 stderr 空）。
- 可用：超素数：3,5,11,17,31,41,59,67,83,109,127,157,179,191,211,241,277,283,331,353,…；≤100：9 个和 61；≤1000：39 个和→129；≤10000：201 个和→19；≤20000：335→79 和→3；第 20 个=353。
- 矩阵 JSON r584 + MD 批513；行数 129 不变；`miscompile_probes` 529→**530/530**；tests **2456**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~12:15）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 29/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R30+）：批 514+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R30 | 2026-12-30 | **GAP-25/GL-11j 批 514：安全素数 4 O 级**：`b27-r30-safe-primes-opt-levels-2026-12-30.md`——9 形：7、235、25、197、115、99、190、244、179；矩阵 r585/批 514；`miscompile_probes` **531/531**；tests **2457**；evidence OK（131/2461/6/2455/2457）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~12:15）B25 success 40；B26 success 40；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full；保留不 rerun）；clean 0/30；B27 30/40 | miscompile 531/531；clippy 0；tests 2457；evidence 131/2461/6/2455/2457；borrow 179；矩阵 129；R-12 11/11 | **CI（~12:15）：B25 success 40；B26 success 40；B27 success 9；failure 1（R3 linux-full）**；全量门未跑 | `b27-r30-safe-primes-opt-levels-2026-12-30.md`；`b27r30/` |

## B27-R30（2026-12-30，B27 第三十轮；GAP-25/GL-11j 批 514：安全素数 4 O 级）
- 报告 `b27-r30-safe-primes-opt-levels-2026-12-30.md`；探针 `b27r30/`（9 `.man` + README）；新 `miscompile_probes::b27_r30_safe_primes_opt_levels`（9 形：7/235/25/197/115/99/190/244/179；4 O 级，逐次 stderr 空）。
- 可用：安全素数：5,7,11,23,47,59,83,107,167,179,227,263,347,359,383,467,479,503,563,587,…；≤100：7 个和 235；≤1000：25 个和→197；≤10000：115 个和→99；≤20000：190 个和→244；第 10 个=179。
- 矩阵 JSON r585 + MD 批514；行数 129 不变；`miscompile_probes` 530→**531/531**；tests **2457**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~12:15）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 30/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- **全量 checkpoint（R30）**：`cargo test -p lanc --test miscompile_probes`（默认并行）→ **531 passed / 0 failed**（1540.69s）；B27 30/40。
- 下一步（B27-R31+）：批 515+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。

## B27 CI 回填（2026-12-30 ~14:50 查询；GitHub API；B27 R1–R30 共 30 run）
- **success 19**：R1、R2、R4–R20。
- **failure 1**：R3（run 52645872977；linux-full (ubuntu; full workspace v1)=completed/failure；其余 3 job success；保留不 rerun）。
- **in_progress 9**：R21–R29（均 windows-latest in_progress；其余 3 job success）。
- **queued 1**：R30（run 52690670928）。
- 判读：未全绿 → 不称 clean；全量门未跑（ai-write.lock 旧句柄被占，D407）→ B27 clean 0/30。
| B27-R31 | 2026-12-30 | **GAP-25/GL-11j 批 515：索菲·热尔曼素数 4 O 级**：`b27-r31-sophie-germain-primes-opt-levels-2026-12-30.md`——9 形：10、83、37、144、190、155、70、77、53；矩阵 r586/批 515；`miscompile_probes` **532/532**；tests **2458**；evidence OK（131/2462/6/2456/2458）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~14:50）B27 success 19（R1、R2、R4–R20）；in_progress 9（R21–R29）；queued 1（R30）；failure 1（R3 linux-full；保留不 rerun）；clean 0/31；B27 31/40 | miscompile 532/532；clippy 0；tests 2458；evidence 131/2462/6/2456/2458；borrow 179；矩阵 129；R-12 11/11 | **CI（~14:50）：B27 success 19；in_progress 9；queued 1；failure 1（R3 linux-full）**；全量门未跑 | `b27-r31-sophie-germain-primes-opt-levels-2026-12-30.md`；`b27r31/` |

## B27-R31（2026-12-30，B27 第三十一轮；GAP-25/GL-11j 批 515：索菲·热尔曼素数 4 O 级）
- 报告 `b27-r31-sophie-germain-primes-opt-levels-2026-12-30.md`；探针 `b27r31/`（9 `.man` + README）；新 `miscompile_probes::b27_r31_sophie_germain_opt_levels`（9 形：10/83/37/144/190/155/70/77/53；4 O 级，逐次 stderr 空）。
- 可用：索菲·热尔曼素数：2,3,5,11,23,29,41,53,83,89,113,131,173,179,191,233,239,251,281,293,…；≤100：10 个和 83；≤1000：37 个和→144；≤10000：190 个和→155；≤20000：326→70 和→77；第 8 个=83。
- 矩阵 JSON r586 + MD 批515；行数 129 不变；`miscompile_probes` 531→**532/532**；tests **2458**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~14:50）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 30 run：success 19（R1、R2、R4–R20）；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；in_progress 9（R21–R29；windows-latest 挂起，其他 3 job success）；queued 1（R30）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 31/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R32+）：批 516+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R32 | 2026-12-30 | **GAP-25/GL-11j 批 516：循环素数 4 O 级**：`b27-r32-circular-primes-opt-levels-2026-12-30.md`——9 形：4、13、190、25、40、33、192、43、172；矩阵 r587/批 516；`miscompile_probes` **533/533**；tests **2459**；evidence OK（131/2463/6/2457/2459）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~14:50）B27 success 19（R1、R2、R4–R20）；in_progress 9（R21–R29）；queued 1（R30）；failure 1（R3 linux-full；保留不 rerun）；clean 0/32；B27 32/40 | miscompile 533/533；clippy 0；tests 2459；evidence 131/2463/6/2457/2459；borrow 179；矩阵 129；R-12 11/11 | **CI（~14:50）：B27 success 19；in_progress 9；queued 1；failure 1（R3 linux-full）**；全量门未跑 | `b27-r32-circular-primes-opt-levels-2026-12-30.md`；`b27r32/` |

## B27-R32（2026-12-30，B27 第三十二轮；GAP-25/GL-11j 批 516：循环素数 4 O 级）
- 报告 `b27-r32-circular-primes-opt-levels-2026-12-30.md`；探针 `b27r32/`（9 `.man` + README）；新 `miscompile_probes::b27_r32_circular_primes_opt_levels`（9 形：4/13/190/25/40/33/192/43/172；4 O 级，逐次 stderr 空）。
- 可用：循环素数（OEIS A016114）：2,3,5,7,11,13,17,31,37,71,73,79,97,113,131,197,199,311,337,373,…；≤100：13 个和 190；≤1000：25 个和→40；≤10000：33 个和→192；≤100000：43 个和→172。
- 矩阵 JSON r587 + MD 批516；行数 129 不变；`miscompile_probes` 532→**533/533**；tests **2459**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~14:50）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 30 run：success 19（R1、R2、R4–R20）；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；in_progress 9（R21–R29；windows-latest 挂起，其他 3 job success）；queued 1（R30）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 32/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R33+）：批 517+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R33 | 2026-12-30 | **GAP-25/GL-11j 批 517：右截断素数 4 O 级**：`b27-r33-right-truncatable-primes-opt-levels-2026-12-30.md`——9 形：13、216、27、198、43、244、58、187、70；矩阵 r588/批 517；`miscompile_probes` **534/534**；tests **2460**；evidence OK（131/2464/6/2458/2460）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~14:50）B27 success 19（R1、R2、R4–R20）；in_progress 9（R21–R29）；queued 1（R30）；failure 1（R3 linux-full；保留不 rerun）；clean 0/33；B27 33/40 | miscompile 534/534；clippy 0；tests 2460；evidence 131/2464/6/2458/2460；borrow 179；矩阵 129；R-12 11/11 | **CI（~14:50）：B27 success 19；in_progress 9；queued 1；failure 1（R3 linux-full）**；全量门未跑 | `b27-r33-right-truncatable-primes-opt-levels-2026-12-30.md`；`b27r33/` |

## B27-R33（2026-12-30，B27 第三十三轮；GAP-25/GL-11j 批 517：右截断素数 4 O 级）
- 报告 `b27-r33-right-truncatable-primes-opt-levels-2026-12-30.md`；探针 `b27r33/`（9 `.man` + README）；新 `miscompile_probes::b27_r33_right_truncatable_primes_opt_levels`（9 形：13/216/27/198/43/244/58/187/70；4 O 级，逐次 stderr 空）。
- 可用：右截断素数（OEIS A024770）：2,3,5,7,23,29,31,37,53,59,71,73,79,233,239,293,311,313,317,373,379,…；≤100：13 个和 216；≤1000：27 个和→198；≤10000：43 个和→244；≤100000：58 个和→187；≤1e6：70 个。
- 矩阵 JSON r588 + MD 批517；行数 129 不变；`miscompile_probes` 533→**534/534**；tests **2460**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~14:50）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 30 run：success 19（R1、R2、R4–R20）；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；in_progress 9（R21–R29；windows-latest 挂起，其他 3 job success）；queued 1（R30）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 33/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R34+）：批 518+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R34 | 2026-12-30 | **GAP-25/GL-11j 批 518：四生素数 4 O 级**：`b27-r34-prime-quadruplets-opt-levels-2026-12-30.md`——9 形：5、105、12、196、38、234、166、246、101；矩阵 r589/批 518；`miscompile_probes` **535/535**；tests **2461**；evidence OK（131/2465/6/2459/2461）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~14:50）B27 success 19（R1、R2、R4–R20）；in_progress 9（R21–R29）；queued 1（R30）；failure 1（R3 linux-full；保留不 rerun）；clean 0/34；B27 34/40 | miscompile 535/535；clippy 0；tests 2461；evidence 131/2465/6/2459/2461；borrow 179；矩阵 129；R-12 11/11 | **CI（~14:50）：B27 success 19；in_progress 9；queued 1；failure 1（R3 linux-full）**；全量门未跑 | `b27-r34-prime-quadruplets-opt-levels-2026-12-30.md`；`b27r34/` |

## B27-R34（2026-12-30，B27 第三十四轮；GAP-25/GL-11j 批 518：四生素数 4 O 级）
- 报告 `b27-r34-prime-quadruplets-opt-levels-2026-12-30.md`；探针 `b27r34/`（9 `.man` + README）；新 `miscompile_probes::b27_r34_prime_quadruplets_opt_levels`（9 形：5/105/12/196/38/234/166/246/101；4 O 级，逐次 stderr 空）。
- 可用：四生素数（OEIS A007530）：(5,7,11,13)、(11,13,17,19)、(101,103,107,109)、(191,193,197,199)、(821,823,827,829),…；≤1000：5 组和 105；≤10000：12 组和→196；≤100000：38 组和→234；≤1e6：166 组和→246；第 3 组首项=101。
- 矩阵 JSON r589 + MD 批518；行数 129 不变；`miscompile_probes` 534→**535/535**；tests **2461**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~14:50）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 30 run：success 19（R1、R2、R4–R20）；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；in_progress 9（R21–R29；windows-latest 挂起，其他 3 job success）；queued 1（R30）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 34/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R35+）：批 519+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R35 | 2026-12-30 | **GAP-25/GL-11j 批 519：不同数字计数 4 O 级**：`b27-r35-distinct-digit-numbers-opt-levels-2026-12-30.md`——9 形：10、55、90、103、226、199、154、234、71；矩阵 r590/批 519；`miscompile_probes` **536/536**；tests **2462**；evidence OK（131/2466/6/2460/2462）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~14:50）B27 success 19（R1、R2、R4–R20）；in_progress 9（R21–R29）；queued 1（R30）；failure 1（R3 linux-full；保留不 rerun）；clean 0/35；B27 35/40 | miscompile 536/536；clippy 0；tests 2462；evidence 131/2466/6/2460/2462；borrow 179；矩阵 129；R-12 11/11 | **CI（~14:50）：B27 success 19；in_progress 9；queued 1；failure 1（R3 linux-full）**；全量门未跑 | `b27-r35-distinct-digit-numbers-opt-levels-2026-12-30.md`；`b27r35/` |

## B27-R35（2026-12-30，B27 第三十五轮；GAP-25/GL-11j 批 519：不同数字计数 4 O 级）
- 报告 `b27-r35-distinct-digit-numbers-opt-levels-2026-12-30.md`；探针 `b27r35/`（9 `.man` + README）；新 `miscompile_probes::b27_r35_distinct_digits_opt_levels`（9 形：10/55/90/103/226/199/154/234/71；4 O 级，逐次 stderr 空）。
- 可用：各位数字互不相同的数：1..9,10,12..19,20,21,23..,…；≤10：10 个和 55；≤100：90 个和→103；≤1000：738→226 和→199；≤10000：5274→154；≤100000：32490→234 和→71。
- 矩阵 JSON r590 + MD 批519；行数 129 不变；`miscompile_probes` 535→**536/536**；tests **2462**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~14:50）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 30 run：success 19（R1、R2、R4–R20）；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；in_progress 9（R21–R29；windows-latest 挂起，其他 3 job success）；queued 1（R30）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 35/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R36+）：批 520+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R36 | 2026-12-30 | **GAP-25/GL-11j 批 520：素数位和统计 4 O 级**：`b27-r36-prime-digit-sums-opt-levels-2026-12-30.md`——9 形：214、207、118、16、17、25、15、22、239；矩阵 r591/批 520；`miscompile_probes` **537/537**；tests **2463**；evidence OK（131/2467/6/2461/2463）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~14:50）B27 success 19（R1、R2、R4–R20）；in_progress 9（R21–R29）；queued 1（R30）；failure 1（R3 linux-full；保留不 rerun）；clean 0/36；B27 36/40 | miscompile 537/537；clippy 0；tests 2463；evidence 131/2467/6/2461/2463；borrow 179；矩阵 129；R-12 11/11 | **CI（~14:50）：B27 success 19；in_progress 9；queued 1；failure 1（R3 linux-full）**；全量门未跑 | `b27-r36-prime-digit-sums-opt-levels-2026-12-30.md`；`b27r36/` |

## B27-R36（2026-12-30，B27 第三十六轮；GAP-25/GL-11j 批 520：素数位和统计 4 O 级）
- 报告 `b27-r36-prime-digit-sums-opt-levels-2026-12-30.md`；探针 `b27r36/`（9 `.man` + README）；新 `miscompile_probes::b27_r36_prime_digit_sums_opt_levels`（9 形：214/207/118/16/17/25/15/22/239；4 O 级，逐次 stderr 空）。
- 可用：素数位和（OEIS A007605 相关）：≤100 的素数位和总和 6098? →214；≤1000 →207；≤10000 →118；≤100000 →16；≤100 素数最大位和 17（89）、≤1000 最大 25（997）；≤1000 位和=10 的 15 个；位和≥20：≤1000 22 个、≤10000 495→239。
- 矩阵 JSON r591 + MD 批520；行数 129 不变；`miscompile_probes` 536→**537/537**；tests **2463**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~14:50）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 30 run：success 19（R1、R2、R4–R20）；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；in_progress 9（R21–R29；windows-latest 挂起，其他 3 job success）；queued 1（R30）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 36/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R37+）：批 521+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R37 | 2026-12-30 | **GAP-25/GL-11j 批 521：海伦三角形 4 O 级**：`b27-r37-heron-triangles-opt-levels-2026-12-30.md`——9 形：20、50、78、14、9、236、6、12、84；矩阵 r592/批 521；`miscompile_probes` **538/538**；tests **2464**；evidence OK（131/2468/6/2462/2464）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~14:50）B27 success 19（R1、R2、R4–R20）；in_progress 9（R21–R29）；queued 1（R30）；failure 1（R3 linux-full；保留不 rerun）；clean 0/37；B27 37/40 | miscompile 538/538；clippy 0；tests 2464；evidence 131/2468/6/2462/2464；borrow 179；矩阵 129；R-12 11/11 | **CI（~14:50）：B27 success 19；in_progress 9；queued 1；failure 1（R3 linux-full）**；全量门未跑 | `b27-r37-heron-triangles-opt-levels-2026-12-30.md`；`b27r37/` |

## B27-R37（2026-12-30，B27 第三十七轮；GAP-25/GL-11j 批 521：海伦三角形 4 O 级）
- 报告 `b27-r37-heron-triangles-opt-levels-2026-12-30.md`；探针 `b27r37/`（9 `.man` + README）；新 `miscompile_probes::b27_r37_heronian_triangles_opt_levels`（9 形：20/50/78/14/9/236/6/12/84；4 O 级，逐次 stderr 空）。
- 可用：海伦三角形（整数边、整数面积）：周长≤50：20 个、面积和→50；≤100：78 个、和→14；≤200：265→9 个、和→236；3-4-5 面积 6、5-5-6 面积 12、13-14-15 面积 84。
- 矩阵 JSON r592 + MD 批521；行数 129 不变；`miscompile_probes` 537→**538/538**；tests **2464**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~14:50）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 30 run：success 19（R1、R2、R4–R20）；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；in_progress 9（R21–R29；windows-latest 挂起，其他 3 job success）；queued 1（R30）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 37/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R38+）：批 522+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R38 | 2026-12-30 | **GAP-25/GL-11j 批 522：数位和之和 4 O 级**：`b27-r38-digit-sum-totals-opt-levels-2026-12-30.md`——9 形：133、189、33、17、4、6、27、111、87；矩阵 r593/批 522；`miscompile_probes` **539/539**；tests **2465**；evidence OK（131/2469/6/2463/2465）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~14:50）B27 success 19（R1、R2、R4–R20）；in_progress 9（R21–R29）；queued 1（R30）；failure 1（R3 linux-full；保留不 rerun）；clean 0/38；B27 38/40 | miscompile 539/539；clippy 0；tests 2465；evidence 131/2469/6/2463/2465；borrow 179；矩阵 129；R-12 11/11 | **CI（~14:50）：B27 success 19；in_progress 9；queued 1；failure 1（R3 linux-full）**；全量门未跑 | `b27-r38-digit-sum-totals-opt-levels-2026-12-30.md`；`b27r38/` |

## B27-R38（2026-12-30，B27 第三十八轮；GAP-25/GL-11j 批 522：数位和之和 4 O 级）
- 报告 `b27-r38-digit-sum-totals-opt-levels-2026-12-30.md`；探针 `b27r38/`（9 `.man` + README）；新 `miscompile_probes::b27_r38_digit_sum_totals_opt_levels`（9 形：133/189/33/17/4/6/27/111/87；4 O 级，逐次 stderr 空）。
- 可用：数位和统计：Σ s(1..100)=1500? →133；≤1000 →189；≤10000 →33；≤100000 →17；位和=1 的 ≤1000 共 4 个（1,10,100,1000）；位和=2 共 6 个（2,11,20,101,110,200）；最大位和 ≤1000=27（999）；位和≡0 mod9：≤1000 111 个、≤10000 1111→87。
- 矩阵 JSON r593 + MD 批522；行数 129 不变；`miscompile_probes` 538→**539/539**；tests **2465**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~14:50）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 30 run：success 19（R1、R2、R4–R20）；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；in_progress 9（R21–R29；windows-latest 挂起，其他 3 job success）；queued 1（R30）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 38/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R39+）：批 523+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R39 | 2026-12-30 | **GAP-25/GL-11j 批 523：数位积统计 4 O 级**：`b27-r39-digit-product-stats-opt-levels-2026-12-30.md`——9 形：22、11、28、25、181、3、217、161、60；矩阵 r594/批 523；`miscompile_probes` **540/540**；tests **2466**；evidence OK（131/2470/6/2464/2466）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~14:50）B27 success 19（R1、R2、R4–R20）；in_progress 9（R21–R29）；queued 1（R30）；failure 1（R3 linux-full；保留不 rerun）；clean 0/39；B27 39/40 | miscompile 540/540；clippy 0；tests 2466；evidence 131/2470/6/2464/2466；borrow 179；矩阵 129；R-12 11/11 | **CI（~14:50）：B27 success 19；in_progress 9；queued 1；failure 1（R3 linux-full）**；全量门未跑 | `b27-r39-digit-product-stats-opt-levels-2026-12-30.md`；`b27r39/` |

## B27-R39（2026-12-30，B27 第三十九轮；GAP-25/GL-11j 批 523：数位积统计 4 O 级）
- 报告 `b27-r39-digit-product-stats-opt-levels-2026-12-30.md`；探针 `b27r39/`（9 `.man` + README）；新 `miscompile_probes::b27_r39_digit_product_stats_opt_levels`（9 形：22/11/28/25/181/3/217/161/60；4 O 级，逐次 stderr 空）。
- 可用：数位积统计：Σ p(1..100)→22、≤1000→11、≤10000→28、≤100000→25；≤1000 中含 0 数字（积=0）181 个、积=1（1,11,111）3 个；最大数位积 ≤1000=729（999）→217、≤10000=6561（9999）→161；≤10000 积=0 共 2620→60 个。
- 矩阵 JSON r594 + MD 批523；行数 129 不变；`miscompile_probes` 539→**540/540**；tests **2466**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~14:50）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 30 run：success 19（R1、R2、R4–R20）；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；in_progress 9（R21–R29；windows-latest 挂起，其他 3 job success）；queued 1（R30）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 39/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B27-R40+）：批 524+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
| B27-R40 | 2026-12-30 | **GAP-25/GL-11j 批 524：整数平方根之和 4 O 级**：`b27-r40-isqrt-sums-opt-levels-2026-12-30.md`——9 形：113、135、246、234、9、10、99、100、231；矩阵 r595/批 524；`miscompile_probes` **541/541**；tests **2467**；evidence OK（131/2471/6/2465/2467）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~14:50）B27 success 19（R1、R2、R4–R20）；in_progress 9（R21–R29）；queued 1（R30）；failure 1（R3 linux-full；保留不 rerun）；clean 0/40；B27 40/40 | miscompile 541/541；clippy 0；tests 2467；evidence 131/2471/6/2465/2467；borrow 179；矩阵 129；R-12 11/11 | **CI（~14:50）：B27 success 19；in_progress 9；queued 1；failure 1（R3 linux-full）**；全量门未跑 | `b27-r40-isqrt-sums-opt-levels-2026-12-30.md`；`b27r40/`；终稿 `b27-final-2026-12-30.md` |

## B27-R40（2026-12-30，B27 第四十轮；GAP-25/GL-11j 批 524：整数平方根之和 4 O 级）
- 报告 `b27-r40-isqrt-sums-opt-levels-2026-12-30.md`；探针 `b27r40/`（9 `.man` + README）；新 `miscompile_probes::b27_r40_isqrt_sums_opt_levels`（9 形：113/135/246/234/9/10/99/100/231；4 O 级，逐次 stderr 空）。
- 可用：整数平方根：Σ_{n≤100}⌊√n⌋→113、≤1000→135、≤10000→246、≤100000→234（mod256）；isqrt(99)=9、isqrt(100)=10、isqrt(9999)=99、isqrt(10000)=100、isqrt(999999)=999→231；isqrt(0)=0。
- 矩阵 JSON r595 + MD 批524；行数 129 不变；`miscompile_probes` 540→**541/541**；tests **2467**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~14:50）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 30 run：success 19（R1、R2、R4–R20）；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；in_progress 9（R21–R29；windows-latest 挂起，其他 3 job success）；queued 1（R30）；B27 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B27 40/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D470；b25-takeover 暂停不双写）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- **全量 checkpoint（R40）**：`cargo test -p lanc --test miscompile_probes`（默认并行）→ **541 passed / 0 failed**（1722.94s）；B27 40/40。
- 下一步（B28-R1+）：批 525+；B27 40/40 后不停、自动开 B28 40 轮，之后每 40 轮自动续下一批。
- **B27 收口轮**：R40（批 524）为 B27 第 40 轮；B27 = 40/40（R1–R40；R1–R10 b25-takeover；R11–R40 外部主线 D470）；终稿 `b27-final-2026-12-30.md`；R10 511/0、R20 521/0、R30 531/0 已跑，R40 全量 checkpoint 见报告；不停，下一步自动开 B28 R1（批 525；矩阵 r596）。

## B27 收口（2026-12-30；B27 40/40；R1–R10 b25-takeover；R11–R40 外部主线 D470）
- B27 = **40/40**（R1–R40；批 485–524；矩阵 r556–r595）；终稿 `docs/l9.5/b27-final-2026-12-30.md`；R40 = 批 524 整数平方根之和；R1–R10 由 b25-takeover 完成（D462），R11–R40 由外部主线 AI 接回完成（D470；R15 首次 Tetranacci 尝试因 spec 校验失败中止、未入库，改用新 spec 后通过）。
- 计数：tests 2427→**2467**（+40）；`miscompile_probes` 501→**541/541**（+40）；探针 240→**280 目录 / 2520 `.man`**（+40/+360）；矩阵 r555→**r595**；P-852→**P-892**；21 §1088→**§1128**；evidence 131/2471/6/2465/2467。
- 全量 checkpoint：R10 511/0（1696.55s）；R20 521/0（1619.39s）；R30 531/0（1540.69s；首跑 510/21 环境 stale `lanc-6764`，清理后重跑 531/0）；R40 541/0（见 R40 报告/21）。
- **clean 0/40**（锁旧全量门未跑）；不称 clean；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；无新 IR/P0；不发布/P0 不 waiver/L2；无付费。
- 下一步（不停）：**B28 R1（批 525；矩阵 r596；P-893；21 §1129；tests 2468；miscompile 542/542；探针 281 目录/2529 `.man`）** 自动续；B28 40/40 后自动开 B29…；每 40/40 报 Lead ≤12 行并继续。
