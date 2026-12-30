# B27-R8（B27 第八轮；GAP-25 / GL-11j 批 492）——**邪恶数/可恶数（二进制 popcount 奇偶：≤100/1000 计数、和 mod 256、popcount(7)）4 O 级**（9 形状）；`miscompile_probes` 509/509；tests 2435；**B27 8/40**——2026-12-30

> **状态（B27-R8，2026-12-30）**：**B27 第八轮**（**b25-takeover 唯一 core writer，D462**；外部主线 03:32 后失联 >58 分钟，自 R36/批 440 起接管；旧主线不得再写）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B24 40/40 收口 `17a52a76`（终稿 `b24-final-2026-12-30.md`）；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~04:40）：B25 success 30（R1–R27、R29、R31、R32）；in_progress 5（R28、R30、R33–R35，windows-latest 挂起）；failure 0；B25 clean 0/8（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 492：邪恶数/可恶数（二进制 1 个数奇偶））
- 新探针 `docs/l9.5/p36-rust-diff-probes/b27r8/`（9 `.man` + README）；新测试 `miscompile_probes::b27_r8_evil_odious_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_evil_100 | 0..100 中 evil 个数 | **50** |
  | T2_odious_100 | 0..100 中 odious 个数 | **51** |
  | T3_evil_1000 | 0..1000 中 evil 个数 501→245 mod256 | **245** |
  | T4_odious_1000 | 0..1000 中 odious 个数 500→244 mod256 | **244** |
  | T5_evil_sum_100 | 0..100 evil 和 mod 256 | **171** |
  | T6_odious_sum_100 | 0..100 odious 和 mod 256 | **15** |
  | T7_evil_sum_1000 | 0..1000 evil 和 mod 256 | **126** |
  | T8_odious_sum_1000 | 0..1000 odious 和 mod 256 | **150** |
  | T9_pc_7 | popcount(7)%2=1（odious） | **1** |
- **可用**：evil=popcount 偶、odious=popcount 奇（含 0）：0..100 中 evil 50 个、odious 51 个；0..1000 中 501/500；evil 和≤100=171、odious 和=15；≤1000：126 / 150（mod256）；7=111₂ popcount 3 → odious（1）。
- **注意**：仅 n≤1000 的 popcount 奇偶计数；不验证 Thue–Morse 结构/递推；输入写死；exit code 低 8 位（≤255）。
- **矩阵**：JSON `summary.r563` + MD `批 492`；行数 129 不变；`miscompile_probes` 508→**509/509**；tests 2434→**2435**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~04:40 查询）/ 门 / 锁
- **CI 查询（~08:06）**：B25 success 40（R1–R40 全绿）；B26 success 29（R1–R29）；in_progress 11（R30–R40；windows-latest 多挂起）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/8（B24 clean 0/40）；不称 clean**。
- **下一步**：B27-R9（批 493）起直至 40/40；B27 40/40 后不停、自动开 B28 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
