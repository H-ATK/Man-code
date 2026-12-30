# 主线 40 轮台账 —— B31（2026-12-31 起；b29-takeover 接管唯一 core writer（D473；旧主线停手不写；b25-takeover 暂停）；B30 40/40 收口后不停直接开 B31）

> B31 R1–R40（GL-11j/GAP-25 批 645 起）；**B30 40/40 收口 `3c1425b7`（终稿 `b30-final-2026-12-31.md`；tests 2587；miscompile 661/661；探针 400 目录/3600 `.man`；矩阵 r715）**；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口 `cfc68bc3`；B16 6/40（暂停时）；B15/B14/B13 40/40；B9 clean 36/40 不变；**B31 40/40 后不停、自动开 B32 40 轮，之后每 40 轮自动续下一批，直至用户明确叫停/真阻塞/需用户决策**。当前值只认 `status/manifest.json` + `HANDOFF.md`。**不改 19/B17–B28 已收口历史**。
> 台账双写：本文件 + 同内容备份 `docs/l9.5/mainline-40-rounds-2026-12-31-b31.backup.md`（每轮同写）+ 仓外 `Man本地文件\b31-work\ledger-backup.md`（防丢失）。
| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门/CI） | 报告/探针 |
|---|---|---|---|---|

| B31-R1 | 2026-12-31 | **GAP-25/GL-11j 批 645：素数平方和（≤N） 4 O 级**：`b31-r1-prime-square-sums-opt-levels-2026-12-31.md`——9 形：87、3、226、4、73、106、99、2、96；矩阵 r716/批 645；`miscompile_probes` **662/662**；tests **2588**；evidence OK（131/2592/6/2586/2588）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~00:00）B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；clean 0/1；B31 1/40 | miscompile 662/662；clippy 0；tests 2588；evidence 131/2592/6/2586/2588；borrow 179；矩阵 129；R-12 11/11 | **CI（~00:00）：B27 success 29；in_progress 10；failure 1（R3 linux-full）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）**；全量门未跑 | `b31-r1-prime-square-sums-opt-levels-2026-12-31.md`；`b31r1/` |

## B31-R1（2026-12-31，B31 一轮；GAP-25/GL-11j 批 645：素数平方和（≤N） 4 O 级）
- 报告 `b31-r1-prime-square-sums-opt-levels-2026-12-31.md`；探针 `b31r1/`（9 `.man` + README）；新 `miscompile_probes::b31_r1_prime_square_sums_opt_levels`（9 形：87/3/226/4/73/106/99/2/96；4 O 级，逐次 stderr 空）。
- 可用：素数平方和（≤N）：N=10→87、N=20→3、N=50→226、N=100→4、N=200→73、N=500→106、N=1000→99、N=2000→2、N=5000→96 可用。
- 矩阵 JSON r716 + MD 批645；行数 129 不变；`miscompile_probes` 661→**662/662**；tests **2588**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B31 1/40**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；b29-takeover 接管唯一 core writer（D473；旧主线停手不写；b25-takeover 暂停）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B31-R2+）：批 646+；B31 40/40 后不停、自动开 B32 40 轮，之后每 40 轮自动续下一批。
| B31-R2 | 2026-12-31 | **GAP-25/GL-11j 批 646：素数立方和（≤N） 4 O 级**：`b31-r2-prime-cube-sums-opt-levels-2026-12-31.md`——9 形：247、187、30、130、193、190、61、160、142；矩阵 r717/批 646；`miscompile_probes` **663/663**；tests **2589**；evidence OK（131/2593/6/2587/2589）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~00:00）B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；clean 0/2；B31 2/40 | miscompile 663/663；clippy 0；tests 2589；evidence 131/2593/6/2587/2589；borrow 179；矩阵 129；R-12 11/11 | **CI（~00:00）：B27 success 29；in_progress 10；failure 1（R3 linux-full）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）**；全量门未跑 | `b31-r2-prime-cube-sums-opt-levels-2026-12-31.md`；`b31r2/` |

## B31-R2（2026-12-31，B31 二轮；GAP-25/GL-11j 批 646：素数立方和（≤N） 4 O 级）
- 报告 `b31-r2-prime-cube-sums-opt-levels-2026-12-31.md`；探针 `b31r2/`（9 `.man` + README）；新 `miscompile_probes::b31_r2_prime_cube_sums_opt_levels`（9 形：247/187/30/130/193/190/61/160/142；4 O 级，逐次 stderr 空）。
- 可用：素数立方和（≤N）：N=10→247、N=20→187、N=50→30、N=100→130、N=200→193、N=500→190、N=1000→61、N=2000→160、N=5000→142 可用。
- 矩阵 JSON r717 + MD 批646；行数 129 不变；`miscompile_probes` 662→**663/663**；tests **2589**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B31 2/40**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；b29-takeover 接管唯一 core writer（D473；旧主线停手不写；b25-takeover 暂停）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B31-R3+）：批 647+；B31 40/40 后不停、自动开 B32 40 轮，之后每 40 轮自动续下一批。
