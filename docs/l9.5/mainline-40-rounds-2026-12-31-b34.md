# 主线 40 轮台账 —— B34（2026-12-31 起；b29-takeover 接管唯一 core writer（D473；旧主线停手不写；b25-takeover 暂停）；B33 40/40 收口后不停直接开 B34）

> B34 R1–R40（GL-11j/GAP-25 批 765 起）；**B33 40/40 收口 `b33feb92`（终稿 `b33-final-2026-12-31.md`；tests 2707；miscompile 781/781；探针 520 目录/4680 `.man`；矩阵 r835）**；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口 `cfc68bc3`；B16 6/40（暂停时）；B15/B14/B13 40/40；B9 clean 36/40 不变；**B34 40/40 后不停、自动开 B35 40 轮，之后每 40 轮自动续下一批，直至用户明确叫停/真阻塞/需用户决策**。当前值只认 `status/manifest.json` + `HANDOFF.md`。**不改 19/B17–B28 已收口历史**。
> 台账双写：本文件 + 同内容备份 `docs/l9.5/mainline-40-rounds-2026-12-31-b34.backup.md`（每轮同写）+ 仓外 `Man本地文件\b34-work\ledger-backup.md`（防丢失）。
| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门/CI） | 报告/探针 |
|---|---|---|---|---|

| B34-R1 | 2026-12-31 | **GAP-25/GL-11j 批 765：Stern 序列之和（n≤N） 4 O 级**：`b34-r1-stern-sequence-sums-opt-levels-2026-12-31.md`——9 形：21、60、4、5、8、204、89、0、164；矩阵 r836/批 765；`miscompile_probes` **782/782**；tests **2708**；evidence OK（131/2712/6/2706/2708）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~00:00）B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；clean 0/1；B34 1/40 | miscompile 782/782；clippy 0；tests 2708；evidence 131/2712/6/2706/2708；borrow 179；矩阵 129；R-12 11/11 | **CI（~00:00）：B27 success 29；in_progress 10；failure 1（R3 linux-full）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）**；全量门未跑 | `b34-r1-stern-sequence-sums-opt-levels-2026-12-31.md`；`b34r1/` |

## B34-R1（2026-12-31，B34 一轮；GAP-25/GL-11j 批 765：Stern 序列之和（n≤N） 4 O 级）
- 报告 `b34-r1-stern-sequence-sums-opt-levels-2026-12-31.md`；探针 `b34r1/`（9 `.man` + README）；新 `miscompile_probes::b34_r1_stern_sequence_sums_opt_levels`（9 形：21/60/4/5/8/204/89/0/164；4 O 级，逐次 stderr 空）。
- 可用：Stern 序列之和（n≤N）：N=10→21、N=20→60、N=50→4、N=100→5、N=200→8、N=500→204、N=1000→89、N=2000→0、N=5000→164 可用。
- 矩阵 JSON r836 + MD 批765；行数 129 不变；`miscompile_probes` 781→**782/782**；tests **2708**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B34 1/40**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；b29-takeover 接管唯一 core writer（D473；旧主线停手不写；b25-takeover 暂停）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B34-R2+）：批 766+；B34 40/40 后不停、自动开 B35 40 轮，之后每 40 轮自动续下一批。
| B34-R2 | 2026-12-31 | **GAP-25/GL-11j 批 766：第 n 个素数 4 O 级**：`b34-r2-nth-primes-opt-levels-2026-12-31.md`——9 形：2、29、229、29、199、243、239、237、57；矩阵 r837/批 766；`miscompile_probes` **783/783**；tests **2709**；evidence OK（131/2713/6/2707/2709）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~00:00）B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；clean 0/2；B34 2/40 | miscompile 783/783；clippy 0；tests 2709；evidence 131/2713/6/2707/2709；borrow 179；矩阵 129；R-12 11/11 | **CI（~00:00）：B27 success 29；in_progress 10；failure 1（R3 linux-full）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）**；全量门未跑 | `b34-r2-nth-primes-opt-levels-2026-12-31.md`；`b34r2/` |

## B34-R2（2026-12-31，B34 二轮；GAP-25/GL-11j 批 766：第 n 个素数 4 O 级）
- 报告 `b34-r2-nth-primes-opt-levels-2026-12-31.md`；探针 `b34r2/`（9 `.man` + README）；新 `miscompile_probes::b34_r2_nth_primes_opt_levels`（9 形：2/29/229/29/199/243/239/237/57；4 O 级，逐次 stderr 空）。
- 可用：第 n 个素数：N=1→2、N=10→29、N=50→229、N=100→29、N=200→199、N=500→243、N=1000→239、N=2000→237、N=3000→57 可用。
- 矩阵 JSON r837 + MD 批766；行数 129 不变；`miscompile_probes` 782→**783/783**；tests **2709**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B34 2/40**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；b29-takeover 接管唯一 core writer（D473；旧主线停手不写；b25-takeover 暂停）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B34-R3+）：批 767+；B34 40/40 后不停、自动开 B35 40 轮，之后每 40 轮自动续下一批。
