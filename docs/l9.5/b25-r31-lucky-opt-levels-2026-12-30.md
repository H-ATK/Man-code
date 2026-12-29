# B25-R31（B25 第三十一轮；GAP-25 / GL-11j 批 435）——**幸运数（lucky numbers sieve：奇数表 1..1999；第 i 个存留数 step=a[i] 删每 step 个；筛后计数/第 k 个/求和）4 O 级**（9 形状）；`miscompile_probes` 452/452；tests 2378；**B25 31/40**——2026-12-30

> **状态（B25-R31，2026-12-30）**：**B25 第三十一轮**（外部主线 AI 唯一 core writer，D459/D460；B24 40/40 收口 `17a52a76`/终稿 `b24-final-2026-12-30.md` 后不停自动开 B25）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 里程碑查询（~01:40）：B24 success 18；failure 2（R6/R7 windows 设置步，保留不 rerun）；in_progress 15；queued 5；B24 clean 0/40；B25 clean 0/31（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 435：幸运数筛）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b25r31/`（9 `.man` + README）；新测试 `miscompile_probes::b25_r31_lucky_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位；261 mod 256=5、613 mod 256=101、19249 mod 256=49）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_count_le_10 | 4 | **4** |
  | T2_count_le_50 | 13 | **13** |
  | T3_count_le_100 | 23 | **23** |
  | T4_count_le_500 | 85 | **85** |
  | T5_count_le_1000 | 153 | **153** |
  | T6_kth_50_mod256 | 5 | **5** |
  | T7_kth_100_mod256 | 101 | **101** |
  | T8_sum_le_500_mod256 | 49 | **49** |
  | T9_kth_20 | 79 | **79** |
- **可用**：a[1001]/b[1001]；初始化 a[i]=2i+1（i<1000）；idx=1；while idx<len：step=a[idx]；若 step≤len：按 (j+1)%step≠0 过滤到 b、拷回、len=nl、idx++；否则 idx=len 终止；筛后 a[0..len] 为 ≤1999 的幸运数：1,3,7,9,13,15,21,25,31,33,37,43,49,51,63,67,69,73,75,79,87,93,99,105,111,115,127,129,133,135…；计数 ≤10=4、≤50=13、≤100=23、≤500=85、≤1000=153；kth 20=79、50=261→5、100=613→101；Σ≤500=19249→49。
- **注意**：仅 ≤1999 奇数表 / 筛规则；未测大 N/幸运素数/与素数关系；不证明性质；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r506` + MD `批 435`；行数 129 不变；`miscompile_probes` 451→**452/452**；tests 2377→**2378**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~01:40 里程碑查询）/ 门 / 锁
- **CI 查询（~01:40）**：B24 success 18；**failure 2**（R6 run2711、R7 run2712；windows-latest LLVM/QEMU 设置步；非测试断言；**保留、不 rerun**）；in_progress 15；queued 5；B25 R1–R31 run 待生成/排队。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/31（B24 clean 0/40）；不称 clean**。
- **下一步**：B25-R32（批 436）起直至 40/40；B25 40/40 后不停、自动开 B26 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
