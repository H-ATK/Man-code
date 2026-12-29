# 主线 40 轮台账 —— B25（2026-12-30 起；外部主线 AI 唯一 core writer 连续制；B24 40/40 收口后不停直接开 B25）

> B25 R1–R40（GL-11j/GAP-25 批 405 起）；**B24 40/40 收口 `17a52a76`（终稿 `b24-final-2026-12-30.md`；tests 2347；miscompile 421/421；探针 160 目录/1440 `.man`；CI：success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/40）**；B23 40/40 收口 `a57d379b`（终稿 `b23-final-2026-12-29.md`；tests 2307；miscompile 381/381；clean 0/40）；B22 40/40 收口 `6303063d`（终稿 `b22-final-2026-12-29.md`；tests 2267；miscompile 341/341）；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`（D452）；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口 `cfc68bc3`；B16 6/40（暂停时）；B15/B14/B13 40/40；B9 clean 36/40 不变；**B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批，直至用户明确叫停/真阻塞/需用户决策**。当前值只认 `status/manifest.json` + `HANDOFF.md`。**不改 19/B17–B24 已收口历史**。

> 台账双写：本文件 + 同内容备份 `docs/l9.5/mainline-40-rounds-2026-12-30-b25.backup.md`（每轮同写）+ 仓外 `Man本地文件\b25-work\ledger-backup.md`（防丢失）。

| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门-CI） | 报告/探针 |
|---|---|---|---|---|

| B25-R1 | 2026-12-30 | **GAP-25/GL-11j 批 405：阿克曼函数 4 O 级（B25 开批）**：`b25-r1-ackermann-opt-levels-2026-12-30.md`——9 形：3、7、9、5、13、29、61、125、253；矩阵 r476/批 405；`miscompile_probes` **422/422**；tests **2348**；evidence OK（131/2352/6/2346/2348）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；B25 R1 pending；clean 0/1；B25 1/40 | miscompile 422/422；clippy 0；tests 2348；evidence 131/2352/6/2346/2348；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5；B25 R1 pending**；全量门未跑 | `b25-r1-ackermann-opt-levels-2026-12-30.md`；`b25r1/` |

## B25-R1（2026-12-30，B25 第一轮；GAP-25/GL-11j 批 405：阿克曼函数 4 O 级）
- 报告 `b25-r1-ackermann-opt-levels-2026-12-30.md`；探针 `b25r1/`（9 `.man` + README）；新 `miscompile_probes::b25_r1_ackermann_opt_levels`（9 形：3/7/9/5/13/29/61/125/253；4 O 级 stderr 空）。
- 可用：递归 ack(m,n)（m==0 → n+1；n==0 → ack(m−1,1)；否则 ack(m−1,ack(m,n−1))）；A(1,1)=3、A(2,2)=7、A(2,3)=9、A(3,0)=5、A(3,1)=13、A(3,2)=29、A(3,3)=61、A(3,4)=125、A(3,5)=253。
- 矩阵 JSON r476 + MD 批405；行数 129 不变；`miscompile_probes` 421→**422/422**；tests **2348**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑查询（~01:40）：B24 success 18；failure 2（R6/R7 windows LLVM/QEMU 设置步；保留不 rerun）；in_progress 15；queued 5；B25 R1 pending；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 1/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R2+）：批 406+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R2 | 2026-12-30 | **GAP-25/GL-11j 批 406：Lucas 定理 C(n,k) mod p 4 O 级**：`b25-r2-lucas-opt-levels-2026-12-30.md`——9 形：1、3、5、4、10、7、6、3、0；矩阵 r477/批 406；`miscompile_probes` **423/423**；tests **2349**；evidence OK（131/2353/6/2347/2349）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/2；B25 2/40 | miscompile 423/423；clippy 0；tests 2349；evidence 131/2353/6/2347/2349；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r2-lucas-opt-levels-2026-12-30.md`；`b25r2/` |

## B25-R2（2026-12-30，B25 第二轮；GAP-25/GL-11j 批 406：Lucas 定理 C(n,k) mod p 4 O 级）
- 报告 `b25-r2-lucas-opt-levels-2026-12-30.md`；探针 `b25r2/`（9 `.man` + README）；新 `miscompile_probes::b25_r2_lucas_opt_levels`（9 形：1/3/5/4/10/7/6/3/0；4 O 级 stderr 空）。
- 可用：lucas(n,k,p)（p 进制逐位 comb_small；ki>ni→0）；comb_small k=min(k,n−k)、c=c*(n−k+i)/i；p∈{7,11,13}；C(10,3)%7=1、C(100,50)%13=0 等。
- 矩阵 JSON r477 + MD 批406；行数 129 不变；`miscompile_probes` 422→**423/423**；tests **2349**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 2/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R3+）：批 407+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R3 | 2026-12-30 | **GAP-25/GL-11j 批 407：勒让德符号（Euler 判别）4 O 级**：`b25-r3-legendre-opt-levels-2026-12-30.md`——9 形：1、6、12、1、12、1、16、6、8；矩阵 r478/批 407；`miscompile_probes` **424/424**；tests **2350**；evidence OK（131/2354/6/2348/2350）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/3；B25 3/40 | miscompile 424/424；clippy 0；tests 2350；evidence 131/2354/6/2348/2350；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r3-legendre-opt-levels-2026-12-30.md`；`b25r3/` |

## B25-R3（2026-12-30，B25 第三轮；GAP-25/GL-11j 批 407：勒让德符号 4 O 级）
- 报告 `b25-r3-legendre-opt-levels-2026-12-30.md`；探针 `b25r3/`（9 `.man` + README）；新 `miscompile_probes::b25_r3_legendre_opt_levels`（9 形：1/6/12/1/12/1/16/6/8；4 O 级 stderr 空）。
- 可用：powmod 快速幂；legendre(a,p)（a%p；a==0→0；x=powmod(a,(p−1)/2,p)；x==1→1 否则 p−1）；(1/7)=1、(3/7)=6、(2/13)=12、(3/13)=1、(5/13)=12、(2/17)=1、(3/17)=16；剩余数 13→6、17→8。
- 矩阵 JSON r478 + MD 批407；行数 129 不变；`miscompile_probes` 423→**424/424**；tests **2350**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 3/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R4+）：批 408+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R4 | 2026-12-30 | **GAP-25/GL-11j 批 408：乘法阶与最小原根 4 O 级**：`b25-r4-primitive-root-opt-levels-2026-12-30.md`——9 形：3、6、12、3、8、16、11、5、6；矩阵 r479/批 408；`miscompile_probes` **425/425**；tests **2351**；evidence OK（131/2355/6/2349/2351）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/4；B25 4/40 | miscompile 425/425；clippy 0；tests 2351；evidence 131/2355/6/2349/2351；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r4-primitive-root-opt-levels-2026-12-30.md`；`b25r4/` |

## B25-R4（2026-12-30，B25 第四轮；GAP-25/GL-11j 批 408：乘法阶与最小原根 4 O 级）
- 报告 `b25-r4-primitive-root-opt-levels-2026-12-30.md`；探针 `b25r4/`（9 `.man` + README）；新 `miscompile_probes::b25_r4_primitive_root_opt_levels`（9 形：3/6/12/3/8/16/11/5/6；4 O 级 stderr 空）。
- 可用：order(a,p)（x=a%p；while x!=1：x=x*a%p、k++）；primroot(p)（g=2 起 while order(g,p)!=p−1）；ord_7(2)=3、ord_7(3)=6、ord_13(2)=12、ord_13(3)=3、ord_17(2)=8、ord_17(3)=16、ord_23(2)=11；最小原根 mod 23=5、mod 41=6。
- 矩阵 JSON r479 + MD 批408；行数 129 不变；`miscompile_probes` 424→**425/425**；tests **2351**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 4/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R5+）：批 409+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R5 | 2026-12-30 | **GAP-25/GL-11j 批 409：Jacobi 符号 4 O 级**：`b25-r5-jacobi-opt-levels-2026-12-30.md`——9 形：1、0、2、2、1、1、2、0、1（−1 编码 2）；矩阵 r480/批 409；`miscompile_probes` **426/426**；tests **2352**；evidence OK（131/2356/6/2350/2352）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/5；B25 5/40 | miscompile 426/426；clippy 0；tests 2352；evidence 131/2356/6/2350/2352；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r5-jacobi-opt-levels-2026-12-30.md`；`b25r5/` |

## B25-R5（2026-12-30，B25 第五轮；GAP-25/GL-11j 批 409：Jacobi 符号 4 O 级）
- 报告 `b25-r5-jacobi-opt-levels-2026-12-30.md`；探针 `b25r5/`（9 `.man` + README）；新 `miscompile_probes::b25_r5_jacobi_opt_levels`（9 形：1/0/2/2/1/1/2/0/1；4 O 级 stderr 空；−1 编码 2）。
- 可用：jacobi_enc(a,n)（二次互反算法：a%=n、r=1；a 偶去 2 且 n%8∈{3,5} 时 r=−r；交换；a%4==3&&n%4==3 时 r=−r；a%=n）；J(2,15)=1、J(5,15)=0、J(7,15)=−1、J(2,21)=−1、J(3,35)=1、J(5,21)=1、J(11,91)=−1、J(3,9)=0、J(2,25)=1。
- 矩阵 JSON r480 + MD 批409；行数 129 不变；`miscompile_probes` 425→**426/426**；tests **2352**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 5/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R6+）：批 410+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R6 | 2026-12-30 | **GAP-25/GL-11j 批 410：Tonelli–Shanks 模平方根 4 O 级**：`b25-r6-tonelli-shanks-opt-levels-2026-12-30.md`——9 形：6、8、18、23、10、22、9、17、28；矩阵 r481/批 410；`miscompile_probes` **427/427**；tests **2353**；evidence OK（131/2357/6/2351/2353）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/6；B25 6/40 | miscompile 427/427；clippy 0；tests 2353；evidence 131/2357/6/2351/2353；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r6-tonelli-shanks-opt-levels-2026-12-30.md`；`b25r6/` |

