# B25-R9（B25 第九轮；GAP-25 / GL-11j 批 413）——**莫比乌斯函数与 Mertens 函数（μ(n)：试除分解，含平方因子→0；否则按不同素因子个数奇偶 ±1；μ 编码 −1→2；M(n)=Σμ(k) mod 256）4 O 级**（9 形状）；`miscompile_probes` 430/430；tests 2356；**B25 9/40**——2026-12-30

> **状态（B25-R9，2026-12-30）**：**B25 第九轮**（外部主线 AI 唯一 core writer，D459/D460；B24 40/40 收口 `17a52a76`/终稿 `b24-final-2026-12-30.md` 后不停自动开 B25）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 里程碑查询（~01:40）：B24 success 18；failure 2（R6/R7 windows 设置步，保留不 rerun）；in_progress 15；queued 5；B24 clean 0/40；B25 clean 0/9（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 413：莫比乌斯/Mertens 函数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b25r9/`（9 `.man` + README）；新测试 `miscompile_probes::b25_r9_mobius_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位；μ −1 编码 2）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_mu1_enc | 1 | **1** |
  | T2_mu2_enc | −1→2 | **2** |
  | T3_mu6_enc | 1 | **1** |
  | T4_mu12_enc | 0 | **0** |
  | T5_mu30_enc | −1→2 | **2** |
  | T6_mu42_enc | −1→2 | **2** |
  | T7_M10_mod256 | −1→255 | **255** |
  | T8_M100_mod256 | 1 | **1** |
  | T9_count_mu0_100 | 39 | **39** |
- **可用**：`mobius(n)`：n==1→1；m=n、cnt=0、d=2..√m：m%d==0 → m/=d；若 m%d==0 再成立 → 0；cnt++；循环后 m>1 → cnt++；cnt 奇 → −1 否则 1；`mu_enc` −1→2；M 累加 1..100：M(10)=−1→255、M(100)=1→1；1..100 中 μ=0 计 39。
- **注意**：仅 n≤100；−1 编码 2（μ）/ 255（M mod 256）；未测更大 n/筛法/莫比乌斯反演；不证明公式；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r484` + MD `批 413`；行数 129 不变；`miscompile_probes` 429→**430/430**；tests 2355→**2356**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~01:40 里程碑查询）/ 门 / 锁
- **CI 查询（~01:40）**：B24 success 18；**failure 2**（R6 run2711、R7 run2712；windows-latest LLVM/QEMU 设置步；非测试断言；**保留、不 rerun**）；in_progress 15；queued 5；B25 R1–R9 run 待生成/排队。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/9（B24 clean 0/40）；不称 clean**。
- **下一步**：B25-R10（批 414）起直至 40/40；B25 40/40 后不停、自动开 B26 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
