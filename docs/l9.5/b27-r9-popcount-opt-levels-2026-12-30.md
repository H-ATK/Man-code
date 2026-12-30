# B27-R9（B27 第九轮；GAP-25 / GL-11j 批 493）——**二进制 popcount（逐位统计：Σpc 0..100/1000/10000、max≤1000、pc=1 个数、pc(255/1023/4095)、pc(0)）4 O 级**（9 形状）；`miscompile_probes` 510/510；tests 2436；**B27 9/40**——2026-12-30

> **状态（B27-R9，2026-12-30）**：**B27 第九轮**（**b25-takeover 唯一 core writer，D462**；外部主线 03:32 后失联 >58 分钟，自 R36/批 440 起接管；旧主线不得再写）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B24 40/40 收口 `17a52a76`（终稿 `b24-final-2026-12-30.md`）；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~04:40）：B25 success 30（R1–R27、R29、R31、R32）；in_progress 5（R28、R30、R33–R35，windows-latest 挂起）；failure 0；B25 clean 0/9（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 493：二进制 1 个数（popcount））
- 新探针 `docs/l9.5/p36-rust-diff-probes/b27r9/`（9 `.man` + README）；新测试 `miscompile_probes::b27_r9_popcount_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_sum_100 | Σ pc(0..100) mod 256 | **63** |
  | T2_sum_1000 | Σ pc(0..1000) mod 256 | **74** |
  | T3_sum_10000 | Σ pc(0..10000) mod 256 | **101** |
  | T4_max_1000 | max pc, n≤1000 | **9** |
  | T5_cnt_pc1_1000 | pc(n)=1 的 n≤1000 个数 | **10** |
  | T6_pc_255 | pc(255)=8 | **8** |
  | T7_pc_1023 | pc(1023)=10 | **10** |
  | T8_pc_4095 | pc(4095)=12 | **12** |
  | T9_pc_0 | pc(0)=0 | **0** |
- **可用**：Σ popcount(0..100)=319→63、0..1000→74、0..10000→101（mod256）；max pc≤1000=9（511,767,895,959,991…）；pc(i)=1 的 i≤1000 共 10 个（1,2,4,…,512）；pc(255)=8、pc(1023)=10、pc(4095)=12、pc(0)=0。
- **注意**：仅 n≤10000 的逐位统计；不验证 popcount 的递推/二分结论；输入写死；exit code 低 8 位（≤255）。
- **矩阵**：JSON `summary.r564` + MD `批 493`；行数 129 不变；`miscompile_probes` 509→**510/510**；tests 2435→**2436**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~04:40 查询）/ 门 / 锁
- **CI 查询（~08:06）**：B25 success 40（R1–R40 全绿）；B26 success 29（R1–R29）；in_progress 11（R30–R40；windows-latest 多挂起）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/9（B24 clean 0/40）；不称 clean**。
- **下一步**：B27-R10（批 494）起直至 40/40；B27 40/40 后不停、自动开 B28 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
