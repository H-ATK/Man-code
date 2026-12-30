# B27-R2（B27 第二轮；GAP-25 / GL-11j 批 486）——**有序贝尔数（Fubini：a(n)=Σ C(n,k)a(n−k)，Pascal 行 mod 256；a3/a5/a7/a10/a20/a25/a30、和 0..10/0..20）4 O 级**（9 形状）；`miscompile_probes` 503/503；tests 2429；**B27 2/40**——2026-12-30

> **状态（B27-R2，2026-12-30）**：**B27 第二轮**（**b25-takeover 唯一 core writer，D462**；外部主线 03:32 后失联 >58 分钟，自 R36/批 440 起接管；旧主线不得再写）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B24 40/40 收口 `17a52a76`（终稿 `b24-final-2026-12-30.md`）；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~04:40）：B25 success 30（R1–R27、R29、R31、R32）；in_progress 5（R28、R30、R33–R35，windows-latest 挂起）；failure 0；B25 clean 0/2（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 486：有序贝尔数（Fubini））
- 新探针 `docs/l9.5/p36-rust-diff-probes/b27r2/`（9 `.man` + README）；新测试 `miscompile_probes::b27_r2_fubini_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_F3 | a(3) mod 256 | **13** |
  | T2_F5 | a(5) mod 256 | **29** |
  | T3_F7 | a(7) mod 256 | **189** |
  | T4_F10 | a(10) mod 256 | **139** |
  | T5_F20 | a(20) mod 256 | **107** |
  | T6_F25 | a(25) mod 256 | **157** |
  | T7_F30 | a(30) mod 256 | **75** |
  | T8_sum_0_10 | Σ a(0..10) mod 256 | **213** |
  | T9_sum_0_20 | Σ a(0..20) mod 256 | **93** |
- **可用**：a(n)=有序集合划分数（Fubini）：a0..a10=1,1,3,13,75,541,4683,47293,545835,7087261,102247563；mod 256：a3=13、a5=29、a7=189、a10=139、a20=107、a25=157、a30=75；Σa0..10=213、Σa0..20=93。
- **注意**：仅 n≤30 的 mod 256 DP（Pascal 行 + 卷积）；不验证闭式 Σ k!S(n,k)；输入写死；exit code 低 8 位（≤255）。
- **矩阵**：JSON `summary.r557` + MD `批 486`；行数 129 不变；`miscompile_probes` 502→**503/503**；tests 2428→**2429**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~04:40 查询）/ 门 / 锁
- **CI 查询（~08:06）**：B25 success 40（R1–R40 全绿）；B26 success 29（R1–R29）；in_progress 11（R30–R40；windows-latest 多挂起）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/2（B24 clean 0/40）；不称 clean**。
- **下一步**：B27-R3（批 487）起直至 40/40；B27 40/40 后不停、自动开 B28 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
