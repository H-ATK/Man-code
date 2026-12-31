# B32-R4（B32 四轮；GAP-25 / GL-11j 批 688）——**Perrin 序列模 256（P(n) mod256（P0=3,P1=0,P2=2,Pn=P(n−2)+P(n−3)；n=5/10/20/30/50/100/200/500/1000））4 O 级**（9 形状）；`miscompile_probes` 705/705；tests 2631；**B32 4/40**——2026-12-31

> **状态（B32-R4，2026-12-31）**：**B32 四轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/4（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 688：Perrin 序列模 256）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b32r4/`（9 `.man` + README）；新测试 `miscompile_probes::b32_r4_perrin_sequence_mod_256_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_5 | n=5 | **5** |
  | T2_n_10 | n=10 | **17** |
  | T3_n_20 | n=20 | **21** |
  | T4_n_30 | n=30 | **2** |
  | T5_n_50 | n=50 | **14** |
  | T6_n_100 | n=100 | **250** |
  | T7_n_200 | n=200 | **170** |
  | T8_n_500 | n=500 | **237** |
  | T9_n_1000 | n=1000 | **197** |
- **可用**：Perrin 序列模 256：n=5→5、n=10→17、n=20→21、n=30→2、n=50→14、n=100→250、n=200→170、n=500→237、n=1000→197 可用。
- **注意**：仅列值域内（i64 内）；未测更大输入；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r759` + MD `批 688`；行数 129 不变；`miscompile_probes` 704→**705/705**；tests 2630→**2631**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B32 clean 0/4（B28 clean 0/40）；不称 clean**。
- **下一步**：B32-R5（批 689）起直至 40/40；B32 40/40 后不停、自动开 B33 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
