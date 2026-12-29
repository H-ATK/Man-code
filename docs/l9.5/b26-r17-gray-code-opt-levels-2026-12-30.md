# B26-R17（B26 第十七轮；GAP-25 / GL-11j 批 461）——**格雷码（Gray：g(n)=n^(n>>1)；逆变换、popcount、值与和）4 O 级**（9 形状）；`miscompile_probes` 478/478；tests 2404；**B26 17/40**——2026-12-30

> **状态（B26-R17，2026-12-30）**：**B26 第十七轮**（**b25-takeover 唯一 core writer，D462**；外部主线 03:32 后失联 >58 分钟，自 R36/批 440 起接管；旧主线不得再写）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B24 40/40 收口 `17a52a76`（终稿 `b24-final-2026-12-30.md`）；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~04:40）：B25 success 30（R1–R27、R29、R31、R32）；in_progress 5（R28、R30、R33–R35，windows-latest 挂起）；failure 0；B25 clean 0/17（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 461：格雷码）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b26r17/`（9 `.man` + README）；新测试 `miscompile_probes::b26_r17_gray_code_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_g5 | g(5)=7 | **7** |
  | T2_g10 | g(10)=15 | **15** |
  | T3_g20 | g(20)=30 | **30** |
  | T4_g50 | g(50)=43 | **43** |
  | T5_g100 | g(100)=86 | **86** |
  | T6_g255 | g(255)=128 | **128** |
  | T7_igray_86 | igray(86)=100 | **100** |
  | T8_popc_g100 | popcount(g(100)) | **4** |
  | T9_sum_g_0_15 | Σg(0..15) mod 256 | **120** |
- **可用**：g(n)=n^(n>>1)：g(0..15)=0,1,3,2,6,7,5,4,12,13,15,14,10,11,9,8；g5=7、g10=15、g20=30、g50=43、g100=86、g255=128；igray(86)=100；popcount(g(100))=4；Σg(0..15)=120；Σg(0..31)=240、Σg(0..63)=224；g(0..15) 中奇数 8 个；相邻 g(i) 与 g(i+1) 恰 1 位不同（0..15 全成立）。
- **注意**：仅 n≤255 与 0..15 的相邻位差；未验证 Gray 码的 Hamiltonian 性质/汉明距离定理；不证明任何分布；输入写死；exit code 低 8 位（≤255）。
- **矩阵**：JSON `summary.r532` + MD `批 461`；行数 129 不变；`miscompile_probes` 477→**478/478**；tests 2403→**2404**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~04:40 查询）/ 门 / 锁
- **CI 查询（~06:02）**：B25 success 39（R1–R39）；R40 in_progress（windows-latest 1 job 挂起；其余 3 job success）；B26 R1–R9 in_progress（ubuntu 2 job success；linux-full 与 windows-latest 未完成）；R10 queued；failure 0；未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/17（B24 clean 0/40）；不称 clean**。
- **下一步**：B26-R18（批 462）起直至 40/40；B26 40/40 后不停、自动开 B27 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
