# B28-R33（B28 第三十三轮；GAP-25 / GL-11j 批 557）——**四平方和表示数（r4(n)=8·Σ_{d|n,4∤d} d（Jacobi）：r4(1/2/3/4/5/6/7/10/100)）4 O 级**（9 形状）；`miscompile_probes` 574/574；tests 2500；**B28 33/40**——2026-12-30

> **状态（B28-R33，2026-12-30）**：**B28 第三十三轮**（**外部主线 AI 唯一 core writer（D470）；`b25-takeover` 暂停、不再推主线（不双写）**；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B27 40/40 后不停、自动开 B28 40 轮；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；CI 查询（~19:05）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；clean 0/33（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 557：四平方和表示数 r4(n)）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b28r33/`（9 `.man` + README）；新测试 `miscompile_probes::b28_r33_four_squares_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_r4_1 | r4(1)=8 | **8** |
  | T2_r4_2 | r4(2)=24 | **24** |
  | T3_r4_3 | r4(3)=32 | **32** |
  | T4_r4_4 | r4(4)=24 | **24** |
  | T5_r4_5 | r4(5)=48 | **48** |
  | T6_r4_6 | r4(6)=96 | **96** |
  | T7_r4_7 | r4(7)=64 | **64** |
  | T8_r4_10 | r4(10)=144 | **144** |
  | T9_r4_100 | r4(100)=744→232 | **232** |
- **可用**：四平方和表示数 r4(n)=#{(a,b,c,d)∈Z⁴：a²+b²+c²+d²=n}（Jacobi 公式 8·Σ_{d|n,4∤d}d）：r4(1)=8、2→24、3→32、4→24、5→48、6→96、7→64、10→144、100→744→232；非零（四方定理）。
- **注意**：仅所列 n 的 Jacobi 公式整除求和（至 100）；不证明公式/未穷举验证；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r628` + MD `批 557`；行数 129 不变；`miscompile_probes` 573→**574/574**；tests 2499→**2500**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~19:05 查询）/ 门 / 锁
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B28 clean 0/33（B24 clean 0/40）；不称 clean**。
- **下一步**：B28-R34（批 558）起直至 40/40；B28 40/40 后不停、自动开 B29 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
