# B26-R30（B26 第三十轮；GAP-25 / GL-11j 批 474）——**NSW 数（Newman–Shanks–Williams：S0=S1=1；S(n)=2S(n−1)+S(n−2)；项 mod 256、前缀和、奇数计数）4 O 级**（9 形状）；`miscompile_probes` 491/491；tests 2417；**B26 30/40**——2026-12-30

> **状态（B26-R30，2026-12-30）**：**B26 第三十轮**（**b25-takeover 唯一 core writer，D462**；外部主线 03:32 后失联 >58 分钟，自 R36/批 440 起接管；旧主线不得再写）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B24 40/40 收口 `17a52a76`（终稿 `b24-final-2026-12-30.md`）；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~04:40）：B25 success 30（R1–R27、R29、R31、R32）；in_progress 5（R28、R30、R33–R35，windows-latest 挂起）；failure 0；B25 clean 0/30（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 474：NSW 数（纽曼–尚克斯–威廉姆斯））
- 新探针 `docs/l9.5/p36-rust-diff-probes/b26r30/`（9 `.man` + README）；新测试 `miscompile_probes::b26_r30_nsw_numbers_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_S5 | S(5)=41 | **41** |
  | T2_S8_mod | S(8)=577 mod 256 | **65** |
  | T3_S10_mod | S(10)=3363 mod 256 | **35** |
  | T4_S12_mod | S(12)=19601 mod 256 | **145** |
  | T5_S15_mod | S(15)=275807 mod 256 | **95** |
  | T6_S18_mod | S(18)=3880899 mod 256 | **195** |
  | T7_S20_mod | S(20)=22619537 mod 256 | **145** |
  | T8_sum_0_10 | ΣS(0..10) mod 256 | **109** |
  | T9_odd_0_15 | S(0..15) 中奇数个数 | **16** |
- **可用**：S0=S1=1；S(n)=2S(n−1)+S(n−2)；S0..S15=1,1,3,7,17,41,99,239,577,1393,3363,8119,19601,47321,114243,275807；S5=41、S8=577→65、S10=3363→35、S12=19601→145、S15=275807→95、S18=3880899→195、S20=22619537→145、S25→209；ΣS0..10=5741→109、ΣS0..15→48；S(0..15) 全为奇数（16 个）；S(n) 与 Pell–Lucas 相关。
- **注意**：仅 n≤25 的项/和/奇偶；未验证 NSW 的恒等式（S(n)=(P(n)+P(n+1))/2 等）；不证明任何分布；输入写死；exit code 低 8 位（≤255）。
- **矩阵**：JSON `summary.r545` + MD `批 474`；行数 129 不变；`miscompile_probes` 490→**491/491**；tests 2416→**2417**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~04:40 查询）/ 门 / 锁
- **CI 查询（~06:46）**：B25 success 40（R1–R40 全绿）；B26 success 6（R1–R3、R5–R7）；in_progress 14（R4、R8–R20；windows-latest 多挂起）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/30（B24 clean 0/40）；不称 clean**。
- **下一步**：B26-R31（批 475）起直至 40/40；B26 40/40 后不停、自动开 B27 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。

## 3. 全量 checkpoint（R30）
- `cargo test -p lanc --test miscompile_probes`（默认并行）→ **491 passed / 0 failed**（1096.21s）；R30 树（含 b26r1–b26r30 新测）；逐次 stderr 空。
- **clean 仍 0/30**（全量门未跑）→ 不称 clean。