## B25-R6（2026-12-30，B25 第六轮；GAP-25/GL-11j 批 410：Tonelli–Shanks 模平方根 4 O 级）
- 报告 `b25-r6-tonelli-shanks-opt-levels-2026-12-30.md`；探针 `b25r6/`（9 `.man` + README）；新 `miscompile_probes::b25_r6_tonelli_shanks_opt_levels`（9 形：6/8/18/23/10/22/9/17/28；4 O 级 stderr 空）。
- 可用：powmod；tonelli(a,p)（p%4==3 直接幂；否则 q·2^s 分解、找非剩余 z、迭代）；sqrt(2)%17=6、sqrt(13)%17=8、sqrt(5)%29=18、sqrt(7)%29=23、sqrt(13)%29=10、sqrt(3)%37=22、sqrt(7)%37=9、sqrt(2)%41=17、sqrt(5)%41=28。
- 矩阵 JSON r481 + MD 批410；行数 129 不变；`miscompile_probes` 426→**427/427**；tests **2353**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 6/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R7+）：批 411+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R7 | 2026-12-30 | **GAP-25/GL-11j 批 411：离散对数 BSGS 4 O 级**：`b25-r7-bsgs-opt-levels-2026-12-30.md`——9 形：4、7、9、12、16、19、20、5、14；矩阵 r482/批 411；`miscompile_probes` **428/428**；tests **2354**；evidence OK（131/2358/6/2352/2354）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/7；B25 7/40 | miscompile 428/428；clippy 0；tests 2354；evidence 131/2358/6/2352/2354；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r7-bsgs-opt-levels-2026-12-30.md`；`b25r7/` |

## B25-R7（2026-12-30，B25 第七轮；GAP-25/GL-11j 批 411：离散对数 BSGS 4 O 级）
- 报告 `b25-r7-bsgs-opt-levels-2026-12-30.md`；探针 `b25r7/`（9 `.man` + README）；新 `miscompile_probes::b25_r7_bsgs_opt_levels`（9 形：4/7/9/12/16/19/20/5/14；4 O 级 stderr 空）。
- 可用：powmod；bsgs(g,b,p)（m=⌈√(p−1)⌉；baby 表；factor=g^(p−1−m)；γ=b·factor^j 匹配）；log_5(4)=4 mod 23、log_5(17)=7、log_5(11)=9、log_5(18)=12、log_5(3)=16、log_5(7)=19、log_5(12)=20、log_3(5)=5 mod 17、log_3(2)=14。
- 矩阵 JSON r482 + MD 批411；行数 129 不变；`miscompile_probes` 427→**428/428**；tests **2354**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 7/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R8+）：批 412+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R8 | 2026-12-30 | **GAP-25/GL-11j 批 412：多边形数（三角/五角/六角）4 O 级**：`b25-r8-polygonal-opt-levels-2026-12-30.md`——9 形：1、0、1、0、1、0、8、32、7；矩阵 r483/批 412；`miscompile_probes` **429/429**；tests **2355**；evidence OK（131/2359/6/2353/2355）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/8；B25 8/40 | miscompile 429/429；clippy 0；tests 2355；evidence 131/2359/6/2353/2355；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r8-polygonal-opt-levels-2026-12-30.md`；`b25r8/` |

## B25-R8（2026-12-30，B25 第八轮；GAP-25/GL-11j 批 412：多边形数 4 O 级）
- 报告 `b25-r8-polygonal-opt-levels-2026-12-30.md`；探针 `b25r8/`（9 `.man` + README）；新 `miscompile_probes::b25_r8_polygonal_opt_levels`（9 形：1/0/1/0/1/0/8/32/7；4 O 级 stderr 空）。
- 可用：tri/pent/hexa 公式 + is_* 递增判定；tri(10)=1、tri(12)=0、pent(22)=1、pent(25)=0、hex(28)=1、hex(27)=0；五角 ≤100 共 8（和 288→32）；六角 ≤100 共 7。
- 矩阵 JSON r483 + MD 批412；行数 129 不变；`miscompile_probes` 428→**429/429**；tests **2355**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 8/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R9+）：批 413+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R9 | 2026-12-30 | **GAP-25/GL-11j 批 413：莫比乌斯/Mertens 函数 4 O 级**：`b25-r9-mobius-opt-levels-2026-12-30.md`——9 形：1、2、1、0、2、2、255、1、39（μ −1 编码 2；M mod 256）；矩阵 r484/批 413；`miscompile_probes` **430/430**；tests **2356**；evidence OK（131/2360/6/2354/2356）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/9；B25 9/40 | miscompile 430/430；clippy 0；tests 2356；evidence 131/2360/6/2354/2356；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r9-mobius-opt-levels-2026-12-30.md`；`b25r9/` |

## B25-R9（2026-12-30，B25 第九轮；GAP-25/GL-11j 批 413：莫比乌斯/Mertens 函数 4 O 级）
- 报告 `b25-r9-mobius-opt-levels-2026-12-30.md`；探针 `b25r9/`（9 `.man` + README）；新 `miscompile_probes::b25_r9_mobius_opt_levels`（9 形：1/2/1/0/2/2/255/1/39；4 O 级 stderr 空；μ −1 编码 2）。
- 可用：mobius(n) 试除（含平方因子→0；否则 cnt 奇偶 ±1）；mu_enc −1→2；M 累加：M(10)=−1→255、M(100)=1；1..100 μ=0 计 39；μ(1)=1、μ(6)=1、μ(12)=0、μ(30)=−1、μ(42)=−1。
- 矩阵 JSON r484 + MD 批413；行数 129 不变；`miscompile_probes` 429→**430/430**；tests **2356**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 9/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R10+）：批 414+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R10 | 2026-12-30 | **GAP-25/GL-11j 批 414：Stern 二原子序列 4 O 级**：`b25-r10-stern-opt-levels-2026-12-30.md`——9 形：2、3、4、5、4、6、7、109、34；矩阵 r485/批 414；`miscompile_probes` **431/431**；tests **2357**；evidence OK（131/2361/6/2355/2357）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/10；B25 10/40 | miscompile 431/431；clippy 0；tests 2357；evidence 131/2361/6/2355/2357；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r10-stern-opt-levels-2026-12-30.md`；`b25r10/` |

## B25-R10（2026-12-30，B25 第十轮；GAP-25/GL-11j 批 414：Stern 二原子序列 4 O 级）
- 报告 `b25-r10-stern-opt-levels-2026-12-30.md`；探针 `b25r10/`（9 `.man` + README）；新 `miscompile_probes::b25_r10_stern_opt_levels`（9 形：2/3/4/5/4/6/7/109/34；4 O 级 stderr 空）。
- 可用：递归 stern(n)（n==0→0、n==1→1、偶→stern(n/2)、奇→stern(n/2)+stern(n/2+1)）；s(3)=2、s(5)=3、s(9)=4、s(11)=5、s(15)=4、s(63)=6、s(100)=7；Σ1..64=365→109；max 1..256=34。
- 矩阵 JSON r485 + MD 批414；行数 129 不变；`miscompile_probes` 430→**431/431**；tests **2357**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 10/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R11+）：批 415+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R11 | 2026-12-30 | **GAP-25/GL-11j 批 415：Farey 序列 4 O 级**：`b25-r11-farey-opt-levels-2026-12-30.md`——9 形：11、33、129、229、218、109、32、13、45；矩阵 r486/批 415；`miscompile_probes` **432/432**；tests **2358**；evidence OK（131/2362/6/2356/2358）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/11；B25 11/40 | miscompile 432/432；clippy 0；tests 2358；evidence 131/2362/6/2356/2358；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r11-farey-opt-levels-2026-12-30.md`；`b25r11/` |

## B25-R11（2026-12-30，B25 第十一轮；GAP-25/GL-11j 批 415：Farey 序列 4 O 级）
- 报告 `b25-r11-farey-opt-levels-2026-12-30.md`；探针 `b25r11/`（9 `.man` + README）；新 `miscompile_probes::b25_r11_farey_opt_levels`（9 形：11/33/129/229/218/109/32/13/45；4 O 级 stderr 空）。
- 可用：Farey 迭代（a=0,b=1,c=1,d=n；k=(n+b)/d；c=k·c−a、d=k·d−b；邻项 c·b−a·d==1 计数）；|F5|=11、|F10|=33、|F20|=129、|F100|=3045→229；F10 分母和 218、分子和 109、pairs 32、偶分母 13；F20 偶分母 45。
- 矩阵 JSON r486 + MD 批415；行数 129 不变；`miscompile_probes` 431→**432/432**；tests **2358**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 11/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R12+）：批 416+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R12 | 2026-12-30 | **GAP-25/GL-11j 批 416：Pell 方程最小解 4 O 级**：`b25-r12-pell-opt-levels-2026-12-30.md`——9 形：3、2、9、5、8、19、10、7、15；矩阵 r487/批 416；`miscompile_probes` **433/433**；tests **2359**；evidence OK（131/2363/6/2357/2359）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/12；B25 12/40；**瞬态：T8 -O0 首次返回 1，重跑 10×=7、cargo 测试通过（P-784）** | miscompile 433/433；clippy 0；tests 2359；evidence 131/2363/6/2357/2359；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r12-pell-opt-levels-2026-12-30.md`；`b25r12/` |

