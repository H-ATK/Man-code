# B25-R19（B25 第十九轮；GAP-25 / GL-11j 批 423）——**棋盘马步（knight moves：8 个位移 (dr,dc)；n×n 棋盘逐格统计可达邻居数 degree；总步数/度数分布）4 O 级**（9 形状）；`miscompile_probes` 440/440；tests 2366；**B25 19/40**——2026-12-30

> **状态（B25-R19，2026-12-30）**：**B25 第十九轮**（外部主线 AI 唯一 core writer，D459/D460；B24 40/40 收口 `17a52a76`/终稿 `b24-final-2026-12-30.md` 后不停自动开 B25）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 里程碑查询（~01:40）：B24 success 18；failure 2（R6/R7 windows 设置步，保留不 rerun）；in_progress 15；queued 5；B24 clean 0/40；B25 clean 0/19（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 423：棋盘马步）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b25r19/`（9 `.man` + README）；新测试 `miscompile_probes::b25_r19_knight_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位；336 mod 256=80）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_moves_3 | 16 | **16** |
  | T2_moves_4 | 48 | **48** |
  | T3_moves_5 | 96 | **96** |
  | T4_moves_8_mod256 | 336→80 | **80** |
  | T5_deg8_count_5 | 1 | **1** |
  | T6_deg8_count_8 | 16 | **16** |
  | T7_corner_deg_8 | 2 | **2** |
  | T8_center_deg_5 | 8 | **8** |
  | T9_max_deg_5 | 8 | **8** |
- **可用**：`degree(n,r,c)`：8 个位移 drs=[1,2,1,2,−1,−2,−1,−2]、dcs=[2,1,−2,−1,2,1,−2,−1]；越界不计数；逐格循环求和/计数度 8/最大度；总步数 3→16、4→48、5→96、6→160、8→336→80；5×5 度 8 格数 1（仅中心）、8×8 度 8 格数 16；8×8 角=2；5×5 中心=8；5×5 最大度=8。
- **注意**：仅 n∈{3,4,5,8} 的无向步数统计（有向=2×无向）；未测巡游/可达性/马步覆盖；不证明闭式；输入写死；exit code 低 8 位（336→80）。
- **瞬态**：定向 cargo 测试首跑 `lld-link ... Temp\lanc-11684\a.out: permission denied`（stale temp），重试第 2 次通过（1 passed；29.2s）；已知环境瞬态，不称 clean。
- **矩阵**：JSON `summary.r494` + MD `批 423`；行数 129 不变；`miscompile_probes` 439→**440/440**；tests 2365→**2366**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~01:40 里程碑查询）/ 门 / 锁
- **CI 查询（~01:40）**：B24 success 18；**failure 2**（R6 run2711、R7 run2712；windows-latest LLVM/QEMU 设置步；非测试断言；**保留、不 rerun**）；in_progress 15；queued 5；B25 R1–R19 run 待生成/排队。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/19（B24 clean 0/40）；不称 clean**。
- **下一步**：B25-R20（批 424）起直至 40/40；B25 40/40 后不停、自动开 B26 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
