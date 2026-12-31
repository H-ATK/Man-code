# 主线 40 轮台账 —— B37（2026-12-31 起；b29-takeover 接管唯一 core writer（D473；旧主线停手不写；b25-takeover 暂停）；B36 40/40 收口后不停直接开 B37）

> B37 R1–R40（GL-11j/GAP-25 批 885 起）；**B36 40/40 收口 `f2e64de6`（终稿 `b36-final-2026-12-31.md`；tests 2827；miscompile 901/901；探针 640 目录/5760 `.man`；矩阵 r955）**；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口 `cfc68bc3`；B16 6/40（暂停时）；B15/B14/B13 40/40；B9 clean 36/40 不变；**B37 40/40 后不停、自动开 B38 40 轮，之后每 40 轮自动续下一批，直至用户明确叫停/真阻塞/需用户决策**。当前值只认 `status/manifest.json` + `HANDOFF.md`。**不改 19/B17–B28 已收口历史**。
> 台账双写：本文件 + 同内容备份 `docs/l9.5/mainline-40-rounds-2026-12-31-b37.backup.md`（每轮同写）+ 仓外 `Man本地文件\b37-work\ledger-backup.md`（防丢失）。
| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门/CI） | 报告/探针 |
|---|---|---|---|---|

| B37-R1 | 2026-12-31 | **GAP-25/GL-11j 批 885：Σ (n AND (n>>1))（n≤N） 4 O 级**：`b37-r1-and-shifted-sums-opt-levels-2026-12-31.md`——9 形：6、29、196、9、22、213、110、236、166；矩阵 r956/批 885；`miscompile_probes` **902/902**；tests **2828**；evidence OK（131/2832/6/2826/2828）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~00:00）B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；clean 0/1；B37 1/40 | miscompile 902/902；clippy 0；tests 2828；evidence 131/2832/6/2826/2828；borrow 179；矩阵 129；R-12 11/11 | **CI（~00:00）：B27 success 29；in_progress 10；failure 1（R3 linux-full）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）**；全量门未跑 | `b37-r1-and-shifted-sums-opt-levels-2026-12-31.md`；`b37r1/` |

## B37-R1（2026-12-31，B37 一轮；GAP-25/GL-11j 批 885：Σ (n AND (n>>1))（n≤N） 4 O 级）
- 报告 `b37-r1-and-shifted-sums-opt-levels-2026-12-31.md`；探针 `b37r1/`（9 `.man` + README）；新 `miscompile_probes::b37_r1_and_shifted_sums_opt_levels`（9 形：6/29/196/9/22/213/110/236/166；4 O 级，逐次 stderr 空）。
- 可用：Σ (n AND (n>>1))（n≤N）：N=10→6、N=20→29、N=50→196、N=100→9、N=200→22、N=500→213、N=1000→110、N=2000→236、N=5000→166 可用。
- 矩阵 JSON r956 + MD 批885；行数 129 不变；`miscompile_probes` 901→**902/902**；tests **2828**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B37 1/40**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；b29-takeover 接管唯一 core writer（D473；旧主线停手不写；b25-takeover 暂停）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B37-R2+）：批 886+；B37 40/40 后不停、自动开 B38 40 轮，之后每 40 轮自动续下一批。
| B37-R2 | 2026-12-31 | **GAP-25/GL-11j 批 886：Σ (n OR (n>>1))（n≤N） 4 O 级**：`b37-r2-or-shifted-sums-opt-levels-2026-12-31.md`——9 形：74、25、168、117、126、145、54、188、78；矩阵 r957/批 886；`miscompile_probes` **903/903**；tests **2829**；evidence OK（131/2833/6/2827/2829）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~00:00）B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；clean 0/2；B37 2/40 | miscompile 903/903；clippy 0；tests 2829；evidence 131/2833/6/2827/2829；borrow 179；矩阵 129；R-12 11/11 | **CI（~00:00）：B27 success 29；in_progress 10；failure 1（R3 linux-full）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）**；全量门未跑 | `b37-r2-or-shifted-sums-opt-levels-2026-12-31.md`；`b37r2/` |

## B37-R2（2026-12-31，B37 二轮；GAP-25/GL-11j 批 886：Σ (n OR (n>>1))（n≤N） 4 O 级）
- 报告 `b37-r2-or-shifted-sums-opt-levels-2026-12-31.md`；探针 `b37r2/`（9 `.man` + README）；新 `miscompile_probes::b37_r2_or_shifted_sums_opt_levels`（9 形：74/25/168/117/126/145/54/188/78；4 O 级，逐次 stderr 空）。
- 可用：Σ (n OR (n>>1))（n≤N）：N=10→74、N=20→25、N=50→168、N=100→117、N=200→126、N=500→145、N=1000→54、N=2000→188、N=5000→78 可用。
- 矩阵 JSON r957 + MD 批886；行数 129 不变；`miscompile_probes` 902→**903/903**；tests **2829**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- 状态：**B37 2/40**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；b29-takeover 接管唯一 core writer（D473；旧主线停手不写；b25-takeover 暂停）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B37-R3+）：批 887+；B37 40/40 后不停、自动开 B38 40 轮，之后每 40 轮自动续下一批。