## B25-R12（2026-12-30，B25 第十二轮；GAP-25/GL-11j 批 416：Pell 方程最小解 4 O 级）
- 报告 `b25-r12-pell-opt-levels-2026-12-30.md`；探针 `b25r12/`（9 `.man` + README）；新 `miscompile_probes::b25_r12_pell_opt_levels`（9 形：3/2/9/5/8/19/10/7/15；4 O 级 stderr 空）。
- 可用：isqrt 牛顿 + pell_x(d)（y 从 1 递增；x2=d·y²+1、x=isqrt(x2)、x²==x2 返回 x）；D=2→3、3→2、5→9、6→5、7→8、10→19、11→10、12→7、14→15。
- **瞬态**：首次批量跑 T8_pell_x_12 的 -O0 一次返回 1（其余 O 级 7）；单独重跑 -O0 10/10=7、-O2 5/5=7；cargo 定向 4 O 级通过；未定位原因；不称 clean；已记 P-784；若复现报 Lead。
- 矩阵 JSON r487 + MD 批416；行数 129 不变；`miscompile_probes` 432→**433/433**；tests **2359**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 12/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R13+）：批 417+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R13 | 2026-12-30 | **GAP-25/GL-11j 批 417：Pisano 周期 4 O 级**：`b25-r13-pisano-opt-levels-2026-12-30.md`——9 形：3、8、6、20、24、16、12、60、10；矩阵 r488/批 417；`miscompile_probes` **434/434**；tests **2360**；evidence OK（131/2364/6/2358/2360）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/13；B25 13/40；P-784 复查 12/12=7 未复现 | miscompile 434/434；clippy 0；tests 2360；evidence 131/2364/6/2358/2360；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r13-pisano-opt-levels-2026-12-30.md`；`b25r13/` |

## B25-R13（2026-12-30，B25 第十三轮；GAP-25/GL-11j 批 417：Pisano 周期 4 O 级）
- 报告 `b25-r13-pisano-opt-levels-2026-12-30.md`；探针 `b25r13/`（9 `.man` + README）；新 `miscompile_probes::b25_r13_pisano_opt_levels`（9 形：3/8/6/20/24/16/12/60/10；4 O 级 stderr 空）。
- 可用：pisano(m)（a=0,b=1,i=1..1000：t=(a+b)%m、a=b、b=t；a==0&&b==1 返回 i）；π(2)=3、π(3)=8、π(4)=6、π(5)=20、π(6)=24、π(7)=16、π(8)=12、π(10)=60、π(11)=10。
- **P-784 复查**：T8_pell_x_12 四 O 级各 3 次 = 7（12/12）；未复现；继续观察；不称 clean。
- 矩阵 JSON r488 + MD 批417；行数 129 不变；`miscompile_probes` 433→**434/434**；tests **2360**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 13/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R14+）：批 418+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R14 | 2026-12-30 | **GAP-25/GL-11j 批 418：高合成数 4 O 级**：`b25-r14-hcn-opt-levels-2026-12-30.md`——9 形：9、15、20、72、60、16、24、30、32（840→72）；矩阵 r489/批 418；`miscompile_probes` **435/435**；tests **2361**；evidence OK（131/2365/6/2359/2361）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/14；B25 14/40 | miscompile 435/435；clippy 0；tests 2361；evidence 131/2365/6/2359/2361；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r14-hcn-opt-levels-2026-12-30.md`；`b25r14/` |

## B25-R14（2026-12-30，B25 第十四轮；GAP-25/GL-11j 批 418：高合成数 4 O 级）
- 报告 `b25-r14-hcn-opt-levels-2026-12-30.md`；探针 `b25r14/`（9 `.man` + README）；新 `miscompile_probes::b25_r14_hcn_opt_levels`（9 形：9/15/20/72/60/16/24/30/32；4 O 级 stderr 空）。
- 可用：divisors(n) 试除 i=1..√n；n=1..10000 记录 d(n)>best；HCN ≤1000={1,2,4,6,12,24,36,48,60,120,180,240,360,720,840}（15 个）；≤100 共 9；≤10000 共 20；m1000=840→72；m100=60；d(120)=16、d(360)=24、d(720)=30、d(840)=32。
- 矩阵 JSON r489 + MD 批418；行数 129 不变；`miscompile_probes` 434→**435/435**；tests **2361**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 14/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R15+）：批 419+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R15 | 2026-12-30 | **GAP-25/GL-11j 批 419：幻方（Siamese）4 O 级**：`b25-r15-magic-square-opt-levels-2026-12-30.md`——9 形：15、65、175、34、5、13、41、65、175；矩阵 r490/批 419；`miscompile_probes` **436/436**；tests **2362**；evidence OK（131/2366/6/2360/2362）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/15；B25 15/40 | miscompile 436/436；clippy 0；tests 2362；evidence 131/2366/6/2360/2362；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r15-magic-square-opt-levels-2026-12-30.md`；`b25r15/` |

## B25-R15（2026-12-30，B25 第十五轮；GAP-25/GL-11j 批 419：幻方 Siamese 构造 4 O 级）
- 报告 `b25-r15-magic-square-opt-levels-2026-12-30.md`；探针 `b25r15/`（9 `.man` + README）；新 `miscompile_probes::b25_r15_magic_square_opt_levels`（9 形：15/65/175/34/5/13/41/65/175；4 O 级 stderr 空）。
- 可用：Siamese（g[81] 步长 9；奇 n∈{3,5,7,9}：r=0、c=n/2；k=1..n²：g[r*9+c]=k；nr=(r+n−1)%n、nc=(c+1)%n；占用→下移）；中心 3→5、5→13、9→41；5 阶首行和 65；7 阶对角和 175；M3=15、M4=34、M5=65、M7=175。
- 矩阵 JSON r490 + MD 批419；行数 129 不变；`miscompile_probes` 435→**436/436**；tests **2362**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 15/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R16+）：批 420+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R16 | 2026-12-30 | **GAP-25/GL-11j 批 420：埃及分数贪心分解 4 O 级**：`b25-r16-egyptian-opt-levels-2026-12-30.md`——9 形：2、2、3、2、3、4、70、212、230（468→212、4070→230）；矩阵 r491/批 420；`miscompile_probes` **437/437**；tests **2363**；evidence OK（131/2367/6/2361/2363）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/16；B25 16/40 | miscompile 437/437；clippy 0；tests 2363；evidence 131/2367/6/2361/2363；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r16-egyptian-opt-levels-2026-12-30.md`；`b25r16/` |

## B25-R16（2026-12-30，B25 第十六轮；GAP-25/GL-11j 批 420：埃及分数贪心分解 4 O 级）
- 报告 `b25-r16-egyptian-opt-levels-2026-12-30.md`；探针 `b25r16/`（9 `.man` + README）；新 `miscompile_probes::b25_r16_egyptian_opt_levels`（9 形：2/2/3/2/3/4/70/212/230；4 O 级 stderr 空）。
- 可用：gcd；egypt_terms/egypt_last（q=(d+n−1)/n；n=n·q−d；d=d·q；约分）；2/3=[2,6]、3/4=[2,4]、4/5=[2,4,20]、5/6=[2,3]、5/7=[2,5,70]、6/7=[2,3,42]、7/8=[2,3,24]、7/15=[3,8,120]、4/13=[4,18,468]、5/13=[3,20,780]、8/11=[2,5,37,4070]。
- 矩阵 JSON r491 + MD 批420；行数 129 不变；`miscompile_probes` 436→**437/437**；tests **2363**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 16/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R17+）：批 421+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R17 | 2026-12-30 | **GAP-25/GL-11j 批 421：阶乘进制（factoradic）4 O 级**：`b25-r17-factoradic-opt-levels-2026-12-30.md`——9 形：3、6、6、9、8、12、5、3、4；矩阵 r492/批 421；`miscompile_probes` **438/438**；tests **2364**；evidence OK（131/2368/6/2362/2364）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/17；B25 17/40 | miscompile 438/438；clippy 0；tests 2364；evidence 131/2368/6/2362/2364；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r17-factoradic-opt-levels-2026-12-30.md`；`b25r17/` |

## B25-R17（2026-12-30，B25 第十七轮；GAP-25/GL-11j 批 421：阶乘进制 4 O 级）
- 报告 `b25-r17-factoradic-opt-levels-2026-12-30.md`；探针 `b25r17/`（9 `.man` + README）；新 `miscompile_probes::b25_r17_factoradic_opt_levels`（9 形：3/6/6/9/8/12/5/3/4；4 O 级 stderr 空）。
- 可用：fact(k)；top_k(n)；fsum/ftop/fmax；10=[1,2,0]、23=[3,2,1]、100=[4,0,2,0]、463=[3,4,1,0,1]、720=[1,0,0,0,0,0]、1000=[1,2,1,2,2,0]、2024=[2,4,4,1,1,0]、40320=[1,0×7]；Σ位=3/6/6/9/8/12；位数(463)=5；首位(463)=3；最大位(2024)=4。
- 矩阵 JSON r492 + MD 批421；行数 129 不变；`miscompile_probes` 437→**438/438**；tests **2364**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 17/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R18+）：批 422+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R18 | 2026-12-30 | **GAP-25/GL-11j 批 422：最大质因数 LPF 4 O 级**：`b25-r18-lpf-opt-levels-2026-12-30.md`——9 形：2、3、7、23、97、5、37、23、123；矩阵 r493/批 422；`miscompile_probes` **439/439**；tests **2365**；evidence OK（131/2369/6/2363/2365）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/18；B25 18/40 | miscompile 439/439；clippy 0；tests 2365；evidence 131/2369/6/2363/2365；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r18-lpf-opt-levels-2026-12-30.md`；`b25r18/` |

