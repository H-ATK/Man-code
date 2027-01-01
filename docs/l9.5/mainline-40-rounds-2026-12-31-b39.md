# 主线 40 轮台账 —— B39（2026-12-31 起；b29-takeover 接管唯一 core writer（D473；旧主线停手不写；b25-takeover 暂停）；B38 40/40 收口后不停直接开 B39）

> B39 R1–R40（GL-11j/GAP-25 批 965 起）；**B38 40/40 收口 `5e550526`（终稿 `b38-final-2026-12-31.md`；tests 2907；miscompile 981/981；探针 720 目录/6480 `.man`；矩阵 r1035）**；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口 `cfc68bc3`；B16 6/40（暂停时）；B15/B14/B13 40/40；B9 clean 36/40 不变；**B39 40/40 后不停、自动开 B40 40 轮，之后每 40 轮自动续下一批，直至用户明确叫停/真阻塞/需用户决策**。当前值只认 `status/manifest.json` + `HANDOFF.md`。**不改 19/B17–B28 已收口历史**。
> 台账双写：本文件 + 同内容备份 `docs/l9.5/mainline-40-rounds-2026-12-31-b39.backup.md`（每轮同写）+ 仓外 `Man本地文件\b39-work\ledger-backup.md`（防丢失）。
| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门/CI） | 报告/探针 |
|---|---|---|---|---|

| B39-R1 | 2026-12-31 | **GAP-25/GL-11j 批 965：Σ 首位数字之和（≤N） 4 O 级**：`b39-r1-leading-digit-sums-opt-levels-2026-12-31.md`——9 形：46、57、150、240、85、220、132、109、152；矩阵 r1036/批 965；`miscompile_probes` **982/982**；tests **2908**；evidence OK（131/2912/6/2906/2908）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~00:00）B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；clean 0/1；B39 1/40 | miscompile 982/982；clippy 0；tests 2908；evidence 131/2912/6/2906/2908；borrow 179；矩阵 129；R-12 11/11 | **CI（~00:00）：B27 success 29；in_progress 10；failure 1（R3 linux-full）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）**；全量门未跑 | `b39-r1-leading-digit-sums-opt-levels-2026-12-31.md`；`b39r1/` |

## B39-R1（2026-12-31，B39 一轮；GAP-25/GL-11j 批 965：Σ 首位数字之和（≤N） 4 O 级）
- 报告 `b39-r1-leading-digit-sums-opt-levels-2026-12-31.md`；探针 `b39r1/`（9 `.man` + README）；新 `miscompile_probes::b39_r1_leading_digit_sums_opt_levels`（9 形：46/57/150/240/85/220/132/109/152；4 O 级，逐次 stderr 空）。
- 可用：Σ 首位数字之和（≤N）：N=10→46、N=20→57、N=50→150、N=100→240、N=200→85、N=500→220、N=1000→132、N=2000→109、N=5000→152 可用。
- 矩阵 JSON r1036 + MD 批965；行数 129 不变；`miscompile_probes` 981→**982/982**；tests **2908**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B39 1/40**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；b29-takeover 接管唯一 core writer（D473；旧主线停手不写；b25-takeover 暂停）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B39-R2+）：批 966+；B39 40/40 后不停、自动开 B40 40 轮，之后每 40 轮自动续下一批。
