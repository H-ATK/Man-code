# B30-R1（B30 第一轮；GAP-25 / GL-11j 批 605）——**素数阶乘（primorial：≤p 的素数之积）模 256（p=2/3/5/7/11/13/19/31/47）4 O 级**（9 形状）；`miscompile_probes` 622/622；tests 2548；**B30 1/40**——2026-12-31

> **状态（B30-R1，2026-12-31）**：**B30 第一轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/1（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 605：素数阶乘（primorial））
- 新探针 `docs/l9.5/p36-rust-diff-probes/b30r1/`（9 `.man` + README）；新测试 `miscompile_probes::b30_r1_primorial_mod_256_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_p_2 | 2#→2 | **2** |
  | T2_p_3 | 3#→6 | **6** |
  | T3_p_5 | 5#→30 | **30** |
  | T4_p_7 | 7#→210 | **210** |
  | T5_p_11 | 11#→2310→6 | **6** |
  | T6_p_13 | 13#→30030→78 | **78** |
  | T7_p_19 | 19#→9699690→106 | **106** |
  | T8_p_31 | 31#→200560490130→146 | **146** |
  | T9_p_47 | 47#→614889782588491410→146 | **146** |
- **可用**：素数阶乘（≤p 的素数之积）模 256：2#=2、3#=6、5#=30、7#=210、11#=2310→6、13#=30030→78、19#=9699690→106、31#=200560490130→146、47#=614889782588491410→146。
- **注意**：仅 p≤47（47#≈6.15e17 于 i64 内；53# 超 i64；未测更大 p）；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r676` + MD `批 605`；行数 129 不变；`miscompile_probes` 621→**622/622**；tests 2547→**2548**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B30 clean 0/1（B28 clean 0/40）；不称 clean**。
- **下一步**：B30-R2（批 606）起直至 40/40；B30 40/40 后不停、自动开 B31 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