## B25-R18（2026-12-30，B25 第十八轮；GAP-25/GL-11j 批 422：最大质因数 4 O 级）
- 报告 `b25-r18-lpf-opt-levels-2026-12-30.md`；探针 `b25r18/`（9 `.man` + README）；新 `miscompile_probes::b25_r18_lpf_opt_levels`（9 形：2/3/7/23/97/5/37/23/123；4 O 级 stderr 空）。
- 可用：lpf(n) 试除 d=2..√m（除尽 best=d；余 m>1 best=m）；2→2、12→3、35→7、46→23、97→97、100→5、999→37、1000→5、2024→23、2310→11、1024→2；ΣLPF(2..100) mod 256=123。
- 矩阵 JSON r493 + MD 批422；行数 129 不变；`miscompile_probes` 438→**439/439**；tests **2365**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 18/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R19+）：批 423+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R19 | 2026-12-30 | **GAP-25/GL-11j 批 423：棋盘马步 4 O 级**：`b25-r19-knight-opt-levels-2026-12-30.md`——9 形：16、48、96、80、1、16、2、8、8（336→80）；矩阵 r494/批 423；`miscompile_probes` **440/440**；tests **2366**；evidence OK（131/2370/6/2364/2366）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/19；B25 19/40；定向测试首跑 lld-link permission denied（stale temp）重试通过 | miscompile 440/440；clippy 0；tests 2366；evidence 131/2370/6/2364/2366；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r19-knight-opt-levels-2026-12-30.md`；`b25r19/` |

## B25-R19（2026-12-30，B25 第十九轮；GAP-25/GL-11j 批 423：棋盘马步 4 O 级）
- 报告 `b25-r19-knight-opt-levels-2026-12-30.md`；探针 `b25r19/`（9 `.man` + README）；新 `miscompile_probes::b25_r19_knight_opt_levels`（9 形：16/48/96/80/1/16/2/8/8；4 O 级 stderr 空；336→80）。
- 可用：degree(n,r,c)（8 位移 drs/dcs；越界不计数）；总步数 3→16、4→48、5→96、6→160、8→336→80；5×5 度 8 格数 1、8×8 度 8 格数 16；8×8 角 2；5×5 中心 8；5×5 最大度 8。
- **瞬态**：定向 cargo 测试首跑 lld-link permission denied（Temp\lanc-11684\a.out；stale temp），重试第 2 次通过；已知环境瞬态；不称 clean。
- 矩阵 JSON r494 + MD 批423；行数 129 不变；`miscompile_probes` 439→**440/440**；tests **2366**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 19/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R20+）：批 424+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R20 | 2026-12-30 | **GAP-25/GL-11j 批 424：初等元胞自动机 Rule 30/110 4 O 级（半程 20/40）**：`b25-r20-eca-opt-levels-2026-12-30.md`——9 形：3、6、9、12、11、73、3、8、47；矩阵 r495/批 424；`miscompile_probes` **441/441**；tests **2367**；evidence OK（131/2371/6/2365/2367）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/20；B25 20/40 | miscompile 441/441；clippy 0；tests 2367；evidence 131/2371/6/2365/2367；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r20-eca-opt-levels-2026-12-30.md`；`b25r20/` |

## B25-R20（2026-12-30，B25 第二十轮 / **半程 20/40**；GAP-25/GL-11j 批 424：初等元胞自动机 Rule 30/110 4 O 级）
- 报告 `b25-r20-eca-opt-levels-2026-12-30.md`；探针 `b25r20/`（9 `.man` + README）；新 `miscompile_probes::b25_r20_eca_opt_levels`（9 形：3/6/9/12/11/73/3/8/47；4 O 级 stderr 空）。
- 可用：step(rule,l,c,r)（pat=l·4+c·2+r；rule 右移 pat 位取 %2）；row[63]/nxt[63] 0 边界（1..61，种子 31）；Rule30 ones [1,3,3,6,4,9,5,12,7,12,11] total 73；Rule110 [1,2,3,3,5,3,5,6,8,5,6] total 47。
- 矩阵 JSON r495 + MD 批424；行数 129 不变；`miscompile_probes` 440→**441/441**；tests **2367**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- **半程**：B25 20/40（R1–R20；批 405–424；矩阵 r476–r495）；余 R21–R40（批 425–444）。
- 状态：**B25 20/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R21+）：批 425+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R21 | 2026-12-30 | **GAP-25/GL-11j 批 425：兰顿蚂蚁 4 O 级**：`b25-r21-ant-opt-levels-2026-12-30.md`——9 形：6、12、20、40、62、118、2、4、6；矩阵 r496/批 425；`miscompile_probes` **442/442**；tests **2368**；evidence OK（131/2372/6/2366/2368）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/21；B25 21/40；**观察：201×201 `[0i64; 40401]` 编译失控（clang ~19GB/10min+），改 41×41 后正常（P-793；不新开 IR/P0）** | miscompile 442/442；clippy 0；tests 2368；evidence 131/2372/6/2366/2368；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r21-ant-opt-levels-2026-12-30.md`；`b25r21/` |

## B25-R21（2026-12-30，B25 第二十一轮；GAP-25/GL-11j 批 425：兰顿蚂蚁 4 O 级）
- 报告 `b25-r21-ant-opt-levels-2026-12-30.md`；探针 `b25r21/`（9 `.man` + README）；新 `miscompile_probes::b25_r21_ant_opt_levels`（9 形：6/12/20/40/62/118/2/4/6；4 O 级 stderr 空）。
- 可用：g[1681] 41×41 中心 (20,20)；白右转涂黑/黑左转涂白；d 上右下左；t=10..1000 记录 black 与 |位移|；黑格 10→6、50→12、100→20、200→40、500→62、1000→118；|dr|200=2、|dc|200=4、|dr|1000=6。
- **重要观察（性能坑；不新开 IR/P0）**：初版 201×201 `[0i64; 40401]` 使 lanc 编译失控（clang ~19GB、10min+、600s 超时）；终止自启进程并改 41×41（1681）后正常（~5s/例）；疑似大数组字面量编译代价爆炸；记 P-793 供 Lead 评估；不称安全/clean。
- 矩阵 JSON r496 + MD 批425；行数 129 不变；`miscompile_probes` 441→**442/442**；tests **2368**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 21/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R22+）：批 426+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R22 | 2026-12-30 | **GAP-25/GL-11j 批 426：图灵机 BB(3) 4 O 级**：`b25-r22-turing-opt-levels-2026-12-30.md`——9 形：14、6、1、2、3、4、4、2、4；矩阵 r497/批 426；`miscompile_probes` **443/443**；tests **2369**；evidence OK（131/2373/6/2367/2369）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/22；B25 22/40 | miscompile 443/443；clippy 0；tests 2369；evidence 131/2373/6/2367/2369；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r22-turing-opt-levels-2026-12-30.md`；`b25r22/` |

