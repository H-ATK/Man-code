# B25-R8（B25 第八轮；GAP-25 / GL-11j 批 412）——**多边形数（三角 n(n+1)/2、五角 n(3n−1)/2、六角 n(2n−1)；逐 n 递增判定；≤100 计数/求和）4 O 级**（9 形状）；`miscompile_probes` 429/429；tests 2355；**B25 8/40**——2026-12-30

> **状态（B25-R8，2026-12-30）**：**B25 第八轮**（外部主线 AI 唯一 core writer，D459/D460；B24 40/40 收口 `17a52a76`/终稿 `b24-final-2026-12-30.md` 后不停自动开 B25）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 里程碑查询（~01:40）：B24 success 18；failure 2（R6/R7 windows 设置步，保留不 rerun）；in_progress 15；queued 5；B24 clean 0/40；B25 clean 0/8（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 412：多边形数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b25r8/`（9 `.man` + README）；新测试 `miscompile_probes::b25_r8_polygonal_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_is_tri_10 | 1 | **1** |
  | T2_is_tri_12 | 0 | **0** |
  | T3_is_pent_22 | 1 | **1** |
  | T4_is_pent_25 | 0 | **0** |
  | T5_is_hex_28 | 1 | **1** |
  | T6_is_hex_27 | 0 | **0** |
  | T7_count_pent_100 | 8 | **8** |
  | T8_sum_pent_100_mod256 | 32 | **32** |
  | T9_count_hex_100 | 7 | **7** |
- **可用**：tri(n)=n(n+1)/2；pent(n)=n(3n−1)/2；hexa(n)=n(2n−1)；is_* 从 n=1 递增到 ≥x 判定相等；≤100 计数/求和：五角 {1,5,12,22,35,51,70,92} 共 8、和 288→32；六角 {1,6,15,28,45,66,91} 共 7。
- **注意**：仅 x≤100 的判定与计数；未测大数/其他多边形/公式反解；输入写死；exit code 低 8 位（≤32）。
- **矩阵**：JSON `summary.r483` + MD `批 412`；行数 129 不变；`miscompile_probes` 428→**429/429**；tests 2354→**2355**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~01:40 里程碑查询）/ 门 / 锁
- **CI 查询（~01:40）**：B24 success 18；**failure 2**（R6 run2711、R7 run2712；windows-latest LLVM/QEMU 设置步；非测试断言；**保留、不 rerun**）；in_progress 15；queued 5；B25 R1–R8 run 待生成/排队。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/8（B24 clean 0/40）；不称 clean**。
- **下一步**：B25-R9（批 413）起直至 40/40；B25 40/40 后不停、自动开 B26 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
