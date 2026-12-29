# B25-R17（B25 第十七轮；GAP-25 / GL-11j 批 421）——**阶乘进制（factoradic：n=Σ d_i·i!，0≤d_i≤i；最高 k 使 k!≤n；逐位取 d=n/k! 余 n%=k!；位数/首位/位和/最大位）4 O 级**（9 形状）；`miscompile_probes` 438/438；tests 2364；**B25 17/40**——2026-12-30

> **状态（B25-R17，2026-12-30）**：**B25 第十七轮**（外部主线 AI 唯一 core writer，D459/D460；B24 40/40 收口 `17a52a76`/终稿 `b24-final-2026-12-30.md` 后不停自动开 B25）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 里程碑查询（~01:40）：B24 success 18；failure 2（R6/R7 windows 设置步，保留不 rerun）；in_progress 15；queued 5；B24 clean 0/40；B25 clean 0/17（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 421：阶乘进制）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b25r17/`（9 `.man` + README）；新测试 `miscompile_probes::b25_r17_factoradic_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_sum_10 | 3 | **3** |
  | T2_sum_23 | 6 | **6** |
  | T3_sum_100 | 6 | **6** |
  | T4_sum_463 | 9 | **9** |
  | T5_sum_1000 | 8 | **8** |
  | T6_sum_2024 | 12 | **12** |
  | T7_len_463 | 5 | **5** |
  | T8_top_463 | 3 | **3** |
  | T9_maxdigit_2024 | 4 | **4** |
- **可用**：fact(k) 阶乘；top_k(n)（k=1 起 while (k+1)!≤n k++）；fsum（逐位 d=rem/k!、rem%=k!）；ftop（n/top_k!）；fmax；表示：10=[1,2,0]、23=[3,2,1]、100=[4,0,2,0]、463=[3,4,1,0,1]、720=[1,0,0,0,0,0]、1000=[1,2,1,2,2,0]、2024=[2,4,4,1,1,0]、40320=[1,0×7]；Σ位=3/6/6/9/8/12；位数(463)=5；首位(463)=3；最大位(2024)=4。
- **注意**：仅所列 n≤40320；未测大 n/逆转换/排列 rank（Lehmer 码）；不证明唯一性；输入写死；exit code 低 8 位（≤12）。
- **矩阵**：JSON `summary.r492` + MD `批 421`；行数 129 不变；`miscompile_probes` 437→**438/438**；tests 2363→**2364**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~01:40 里程碑查询）/ 门 / 锁
- **CI 查询（~01:40）**：B24 success 18；**failure 2**（R6 run2711、R7 run2712；windows-latest LLVM/QEMU 设置步；非测试断言；**保留、不 rerun**）；in_progress 15；queued 5；B25 R1–R17 run 待生成/排队。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/17（B24 clean 0/40）；不称 clean**。
- **下一步**：B25-R18（批 422）起直至 40/40；B25 40/40 后不停、自动开 B26 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