## B25-R22（2026-12-30，B25 第二十二轮；GAP-25/GL-11j 批 426：图灵机 BB(3) 4 O 级）
- 报告 `b25-r22-turing-opt-levels-2026-12-30.md`；探针 `b25r22/`（9 `.man` + README）；新 `miscompile_probes::b25_r22_turing_opt_levels`（9 形：14/6/1/2/3/4/4/2/4；4 O 级 stderr 空）。
- 可用：BB(3) 冠军机 A/B/C（ws=[1,1,0,1,1,1]、mvs=[1,1,1,1,−1,−1]、nsts=[1,3,2,1,2,0]；idx=st·2+sym）；tape[61] 中心 30；steps=14、ones=6、终头偏移 2、maxoff 4；ones t1/t3/t4/t6/t10 = 1/2/3/4/4。
- 矩阵 JSON r497 + MD 批426；行数 129 不变；`miscompile_probes` 442→**443/443**；tests **2369**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 22/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R23+）：批 427+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R23 | 2026-12-30 | **GAP-25/GL-11j 批 427：七段数码管 4 O 级**：`b25-r23-seven-seg-opt-levels-2026-12-30.md`——9 形：49、20、28、14、3、7、2、5、28；矩阵 r498/批 427；`miscompile_probes` **444/444**；tests **2370**；evidence OK（131/2374/6/2368/2370）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/23；B25 23/40；**瞬态：T2 -O2 首次=1，重跑 48/48=20、cargo 测试通过（P-795；第 2 次单 O 级偶发 1）** | miscompile 444/444；clippy 0；tests 2370；evidence 131/2374/6/2368/2370；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r23-seven-seg-opt-levels-2026-12-30.md`；`b25r23/` |

## B25-R23（2026-12-30，B25 第二十三轮；GAP-25/GL-11j 批 427：七段数码管 4 O 级）
- 报告 `b25-r23-seven-seg-opt-levels-2026-12-30.md`；探针 `b25r23/`（9 `.man` + README）；新 `miscompile_probes::b25_r23_seven_seg_opt_levels`（9 形：49/20/28/14/3/7/2/5/28；4 O 级 stderr 空）。
- 可用：7 段掩码 ms=[63,6,91,79,102,109,125,7,127,111]；pc/dseg/segsum/trans；seg(0..9)=[6,2,5,5,4,5,6,3,7,6]；seg(2024)=20、8888=28、1977=14；6 段数字 3；max 7、min 2；trans(1,2)=5；Σtrans(0..8)=28。
- **瞬态（第 2 次）**：T2_seg_2024 -O2 首次=1（其余 20，stderr 空）；重跑 -O0/-O2/-O3/-Os 各 12 次=48/48=20；cargo 定向 4 O 级通过；第 1 次为 R12 T8_pell_x_12 -O0（12/12 未复现）；未定位；疑环境瞬态；不新开 IR/P0；不称 clean；记 P-795；若复现报 Lead。
- 矩阵 JSON r498 + MD 批427；行数 129 不变；`miscompile_probes` 443→**444/444**；tests **2370**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 23/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R24+）：批 428+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R24 | 2026-12-30 | **GAP-25/GL-11j 批 428：干支/生肖 4 O 级**：`b25-r24-ganzhi-opt-levels-2026-12-30.md`——9 形：0、4、4、6、4、2、6、40、16；矩阵 r499/批 428；`miscompile_probes` **445/445**；tests **2371**；evidence OK（131/2375/6/2369/2371）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/24；B25 24/40 | miscompile 445/445；clippy 0；tests 2371；evidence 131/2375/6/2369/2371；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r24-ganzhi-opt-levels-2026-12-30.md`；`b25r24/` |

## B25-R24（2026-12-30，B25 第二十四轮；GAP-25/GL-11j 批 428：干支/生肖 4 O 级）
- 报告 `b25-r24-ganzhi-opt-levels-2026-12-30.md`；探针 `b25r24/`（9 `.man` + README）；新 `miscompile_probes::b25_r24_ganzhi_opt_levels`（9 形：0/4/4/6/4/2/6/40/16；4 O 级 stderr 空）。
- 可用：stem(y)=(y−4)%10；branch(y)=(y−4)%12（生肖同索引）；sexa(y)=(y−4)%60；1984→(0,0,0) 甲子；2000→(6,4,16) 庚辰；2024→(0,4,40) 甲辰/龙；2026→(2,6,42) 丙午；1900→(6,0,36)。
- 矩阵 JSON r499 + MD 批428；行数 129 不变；`miscompile_probes` 444→**445/445**；tests **2371**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 24/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R25+）：批 429+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R25 | 2026-12-30 | **GAP-25/GL-11j 批 429：阶乘末尾零 4 O 级**：`b25-r25-trailing-zero-opt-levels-2026-12-30.md`——9 形：2、6、24、249、253、247、225、96、100（503→247、1249→225、1124→100）；矩阵 r500/批 429；`miscompile_probes` **446/446**；tests **2372**；evidence OK（131/2376/6/2370/2372）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/25；B25 25/40 | miscompile 446/446；clippy 0；tests 2372；evidence 131/2376/6/2370/2372；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r25-trailing-zero-opt-levels-2026-12-30.md`；`b25r25/` |

## B25-R25（2026-12-30，B25 第二十五轮；GAP-25/GL-11j 批 429：阶乘末尾零 4 O 级）
- 报告 `b25-r25-trailing-zero-opt-levels-2026-12-30.md`；探针 `b25r25/`（9 `.man` + README）；新 `miscompile_probes::b25_r25_trailing_zero_opt_levels`（9 形：2/6/24/249/253/247/225/96/100；4 O 级 stderr 空）。
- 可用：tz(n)：s=0、p=5；while p≤n：s+=n/p；p*=5；10→2、25→6、100→24、1000→249、1024→253、2024→503→247、5000→1249→225、100000→24999；1..100 tz>0 96；Σtz(1..100)=1124→100。
- 矩阵 JSON r500 + MD 批429；行数 129 不变；`miscompile_probes` 445→**446/446**；tests **2372**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 25/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R26+）：批 430+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R26 | 2026-12-30 | **GAP-25/GL-11j 批 430：Zeckendorf 表示 4 O 级**：`b25-r26-zeckendorf-opt-levels-2026-12-30.md`——9 形：2、3、2、5、5、8、61、194、4（1597→61、10946→194）；矩阵 r501/批 430；`miscompile_probes` **447/447**；tests **2373**；evidence OK（131/2377/6/2371/2373）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/26；B25 26/40 | miscompile 447/447；clippy 0；tests 2373；evidence 131/2377/6/2371/2373；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r26-zeckendorf-opt-levels-2026-12-30.md`；`b25r26/` |

## B25-R26（2026-12-30，B25 第二十六轮；GAP-25/GL-11j 批 430：Zeckendorf 表示 4 O 级）
- 报告 `b25-r26-zeckendorf-opt-levels-2026-12-30.md`；探针 `b25r26/`（9 `.man` + README）；新 `miscompile_probes::b25_r26_zeckendorf_opt_levels`（9 形：2/3/2/5/5/8/61/194/4；4 O 级 stderr 空）。
- 可用：fibs[32]（F2=1、F3=2 起）；贪心 i=k−1..0；zterms 计数、zmax 最大项；10=[8,2]、100=[89,8,3]、1000=[987,13]、2024=[1597,377,34,13,3]、12345=[10946,987,377,34,1]、99999=[75025,17711,6765,377,89,21,8,3]、123456=[121393,1597,377,89]；max 2024=1597→61、12345=10946→194。
- 矩阵 JSON r501 + MD 批430；行数 129 不变；`miscompile_probes` 446→**447/447**；tests **2373**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 26/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R27+）：批 431+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R27 | 2026-12-30 | **GAP-25/GL-11j 批 431：梅森素数 4 O 级**：`b25-r27-mersenne-opt-levels-2026-12-30.md`——9 形：1、1、0、1、1、0、1、8、255；矩阵 r502/批 431；`miscompile_probes` **448/448**；tests **2374**；evidence OK（131/2378/6/2372/2374）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/27；B25 27/40 | miscompile 448/448；clippy 0；tests 2374；evidence 131/2378/6/2372/2374；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r27-mersenne-opt-levels-2026-12-30.md`；`b25r27/` |

## B25-R27（2026-12-30，B25 第二十七轮；GAP-25/GL-11j 批 431：梅森素数 4 O 级）
- 报告 `b25-r27-mersenne-opt-levels-2026-12-30.md`；探针 `b25r27/`（9 `.man` + README）；新 `miscompile_probes::b25_r27_mersenne_opt_levels`（9 形：1/1/0/1/1/0/1/8/255；4 O 级 stderr 空）。
- 可用：is_prime 试除；mersenne(p)=2^p−1；ps=[2,3,5,7,11,13,17,19,23,29,31]；素数 p 2,3,5,7,13,17,19,31（8 个）；合数 11→2047=23·89、23、29；M11 mod256=255；M31=2147483647。
- 矩阵 JSON r502 + MD 批431；行数 129 不变；`miscompile_probes` 447→**448/448**；tests **2374**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 27/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R28+）：批 432+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R28 | 2026-12-30 | **GAP-25/GL-11j 批 432：威尔逊定理验算 4 O 级**：`b25-r28-wilson-opt-levels-2026-12-30.md`——9 形：2、4、0、6、0、0、10、12、16；矩阵 r503/批 432；`miscompile_probes` **449/449**；tests **2375**；evidence OK（131/2379/6/2373/2375）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/28；B25 28/40 | miscompile 449/449；clippy 0；tests 2375；evidence 131/2379/6/2373/2375；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r28-wilson-opt-levels-2026-12-30.md`；`b25r28/` |

