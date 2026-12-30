# 主线 40 轮台账 —— B30（2026-12-31 起；b29-takeover 接管唯一 core writer（D473；旧主线停手不写；b25-takeover 暂停）；B29 40/40 收口后不停直接开 B30）

> B30 R1–R40（GL-11j/GAP-25 批 605 起）；**B29 40/40 收口 `dd34a056`（终稿 `b29-final-2026-12-31.md`；tests 2547；miscompile 621/621；探针 360 目录/3240 `.man`；矩阵 r675）**；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口 `cfc68bc3`；B16 6/40（暂停时）；B15/B14/B13 40/40；B9 clean 36/40 不变；**B30 40/40 后不停、自动开 B31 40 轮，之后每 40 轮自动续下一批，直至用户明确叫停/真阻塞/需用户决策**。当前值只认 `status/manifest.json` + `HANDOFF.md`。**不改 19/B17–B28 已收口历史**。
> 台账双写：本文件 + 同内容备份 `docs/l9.5/mainline-40-rounds-2026-12-31-b30.backup.md`（每轮同写）+ 仓外 `Man本地文件\b30-work\ledger-backup.md`（防丢失）。
| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门/CI） | 报告/探针 |
|---|---|---|---|---|

| B30-R1 | 2026-12-31 | **GAP-25/GL-11j 批 605：素数阶乘 mod256 4 O 级**：`b30-r1-primorial-mod-256-opt-levels-2026-12-31.md`——9 形：2、6、30、210、6、78、106、146、146；矩阵 r676/批 605；`miscompile_probes` **622/622**；tests **2548**；evidence OK（131/2552/6/2546/2548）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~00:00）B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；clean 0/1；B30 1/40 | miscompile 622/622；clippy 0；tests 2548；evidence 131/2552/6/2546/2548；borrow 179；矩阵 129；R-12 11/11 | **CI（~00:00）：B27 success 29；in_progress 10；failure 1（R3 linux-full）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）**；全量门未跑 | `b30-r1-primorial-mod-256-opt-levels-2026-12-31.md`；`b30r1/` |

## B30-R1（2026-12-31，B30 第一轮；GAP-25/GL-11j 批 605：素数阶乘 mod256 4 O 级）
- 报告 `b30-r1-primorial-mod-256-opt-levels-2026-12-31.md`；探针 `b30r1/`（9 `.man` + README）；新 `miscompile_probes::b30_r1_primorial_mod_256_opt_levels`（9 形：2/6/30/210/6/78/106/146/146；4 O 级，逐次 stderr 空）。
- 可用：素数阶乘（≤p 的素数之积）模 256：2#=2、3#=6、5#=30、7#=210、11#=2310→6、13#=30030→78、19#=9699690→106、31#=200560490130→146、47#=614889782588491410→146。
- 矩阵 JSON r676 + MD 批605；行数 129 不变；`miscompile_probes` 621→**622/622**；tests **2548**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B30 1/40**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；b29-takeover 接管唯一 core writer（D473；旧主线停手不写；b25-takeover 暂停）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B30-R2+）：批 606+；B30 40/40 后不停、自动开 B31 40 轮，之后每 40 轮自动续下一批。
| B30-R2 | 2026-12-31 | **GAP-25/GL-11j 批 606：含数字 0 的数计数 4 O 级**：`b30-r2-numbers-containing-zero-opt-levels-2026-12-31.md`——9 形：1、2、5、10、29、86、181、241、60；矩阵 r677/批 606；`miscompile_probes` **623/623**；tests **2549**；evidence OK（131/2553/6/2547/2549）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~00:00）B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；clean 0/2；B30 2/40 | miscompile 623/623；clippy 0；tests 2549；evidence 131/2553/6/2547/2549；borrow 179；矩阵 129；R-12 11/11 | **CI（~00:00）：B27 success 29；in_progress 10；failure 1（R3 linux-full）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）**；全量门未跑 | `b30-r2-numbers-containing-zero-opt-levels-2026-12-31.md`；`b30r2/` |

## B30-R2（2026-12-31，B30 第二轮；GAP-25/GL-11j 批 606：含数字 0 的数计数 4 O 级）
- 报告 `b30-r2-numbers-containing-zero-opt-levels-2026-12-31.md`；探针 `b30r2/`（9 `.man` + README）；新 `miscompile_probes::b30_r2_numbers_containing_zero_opt_levels`（9 形：1/2/5/10/29/86/181/241/60；4 O 级，逐次 stderr 空）。
- 可用：含数字 0 的数：≤10→1、≤20→2、≤50→5、≤100→10、≤200→29、≤500→86、≤1000→181、≤5000→1265→241、≤10000→2620→60。
- 矩阵 JSON r677 + MD 批606；行数 129 不变；`miscompile_probes` 622→**623/623**；tests **2549**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B30 2/40**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；b29-takeover 接管唯一 core writer（D473；旧主线停手不写；b25-takeover 暂停）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B30-R3+）：批 607+；B30 40/40 后不停、自动开 B31 40 轮，之后每 40 轮自动续下一批。
