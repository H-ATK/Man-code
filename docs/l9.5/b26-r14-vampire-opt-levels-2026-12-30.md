# B26-R14（B26 第十四轮；GAP-25 / GL-11j 批 458）——**吸血鬼数（4 位：v=a×b，a/b 各 2 位，digit 多重集相同；计数、和、极值、顺序、因子和）4 O 级**（9 形状）；`miscompile_probes` 475/475；tests 2401；**B26 14/40**——2026-12-30

> **状态（B26-R14，2026-12-30）**：**B26 第十四轮**（**b25-takeover 唯一 core writer，D462**；外部主线 03:32 后失联 >58 分钟，自 R36/批 440 起接管；旧主线不得再写）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B24 40/40 收口 `17a52a76`（终稿 `b24-final-2026-12-30.md`）；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~04:40）：B25 success 30（R1–R27、R29、R31、R32）；in_progress 5（R28、R30、R33–R35，windows-latest 挂起）；failure 0；B25 clean 0/14（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 458：吸血鬼数（4 位））
- 新探针 `docs/l9.5/p36-rust-diff-probes/b26r14/`（9 `.man` + README）；新测试 `miscompile_probes::b26_r14_vampire_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_count | 4 位吸血鬼数个数 | **7** |
  | T2_sum_mod | 和 mod 256 | **130** |
  | T3_min_mod | 最小者 mod 256（1260） | **236** |
  | T4_max_mod | 最大者 mod 256（6880） | **224** |
  | T5_nth4_mod | 第 4 个 mod 256（1530） | **250** |
  | T6_nth5_mod | 第 5 个 mod 256（1827） | **35** |
  | T7_nth6_mod | 第 6 个 mod 256（2187） | **139** |
  | T8_sum_a_mod | Σ 较小因子 a mod 256 | **229** |
  | T9_sum_b_mod | Σ 较大因子 b mod 256 | **243** |
- **可用**：4 位吸血鬼数=1260=21×60、1395=15×93、1435=35×41、1530=30×51、1827=21×87、2187=27×81、6880=80×86；共 7 个；和=16514→130；min 1260→236、max 6880→224；第 4/5/6 个=1530→250、1827→35、2187→139；Σa=21+15+35+30+21+27+80=229；Σb=60+93+41+51+87+81+86=499→243；两因子可交换、不以 00 结尾；fangs 均 2 位。
- **注意**：仅 4 位（1000..9999）与 fangs 2 位；未测 6/8 位吸血鬼数或伪吸血鬼；不证明任何分布；输入写死；exit code 低 8 位（≤255）。
- **矩阵**：JSON `summary.r529` + MD `批 458`；行数 129 不变；`miscompile_probes` 474→**475/475**；tests 2400→**2401**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~04:40 查询）/ 门 / 锁
- **CI 查询（~06:02）**：B25 success 39（R1–R39）；R40 in_progress（windows-latest 1 job 挂起；其余 3 job success）；B26 R1–R9 in_progress（ubuntu 2 job success；linux-full 与 windows-latest 未完成）；R10 queued；failure 0；未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/14（B24 clean 0/40）；不称 clean**。
- **下一步**：B26-R15（批 459）起直至 40/40；B26 40/40 后不停、自动开 B27 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