## B25-R28（2026-12-30，B25 第二十八轮；GAP-25/GL-11j 批 432：威尔逊定理验算 4 O 级）
- 报告 `b25-r28-wilson-opt-levels-2026-12-30.md`；探针 `b25r28/`（9 `.man` + README）；新 `miscompile_probes::b25_r28_wilson_opt_levels`（9 形：2/4/0/6/0/0/10/12/16；4 O 级 stderr 空）。
- 可用：wmod(n)：f=1、i=1；while i<n：f=f·i%n；4→2、5→4、6→0、7→6、8→0、9→0、10→0、11→10、12→0、13→12、17→16、19→18；素数 (n−1)!≡n−1，合数非 n−1。
- 矩阵 JSON r503 + MD 批432；行数 129 不变；`miscompile_probes` 448→**449/449**；tests **2375**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 28/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R29+）：批 433+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R29 | 2026-12-30 | **GAP-25/GL-11j 批 433：欧几里得数 4 O 级**：`b25-r29-euclid-opt-levels-2026-12-30.md`——9 形：3、7、211、79、107、135、47、0、1（E6→79、E8→107、E9→135、E10→47）；矩阵 r504/批 433；`miscompile_probes` **450/450**；tests **2376**；evidence OK（131/2380/6/2374/2376）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/29；B25 29/40 | miscompile 450/450；clippy 0；tests 2376；evidence 131/2380/6/2374/2376；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r29-euclid-opt-levels-2026-12-30.md`；`b25r29/` |

## B25-R29（2026-12-30，B25 第二十九轮；GAP-25/GL-11j 批 433：欧几里得数 4 O 级）
- 报告 `b25-r29-euclid-opt-levels-2026-12-30.md`；探针 `b25r29/`（9 `.man` + README）；新 `miscompile_probes::b25_r29_euclid_opt_levels`（9 形：3/7/211/79/107/135/47/0/1；4 O 级 stderr 空）。
- 可用：is_prime 试除；euclid(n)=前 n 素数乘积+1；E1=3、E2=7、E3=31、E4=211、E5=2311（素）；E6=30031=59·509、E7=510511、E8=9699691、E9=223092871、E10=6469693231（合）；mod256 E6→79、E8→107、E9→135、E10→47。
- 矩阵 JSON r504 + MD 批433；行数 129 不变；`miscompile_probes` 449→**450/450**；tests **2376**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 29/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R30+）：批 434+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R30 | 2026-12-30 | **GAP-25/GL-11j 批 434：算盘（珠数）4 O 级**：`b25-r30-suanpan-opt-levels-2026-12-30.md`——9 形：25、8、20、10、11、20、1、3、4；矩阵 r505/批 434；`miscompile_probes` **451/451**；tests **2377**；evidence OK（131/2381/6/2375/2377）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/30；B25 30/40 | miscompile 451/451；clippy 0；tests 2377；evidence 131/2381/6/2375/2377；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r30-suanpan-opt-levels-2026-12-30.md`；`b25r30/` |

## B25-R30（2026-12-30，B25 第三十轮；GAP-25/GL-11j 批 434：算盘珠数 4 O 级）
- 报告 `b25-r30-suanpan-opt-levels-2026-12-30.md`；探针 `b25r30/`（9 `.man` + README）；新 `miscompile_probes::b25_r30_suanpan_opt_levels`（9 形：25/8/20/10/11/20/1/3/4；4 O 级 stderr 空）。
- 可用：dbeads(d)=（d≥5 ? 1 : 0）+d%5（Σ0..9=25）；bsum 逐位；uppers 逐位 d≥5 计数；2024→8、9999→20、5678→10、12345→11、88888→20、100→1、555→3、6789→14；5678 上珠=4。
- 矩阵 JSON r505 + MD 批434；行数 129 不变；`miscompile_probes` 450→**451/451**；tests **2377**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 30/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R31+）：批 435+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R31 | 2026-12-30 | **GAP-25/GL-11j 批 435：幸运数筛 4 O 级**：`b25-r31-lucky-opt-levels-2026-12-30.md`——9 形：4、13、23、85、153、5、101、49、79（261→5、613→101、19249→49）；矩阵 r506/批 435；`miscompile_probes` **452/452**；tests **2378**；evidence OK（131/2382/6/2376/2378）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/31；B25 31/40 | miscompile 452/452；clippy 0；tests 2378；evidence 131/2382/6/2376/2378；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r31-lucky-opt-levels-2026-12-30.md`；`b25r31/` |

## B25-R31（2026-12-30，B25 第三十一轮；GAP-25/GL-11j 批 435：幸运数筛 4 O 级）
- 报告 `b25-r31-lucky-opt-levels-2026-12-30.md`；探针 `b25r31/`（9 `.man` + README）；新 `miscompile_probes::b25_r31_lucky_opt_levels`（9 形：4/13/23/85/153/5/101/49/79；4 O 级 stderr 空）。
- 可用：a[1001]/b[1001]；a[i]=2i+1（<1000）；idx=1；step=a[idx]；过滤 (j+1)%step≠0 到 b 拷回；长 1999；计数 ≤10=4、≤50=13、≤100=23、≤500=85、≤1000=153；kth 20=79、50=261→5、100=613→101；Σ≤500=19249→49。
- 矩阵 JSON r506 + MD 批435；行数 129 不变；`miscompile_probes` 451→**452/452**；tests **2378**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 31/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R32+）：批 436+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R32 | 2026-12-30 | **GAP-25/GL-11j 批 436：欧拉多项式 n²+n+41 4 O 级**：`b25-r32-euler-poly-opt-levels-2026-12-30.md`——9 形：41、43、151、205、203、145、40、0、0（461→205、971→203、1681→145）；矩阵 r507/批 436；`miscompile_probes` **453/453**；tests **2379**；evidence OK（131/2383/6/2377/2379）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/32；B25 32/40；**瞬态第 3 次：T1 -O0 首次=1，重跑 48/48=41、cargo 通过；同轮 lld-link permission denied 首跑、重试过；更正前两次“stderr 空”系脚本误记（P-804）** | miscompile 453/453；clippy 0；tests 2379；evidence 131/2383/6/2377/2379；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r32-euler-poly-opt-levels-2026-12-30.md`；`b25r32/` |

## B25-R32（2026-12-30，B25 第三十二轮；GAP-25/GL-11j 批 436：欧拉多项式 n²+n+41 4 O 级）
- 报告 `b25-r32-euler-poly-opt-levels-2026-12-30.md`；探针 `b25r32/`（9 `.man` + README）；新 `miscompile_probes::b25_r32_euler_poly_opt_levels`（9 形：41/43/151/205/203/145/40/0/0；4 O 级）。
- 可用：poly(n)=n·n+n+41；is_prime 试除；n=0..39 全素=40；p(40)=1681=41² 合；p(41)=1763=41·43 合；p(20)=461→205、p(30)=971→203、p(40)=1681→145、p(39)=1601→65；p(42)=1847 素。
- **瞬态第 3 次 + 更正**：T1_p_0 -O0 首次=1；重跑 48/48=41、cargo 通过；同轮定向测试首跑 lld-link permission denied（Temp\lanc-32256\a.out），重试通过；**更正**：前两次（R12、R23）探针脚本只打印最后一个 O 级的 stderr → “stderr 空”系误记；推断三次同属环境瞬态（杀软/并发锁 exe；conformance.rs 已记）；后续脚本逐次记 stderr；不新开 IR/P0；不称 clean；记 P-804；建议 Lead 关注。
- 矩阵 JSON r507 + MD 批436；行数 129 不变；`miscompile_probes` 452→**453/453**；tests **2379**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 32/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R33+）：批 437+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R33 | 2026-12-30 | **GAP-25/GL-11j 批 437：莫茨金数 4 O 级**：`b25-r33-motzkin-opt-levels-2026-12-30.md`——9 形：9、51、127、67、67、140、166、151、39（323→67、835→67、2188→140、5798→166、15511→151、24871→39）；矩阵 r508/批 437；`miscompile_probes` **454/454**；tests **2380**；evidence OK（131/2384/6/2378/2380）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/33；B25 33/40 | miscompile 454/454；clippy 0；tests 2380；evidence 131/2384/6/2378/2380；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r33-motzkin-opt-levels-2026-12-30.md`；`b25r33/` |

## B25-R33（2026-12-30，B25 第三十三轮；GAP-25/GL-11j 批 437：莫茨金数 4 O 级）
- 报告 `b25-r33-motzkin-opt-levels-2026-12-30.md`；探针 `b25r33/`（9 `.man` + README）；新 `miscompile_probes::b25_r33_motzkin_opt_levels`（9 形：9/51/127/67/67/140/166/151/39；4 O 级，逐次 stderr 空）。
- 可用：motzkin(n)：n=0/1→1；a=1、b=1；k=2..n：c=((2k+1)b+(3k−3)a)/(k+2)；序列 M0..M13=1,1,2,4,9,21,51,127,323,835,2188,5798,15511,41835；mod256：M8→67、M9→67、M10→140、M11→166、M12→151、M13→107；Σ0..12=24871→39。
- 矩阵 JSON r508 + MD 批437；行数 129 不变；`miscompile_probes` 453→**454/454**；tests **2380**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 33/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R34+）：批 438+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R34 | 2026-12-30 | **GAP-25/GL-11j 批 438：大施罗德数 4 O 级**：`b25-r34-schroder-opt-levels-2026-12-30.md`——9 形：6、22、90、138、14、110、114、18、153（394→138、1806→14、8558→110、41586→114、206098→18、1296281→153）；矩阵 r509/批 438；`miscompile_probes` **455/455**；tests **2381**；evidence OK（131/2385/6/2379/2381）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/34；B25 34/40 | miscompile 455/455；clippy 0；tests 2381；evidence 131/2385/6/2379/2381；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r34-schroder-opt-levels-2026-12-30.md`；`b25r34/` |

