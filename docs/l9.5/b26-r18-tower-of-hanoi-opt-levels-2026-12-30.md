# B26-R18（B26 第十八轮；GAP-25 / GL-11j 批 462）——**汉诺塔（3 柱；T(n)=2^n−1；递归移动序列校验和 mod 256）4 O 级**（9 形状）；`miscompile_probes` 479/479；tests 2405；**B26 18/40**——2026-12-30

> **状态（B26-R18，2026-12-30）**：**B26 第十八轮**（**b25-takeover 唯一 core writer，D462**；外部主线 03:32 后失联 >58 分钟，自 R36/批 440 起接管；旧主线不得再写）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B24 40/40 收口 `17a52a76`（终稿 `b24-final-2026-12-30.md`）；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~04:40）：B25 success 30（R1–R27、R29、R31、R32）；in_progress 5（R28、R30、R33–R35，windows-latest 挂起）；failure 0；B25 clean 0/18（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 462：汉诺塔）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b26r18/`（9 `.man` + README）；新测试 `miscompile_probes::b26_r18_tower_of_hanoi_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_T4 | T(4)=15 | **15** |
  | T2_T5 | T(5)=31 | **31** |
  | T3_T6 | T(6)=63 | **63** |
  | T4_T7 | T(7)=127 | **127** |
  | T5_T8 | T(8)=255 | **255** |
  | T6_hsum5 | n=5 校验和 mod 256（634） | **122** |
  | T7_hsum6 | n=6 校验和 mod 256（1329） | **49** |
  | T8_hsum7 | n=7 校验和 mod 256（2727） | **167** |
  | T9_hsum8 | n=8 校验和 mod 256（5534） | **158** |
- **可用**：T(n)=2^n−1：T4=15、T5=31、T6=63、T7=127、T8=255；标准递归（A→C→B 次序）移动序列校验和 Σ(disk·10+to_peg)：n=3→125、n=4→292→36、n=5→634→122、n=6→1329→49、n=7→2727→167、n=8→5534→158；n=1..8 的 T 已含；盘 k（1=最小）移动 2^(n−k) 次；n=6 到 2 号柱 24 次、到 3 号柱 21 次、到 1 号柱 18 次。
- **注意**：仅 3 柱、n≤8；未验证 Frame–Stewart（4 柱）或最优性证明；不证明任何分布；输入写死；exit code 低 8 位（≤255）。
- **矩阵**：JSON `summary.r533` + MD `批 462`；行数 129 不变；`miscompile_probes` 478→**479/479**；tests 2404→**2405**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~04:40 查询）/ 门 / 锁
- **CI 查询（~06:02）**：B25 success 39（R1–R39）；R40 in_progress（windows-latest 1 job 挂起；其余 3 job success）；B26 R1–R9 in_progress（ubuntu 2 job success；linux-full 与 windows-latest 未完成）；R10 queued；failure 0；未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/18（B24 clean 0/40）；不称 clean**。
- **下一步**：B26-R19（批 463）起直至 40/40；B26 40/40 后不停、自动开 B27 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
