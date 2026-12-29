# B25-R40（B25 第四十轮；GAP-25 / GL-11j 批 444）——**图厄–摩尔斯序列（Thue–Morse：t(n)=popcount(n) mod 2；计数、游程、相邻对、位置、加权和 mod 256）4 O 级**（9 形状）；`miscompile_probes` 461/461；tests 2387；**B25 40/40**——2026-12-30

> **状态（B25-R40，2026-12-30）**：**B25 第四十轮**（**b25-takeover 唯一 core writer，D462**；外部主线 03:32 后失联 >58 分钟，自 R36/批 440 起接管；旧主线不得再写）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B24 40/40 收口 `17a52a76`（终稿 `b24-final-2026-12-30.md`）；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~04:40）：B25 success 30（R1–R27、R29、R31、R32）；in_progress 5（R28、R30、R33–R35，windows-latest 挂起）；failure 0；B25 clean 0/40（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 444：图厄–摩尔斯序列）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b25r40/`（9 `.man` + README）；新测试 `miscompile_probes::b25_r40_thue_morse_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_ones_16 | 前 16 项 1 计数 | **8** |
  | T2_ones_64 | 前 64 项 1 计数 | **32** |
  | T3_ones_100 | 前 100 项 1 计数 | **50** |
  | T4_runs_100 | 前 100 项游程数 | **67** |
  | T5_runs_128 | 前 128 项游程数 | **86** |
  | T6_pairs11_100 | 前 100 项相邻 11 对数 | **17** |
  | T7_pairs00_100 | 前 100 项相邻 00 对数 | **16** |
  | T8_pos_20th_one | 第 20 个 1 的 0-based 下标 | **38** |
  | T9_weighted_100 | Σ_{i=0..99} i·t(i) mod 256 | **171** |
- **可用**：t(n)=popcount(n) mod 2（0/1）：t(0..31)=01101001100101101001011001101001；t(2n)=t(n)、t(2n+1)=1−t(n)；前 16 项 1×8；前 64 项 1×32；前 100 项 1×50（0×50）、游程 67、11 对 17、00 对 16；前 128 项 1×64、游程 86、11 对 21、00 对 21；前 256 项 1×128、游程 171；第 20 个 1 在 0-based 下标 38（第 30 个 59、第 50 个 98）；Σ0..99 i·t(i)=2475→171；最长游程（0..255）=2。
- **注意**：仅前 ≤256 项与计数/游程/相邻对/位置/加权和；未验证 Thue–Morse 的立方自由/无重叠等组合性质；不证明任何分布；输入写死；exit code 低 8 位（≤255）。
- **矩阵**：JSON `summary.r515` + MD `批 444`；行数 129 不变；`miscompile_probes` 460→**461/461**；tests 2386→**2387**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~04:40 查询）/ 门 / 锁
- **CI 查询（~04:40）**：B25 success 30（R1–R27、R29、R31、R32）；in_progress 5（R28、R30、R33–R35，均 windows-latest 挂起；其余 3 job success）；failure 0；未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/40（B24 clean 0/40）；不称 clean**。
- **下一步**：**B26 R1（批 445；矩阵 r516）** 起 40 轮；B26 40/40 后不停自动开 B27…；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。

## 3. R40 全量 checkpoint
- `cargo test -p lanc --test miscompile_probes`（默认并行）→ **461 passed / 0 failed**（1039.31s）；R40 树（含 b25r36–b25r40 新测）；逐次 stderr 空。
- 首跑（默认并行；1761s）451 passed / 10 failed：10 个失败全部为 `lanc-32256\a.out` permission denied（clang/lld-link 写失败；非断言/非错值）；根因＝%TEMP% 中 9 个 12-29 遗留孤儿 `a.out` 进程（含锁 lanc-32256 的 31092）+ 12,179 stale `lanc-*` 临时目录（P-804 根因；Lead D463 已记）；按精确 PID/Path/StartTime 终止 9 孤儿并清 12,179 stale 目录后重跑 → 以 461 passed / 0 failed 为准。
- R10/R20/R30 全量 checkpoint 未跑（旧主线；如实）；R40 为 b25-takeover 接管后实跑的全量 checkpoint；**clean 仍 0/40**（全量门未跑）→ 不称 clean。

## 4. CI 回填（~05:50 查询）
- success 39（R1–R39）；in_progress 0（无）；failure 0；queued 1。
- 判读：未全绿 → 不称 clean；B25 clean 0/40。