## B25-R34（2026-12-30，B25 第三十四轮；GAP-25/GL-11j 批 438：大施罗德数 4 O 级）
- 报告 `b25-r34-schroder-opt-levels-2026-12-30.md`；探针 `b25r34/`（9 `.man` + README）；新 `miscompile_probes::b25_r34_schroder_opt_levels`（9 形：6/22/90/138/14/110/114/18/153；4 O 级，逐次 stderr 空）。
- 可用：schroder(n)：S0=1、S1=2；c=(3(2k−1)b−(k−2)a)/(k+1)；S0..S12=1,2,6,22,90,394,1806,8558,41586,206098,1037718,5293446,27297738；mod256：S5→138、S6→14、S7→110、S8→114、S9→18、S10→150、S11→134、S12→202；Σ0..10=1296281→153。
- 矩阵 JSON r509 + MD 批438；行数 129 不变；`miscompile_probes` 454→**455/455**；tests **2381**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 34/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R35+）：批 439+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R35 | 2026-12-30 | **GAP-25/GL-11j 批 439：乌拉姆螺旋对角线素数计数 4 O 级**：`b25-r35-ulam-opt-levels-2026-12-30.md`——9 形：2、3、3、5、3、6、4、6、10；矩阵 r510/批 439；`miscompile_probes` **456/456**；tests **2382**；evidence OK（131/2386/6/2380/2382）；行 129 不变；clippy 0；contract-bi PASS；CI 里程碑（~01:40）B24 success 18；failure 2（R6/R7 设置步，保留不 rerun）；in_progress 15；queued 5；clean 0/35；B25 35/40 | miscompile 456/456；clippy 0；tests 2382；evidence 131/2386/6/2380/2382；borrow 179；矩阵 129；R-12 11/11 | **CI（~01:40）：B24 success 18；failure 2（R6/R7 设置步，非测试断言）；in_progress 15；queued 5**；全量门未跑 | `b25-r35-ulam-opt-levels-2026-12-30.md`；`b25r35/` |

## B25-R35（2026-12-30，B25 第三十五轮；GAP-25/GL-11j 批 439：乌拉姆螺旋对角线素数计数 4 O 级）
- 报告 `b25-r35-ulam-opt-levels-2026-12-30.md`；探针 `b25r35/`（9 `.man` + README）；新 `miscompile_probes::b25_r35_ulam_opt_levels`（9 形：2/3/3/5/3/6/4/6/10；4 O 级，逐次 stderr 空）。
- 可用：11×11 网格 g[121]；中心 (5,5)=1；右/上/左/下；steps=1,1,2,2,3,3…；diagcnt(n,anti) 取中心 n×n 子方阵主/副对角线试除判素；主/副素数：5×5 2/3、7×7 3/5、9×9 3/6、11×11 4/6；总 10。
- 矩阵 JSON r510 + MD 批439；行数 129 不变；`miscompile_probes` 455→**456/456**；tests **2382**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 里程碑（~01:40）：B24 success 18；failure 2（R6/R7 设置步；保留不 rerun）；in_progress 15；queued 5；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 35/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R36+）：批 440+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R36 | 2026-12-30 | **GAP-25/GL-11j 批 440：雷卡曼数列 4 O 级**：`b25-r36-recaman-opt-levels-2026-12-30.md`——9 形：11、42、45、38、33、28、164、92、139；矩阵 r511/批 440；`miscompile_probes` **457/457**；tests **2383**；evidence OK（131/2387/6/2381/2383）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~04:40）B25 success 30（R1–R27、R29、R31、R32）；in_progress 5（R28、R30、R33–R35，windows-latest 挂起）；failure 0；clean 0/36；B25 36/40 | miscompile 457/457；clippy 0；tests 2383；evidence 131/2387/6/2381/2383；borrow 179；矩阵 129；R-12 11/11 | **CI（~04:40）：B25 success 30（R1–R27、R29、R31、R32）；in_progress 5（R28、R30、R33–R35，windows-latest 挂起）；failure 0**；全量门未跑 | `b25-r36-recaman-opt-levels-2026-12-30.md`；`b25r36/` |

## B25-R36（2026-12-30，B25 第三十六轮；GAP-25/GL-11j 批 440：雷卡曼数列 4 O 级）
- 报告 `b25-r36-recaman-opt-levels-2026-12-30.md`；探针 `b25r36/`（9 `.man` + README）；新 `miscompile_probes::b25_r36_recaman_opt_levels`（9 形：11/42/45/38/33/28/164/92/139；4 O 级，逐次 stderr 空）。
- 可用：a0=0；递推 `cand=prev−i`，若 `cand>0` 且不在已生成项中则取 `cand`，否则取 `prev+i`；a0..a30=0,1,3,6,2,7,13,20,12,21,11,22,10,23,9,24,8,25,43,62,42,63,41,18,42,17,43,16,44,15,45；a40=38、a50=33、a60=28、a70=155、a80=154、a90=159、a100=164；a0..a100 有 92 个不同值（重复 9 次；含 a20=a24=42）；max a0..a100=228；Σa0..a49=1931→139；减步（用 sub 的步数）1..100 共 46。
- 矩阵 JSON r511 + MD 批440；行数 129 不变；`miscompile_probes` 456→**457/457**；tests **2383**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~04:40）**：B25 success 30（R1–R27、R29、R31、R32）；in_progress 5（R28、R30、R33–R35，均 windows-latest 挂起；其余 3 job success）；failure 0；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 36/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R37+）：批 441+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R37 | 2026-12-30 | **GAP-25/GL-11j 批 441：外观数列 4 O 级**：`b25-r37-look-and-say-opt-levels-2026-12-30.md`——9 形：10、20、34、62、12、10、11、32、56；矩阵 r512/批 441；`miscompile_probes` **458/458**；tests **2384**；evidence OK（131/2388/6/2382/2384）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~04:40）B25 success 30（R1–R27、R29、R31、R32）；in_progress 5（R28、R30、R33–R35，windows-latest 挂起）；failure 0；clean 0/37；B25 37/40 | miscompile 458/458；clippy 0；tests 2384；evidence 131/2388/6/2382/2384；borrow 179；矩阵 129；R-12 11/11 | **CI（~04:40）：B25 success 30（R1–R27、R29、R31、R32）；in_progress 5（R28、R30、R33–R35，windows-latest 挂起）；failure 0**；全量门未跑 | `b25-r37-look-and-say-opt-levels-2026-12-30.md`；`b25r37/` |

## B25-R37（2026-12-30，B25 第三十七轮；GAP-25/GL-11j 批 441：外观数列 4 O 级）
- 报告 `b25-r37-look-and-say-opt-levels-2026-12-30.md`；探针 `b25r37/`（9 `.man` + README）；新 `miscompile_probes::b25_r37_look_and_say_opt_levels`（9 形：10/20/34/62/12/10/11/32/56；4 O 级，逐次 stderr 空）。
- 可用：从 `1` 起；下一项=对上一项的每段（同数字连续）写「段长 + 数字」；项 1..15 长度=1,2,2,4,6,6,8,10,14,20,26,34,46,62,78；项 8=1113213211（长 10）；项 10=13211311123113112211（长 20；1×12、2×4、3×4；数位和 32）；项 12 长 34（1×18、2×10、3×6；数位和 56）；项 14 长 62（1×33、2×18、3×11；数位和 102）；项 12=31131211131221131211132211…（首 3 尾 1）；本范围段长≤3（计数记 1 位）。
- 矩阵 JSON r512 + MD 批441；行数 129 不变；`miscompile_probes` 457→**458/458**；tests **2384**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~04:40）**：B25 success 30（R1–R27、R29、R31、R32）；in_progress 5（R28、R30、R33–R35，均 windows-latest 挂起；其余 3 job success）；failure 0；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 37/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R38+）：批 442+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R38 | 2026-12-30 | **GAP-25/GL-11j 批 442：科拉科斯基序列 4 O 级**：`b25-r38-kolakoski-opt-levels-2026-12-30.md`——9 形：10、25、49、51、151、225、66、100、59；矩阵 r513/批 442；`miscompile_probes` **459/459**；tests **2385**；evidence OK（131/2389/6/2383/2385）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~04:40）B25 success 30（R1–R27、R29、R31、R32）；in_progress 5（R28、R30、R33–R35，windows-latest 挂起）；failure 0；clean 0/38；B25 38/40 | miscompile 459/459；clippy 0；tests 2385；evidence 131/2389/6/2383/2385；borrow 179；矩阵 129；R-12 11/11 | **CI（~04:40）：B25 success 30（R1–R27、R29、R31、R32）；in_progress 5（R28、R30、R33–R35，windows-latest 挂起）；failure 0**；全量门未跑 | `b25-r38-kolakoski-opt-levels-2026-12-30.md`；`b25r38/` |

