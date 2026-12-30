# B29-R39（B29 第三十九轮；GAP-25 / GL-11j 批 603）——**西尔维斯特数列（a(0)=2，a(n+1)=a(n)²−a(n)+1；模 256：n=0..8）4 O 级**（9 形状）；`miscompile_probes` 620/620；tests 2546；**B29 39/40**——2026-12-31

> **状态（B29-R39，2026-12-31）**：**B29 第三十九轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/39（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 603：西尔维斯特数列（模 256））
- 新探针 `docs/l9.5/p36-rust-diff-probes/b29r39/`（9 `.man` + README）；新测试 `miscompile_probes::b29_r39_sylvester_sequence_mod_256_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_0 | a(0)=2 | **2** |
  | T2_n_1 | a(1)=3 | **3** |
  | T3_n_2 | a(2)=7 | **7** |
  | T4_n_3 | a(3)=43 | **43** |
  | T5_n_4 | a(4)=1807→15 | **15** |
  | T6_n_5 | a(5)=211 | **211** |
  | T7_n_6 | a(6)=23 | **23** |
  | T8_n_7 | a(7)=251 | **251** |
  | T9_n_8 | a(8)=31 | **31** |
- **可用**：西尔维斯特数列（OEIS A000058）：2,3,7,43,1807,3263443,10650056950807,…；模 256：a0→2、a1→3、a2→7、a3→43、a4→1807→15、a5→211、a6→23、a7→251、a8→31、a9→163。
- **注意**：仅在模 256 下递推（精确项 a4=1807、a5=3263443 后超出 i64）；未测更大 n；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r674` + MD `批 603`；行数 129 不变；`miscompile_probes` 619→**620/620**；tests 2545→**2546**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B29 clean 0/39（B28 clean 0/40）；不称 clean**。
- **下一步**：B29-R40（批 604）起直至 40/40（R40 全量 `miscompile_probes` checkpoint）；B29 40/40 后不停、自动开 B30 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
