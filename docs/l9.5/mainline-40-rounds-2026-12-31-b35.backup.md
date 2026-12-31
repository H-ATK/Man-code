# 主线 40 轮台账 —— B35（2026-12-31 起；b29-takeover 接管唯一 core writer（D473；旧主线停手不写；b25-takeover 暂停）；B34 40/40 收口后不停直接开 B35）

> B35 R1–R40（GL-11j/GAP-25 批 805 起）；**B34 40/40 收口 `a7f83b14`（终稿 `b34-final-2026-12-31.md`；tests 2747；miscompile 821/821；探针 560 目录/5040 `.man`；矩阵 r875）**；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口 `cfc68bc3`；B16 6/40（暂停时）；B15/B14/B13 40/40；B9 clean 36/40 不变；**B35 40/40 后不停、自动开 B36 40 轮，之后每 40 轮自动续下一批，直至用户明确叫停/真阻塞/需用户决策**。当前值只认 `status/manifest.json` + `HANDOFF.md`。**不改 19/B17–B28 已收口历史**。
> 台账双写：本文件 + 同内容备份 `docs/l9.5/mainline-40-rounds-2026-12-31-b35.backup.md`（每轮同写）+ 仓外 `Man本地文件\b35-work\ledger-backup.md`（防丢失）。
| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门/CI） | 报告/探针 |
|---|---|---|---|---|

| B35-R1 | 2026-12-31 | **GAP-25/GL-11j 批 805：Σ 2^v2(n)（n≤N） 4 O 级**：`b35-r1-two-to-v2-sums-opt-levels-2026-12-31.md`——9 形：23、56、163、120、84、232、196、112、84；矩阵 r876/批 805；`miscompile_probes` **822/822**；tests **2748**；evidence OK（131/2752/6/2746/2748）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~00:00）B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；clean 0/1；B35 1/40 | miscompile 822/822；clippy 0；tests 2748；evidence 131/2752/6/2746/2748；borrow 179；矩阵 129；R-12 11/11 | **CI（~00:00）：B27 success 29；in_progress 10；failure 1（R3 linux-full）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）**；全量门未跑 | `b35-r1-two-to-v2-sums-opt-levels-2026-12-31.md`；`b35r1/` |

## B35-R1（2026-12-31，B35 一轮；GAP-25/GL-11j 批 805：Σ 2^v2(n)（n≤N） 4 O 级）
- 报告 `b35-r1-two-to-v2-sums-opt-levels-2026-12-31.md`；探针 `b35r1/`（9 `.man` + README）；新 `miscompile_probes::b35_r1_two_to_v2_sums_opt_levels`（9 形：23/56/163/120/84/232/196/112/84；4 O 级，逐次 stderr 空）。
- 可用：Σ 2^v2(n)（n≤N）：N=10→23、N=20→56、N=50→163、N=100→120、N=200→84、N=500→232、N=1000→196、N=2000→112、N=5000→84 可用。
- 矩阵 JSON r876 + MD 批805；行数 129 不变；`miscompile_probes` 821→**822/822**；tests **2748**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B35 1/40**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；b29-takeover 接管唯一 core writer（D473；旧主线停手不写；b25-takeover 暂停）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B35-R2+）：批 806+；B35 40/40 后不停、自动开 B36 40 轮，之后每 40 轮自动续下一批。
| B35-R2 | 2026-12-31 | **GAP-25/GL-11j 批 806：Σ 奇数约数个数（n≤N） 4 O 级**：`b35-r2-odd-divisor-count-sums-opt-levels-2026-12-31.md`——9 形：17、39、120、19、104、233、39、1、120；矩阵 r877/批 806；`miscompile_probes` **823/823**；tests **2749**；evidence OK（131/2753/6/2747/2749）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~00:00）B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；clean 0/2；B35 2/40 | miscompile 823/823；clippy 0；tests 2749；evidence 131/2753/6/2747/2749；borrow 179；矩阵 129；R-12 11/11 | **CI（~00:00）：B27 success 29；in_progress 10；failure 1（R3 linux-full）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）**；全量门未跑 | `b35-r2-odd-divisor-count-sums-opt-levels-2026-12-31.md`；`b35r2/` |

## B35-R2（2026-12-31，B35 二轮；GAP-25/GL-11j 批 806：Σ 奇数约数个数（n≤N） 4 O 级）
- 报告 `b35-r2-odd-divisor-count-sums-opt-levels-2026-12-31.md`；探针 `b35r2/`（9 `.man` + README）；新 `miscompile_probes::b35_r2_odd_divisor_count_sums_opt_levels`（9 形：17/39/120/19/104/233/39/1/120；4 O 级，逐次 stderr 空）。
- 可用：Σ 奇数约数个数（n≤N）：N=10→17、N=20→39、N=50→120、N=100→19、N=200→104、N=500→233、N=1000→39、N=2000→1、N=5000→120 可用。
- 矩阵 JSON r877 + MD 批806；行数 129 不变；`miscompile_probes` 822→**823/823**；tests **2749**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B35 2/40**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；b29-takeover 接管唯一 core writer（D473；旧主线停手不写；b25-takeover 暂停）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B35-R3+）：批 807+；B35 40/40 后不停、自动开 B36 40 轮，之后每 40 轮自动续下一批。