## B25-R38（2026-12-30，B25 第三十八轮；GAP-25/GL-11j 批 442：科拉科斯基序列 4 O 级）
- 报告 `b25-r38-kolakoski-opt-levels-2026-12-30.md`；探针 `b25r38/`（9 `.man` + README）；新 `miscompile_probes::b25_r38_kolakoski_opt_levels`（9 形：10/25/49/51/151/225/66/100/59；4 O 级，逐次 stderr 空）。
- 可用：K=1,2,2,1,1,2,1,2,2,1,2,2,1,1,2,1,1,2,2,1,2,1,1,2,1,2,2,1,1,2,…；k[0..2]=1,2,2，按 k[i] 个交替 1/2 扩张（游程长度=自身）；前 20 项 1×10/2×10；前 50 项 1×25/2×25；前 100 项 1×49、2×51、和 151、游程 66；前 150 项 1×75、2×75、和 225、游程 100；前 200 项和 300→44、游程 134；第 30 个 1 在位置 59（第 50 个在 101）；max 游程=2。
- 矩阵 JSON r513 + MD 批442；行数 129 不变；`miscompile_probes` 458→**459/459**；tests **2385**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~04:40）**：B25 success 30（R1–R27、R29、R31、R32）；in_progress 5（R28、R30、R33–R35，均 windows-latest 挂起；其余 3 job success）；failure 0；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 38/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R39+）：批 443+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R39 | 2026-12-30 | **GAP-25/GL-11j 批 443：戈洛姆自描述序列 4 O 级**：`b25-r39-golomb-opt-levels-2026-12-30.md`——9 形：5、8、10、13、21、27、32、8、178；矩阵 r514/批 443；`miscompile_probes` **460/460**；tests **2386**；evidence OK（131/2390/6/2384/2386）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~04:40）B25 success 30（R1–R27、R29、R31、R32）；in_progress 5（R28、R30、R33–R35，windows-latest 挂起）；failure 0；clean 0/39；B25 39/40 | miscompile 460/460；clippy 0；tests 2386；evidence 131/2390/6/2384/2386；borrow 179；矩阵 129；R-12 11/11 | **CI（~04:40）：B25 success 30（R1–R27、R29、R31、R32）；in_progress 5（R28、R30、R33–R35，windows-latest 挂起）；failure 0**；全量门未跑 | `b25-r39-golomb-opt-levels-2026-12-30.md`；`b25r39/` |

## B25-R39（2026-12-30，B25 第三十九轮；GAP-25/GL-11j 批 443：戈洛姆自描述序列 4 O 级）
- 报告 `b25-r39-golomb-opt-levels-2026-12-30.md`；探针 `b25r39/`（9 `.man` + README）；新 `miscompile_probes::b25_r39_golomb_opt_levels`（9 形：5/8/10/13/21/27/32/8/178；4 O 级，逐次 stderr 空）。
- 可用：g(1)=1；g(n)=1+g(n−g(g(n−1)))（n≥2）；g1..g40=1,2,2,3,3,4,4,4,5,5,5,6,6,6,6,7,7,7,7,8,8,8,8,9,9,9,9,9,10,10,10,10,10,11,11,11,11,11,12,12；g10=5、g20=8、g30=10、g50=13、g100=21、g150=27、g200=32、g250=36、g300=41；Σg(1..100)=1288→8；Σg(1..200)=3940→100；g(1..200) 去重 32（=g(200)）；首个 g≥20 的下标 91、首个 g≥30 的下标 178。
- 矩阵 JSON r514 + MD 批443；行数 129 不变；`miscompile_probes` 459→**460/460**；tests **2386**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~04:40）**：B25 success 30（R1–R27、R29、R31、R32）；in_progress 5（R28、R30、R33–R35，均 windows-latest 挂起；其余 3 job success）；failure 0；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 39/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B25-R40+）：批 444+；B25 40/40 后不停、自动开 B26 40 轮，之后每 40 轮自动续下一批。
| B25-R40 | 2026-12-30 | **GAP-25/GL-11j 批 444：图厄–摩尔斯序列 4 O 级（B25 收口轮）**：`b25-r40-thue-morse-opt-levels-2026-12-30.md`——9 形：8、32、50、67、86、17、16、38、171；矩阵 r515/批 444；`miscompile_probes` **461/461**；tests **2387**；evidence OK（131/2391/6/2385/2387）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~04:40）B25 success 30（R1–R27、R29、R31、R32）；in_progress 5（R28、R30、R33–R35，windows-latest 挂起）；failure 0；clean 0/40；B25 40/40 | miscompile 461/461；clippy 0；tests 2387；evidence 131/2391/6/2385/2387；borrow 179；矩阵 129；R-12 11/11 | **CI（~04:40）：B25 success 30（R1–R27、R29、R31、R32）；in_progress 5（R28、R30、R33–R35，windows-latest 挂起）；failure 0**；全量门未跑 | `b25-r40-thue-morse-opt-levels-2026-12-30.md`；`b25r40/`；终稿 `b25-final-2026-12-30.md` |

## B25-R40（2026-12-30，B25 第四十轮；GAP-25/GL-11j 批 444：图厄–摩尔斯序列 4 O 级（B25 收口轮））
- 报告 `b25-r40-thue-morse-opt-levels-2026-12-30.md`；探针 `b25r40/`（9 `.man` + README）；新 `miscompile_probes::b25_r40_thue_morse_opt_levels`（9 形：8/32/50/67/86/17/16/38/171；4 O 级，逐次 stderr 空）。
- 可用：t(n)=popcount(n) mod 2（0/1）：t(0..31)=01101001100101101001011001101001；t(2n)=t(n)、t(2n+1)=1−t(n)；前 16 项 1×8；前 64 项 1×32；前 100 项 1×50（0×50）、游程 67、11 对 17、00 对 16；前 128 项 1×64、游程 86、11 对 21、00 对 21；前 256 项 1×128、游程 171；第 20 个 1 在 0-based 下标 38（第 30 个 59、第 50 个 98）；Σ0..99 i·t(i)=2475→171；最长游程（0..255）=2。
- 矩阵 JSON r515 + MD 批444；行数 129 不变；`miscompile_probes` 460→**461/461**；tests **2387**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~04:40）**：B25 success 30（R1–R27、R29、R31、R32）；in_progress 5（R28、R30、R33–R35，均 windows-latest 挂起；其余 3 job success）；failure 0；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B25 40/40**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；b25-takeover 唯一 core writer（D462）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- **全量 checkpoint（R40）**：`cargo test -p lanc --test miscompile_probes`（默认并行）→ **461 passed / 0 failed**（1039.31s）；R10/R20/R30 未跑（旧主线；如实）；R40 为首个实跑全量 checkpoint。
- **checkpoint 首跑**：首跑（默认并行；1761s）451 passed / 10 failed：10 个失败全部为 `lanc-32256\a.out` permission denied（clang/lld-link 写失败；非断言/非错值）；根因＝%TEMP% 中 9 个 12-29 遗留孤儿 `a.out` 进程（含锁 lanc-32256 的 31092）+ 12,179 stale `lanc-*` 临时目录（P-804 根因；Lead D463 已记）；按精确 PID/Path/StartTime 终止 9 孤儿并清 12,179 stale 目录后重跑 → 以 461 passed / 0 failed 为准。
- 下一步（不停）：**B26 R1（批 445；矩阵 r516）** 起 40 轮；B26 40/40 后自动开 B27…；每 40 轮报 Lead 并继续。
- **B25 收口轮**：R40（批 444）为 B25 第 40 轮；B25 = 40/40（R1–R40；R36–R40 由 b25-takeover 接管）；终稿 `b25-final-2026-12-30.md`；R10/R20/R30 全量 checkpoint 未跑（旧主线，如实）；R40 全量 `miscompile_probes` checkpoint 见报告；不停，下一步自动开 B26 R1（批 445；矩阵 r516）。

## B25 收口（2026-12-30；B25 40/40；b25-takeover 接管 R36–R40）
- B25 = **40/40**（R1–R40；批 405–444；矩阵 r476–r515）；R36–R40 由 **b25-takeover** 接管（D462；外部主线 03:32 后失联）；终稿 `docs/l9.5/b25-final-2026-12-30.md`；R40 = 批 444 图厄–摩尔斯序列。
- 计数：tests 2347→**2387**（+40）；`miscompile_probes` 421→**461/461**（+40）；探针 160→**200 目录 / 1800 `.man`**（+40/+360）；矩阵 r475→**r515**；P-772→**P-812**；21 §1008→**§1048**；evidence 131/2391/6/2385/2387。
- 全量 checkpoint：R10/R20/R30 未跑（旧主线；如实）；**R40 全量 `miscompile_probes` 461 passed / 0 failed（1039.31s）**（见 R40 报告/21）。
- **clean 0/40**（锁旧全量门未跑）；不称 clean；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；无新 IR/P0；不发布/P0 不 waiver/L2；无付费。
- 下一步（不停）：**B26 R1（批 445；矩阵 r516）** 自动续；B26 40/40 后自动开 B27…；每 40/40 报 Lead ≤12 行并继续。

## B25 CI 回填（2026-12-30 ~05:50 查询；GitHub API；B25 R1–R40 共 40 run：52578123484–52620262547）
- **success 39**：R1–R39。
- **queued 1**：R40。
- 判读：未全绿 → **不称 clean**；全量门未跑（`ai-write.lock` 旧句柄被占，D407）→ **B25 clean 0/40**。
