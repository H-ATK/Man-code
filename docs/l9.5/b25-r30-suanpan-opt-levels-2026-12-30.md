# B25-R30（B25 第三十轮；GAP-25 / GL-11j 批 434）——**算盘（suanpan 珠数：每位 d≥5 用 1 上珠、d%5 下珠；位数求和；上珠计数）4 O 级**（9 形状）；`miscompile_probes` 451/451；tests 2377；**B25 30/40**——2026-12-30

> **状态（B25-R30，2026-12-30）**：**B25 第三十轮**（外部主线 AI 唯一 core writer，D459/D460；B24 40/40 收口 `17a52a76`/终稿 `b24-final-2026-12-30.md` 后不停自动开 B25）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 里程碑查询（~01:40）：B24 success 18；failure 2（R6/R7 windows 设置步，保留不 rerun）；in_progress 15；queued 5；B24 clean 0/40；B25 clean 0/30（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 434：算盘珠数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b25r30/`（9 `.man` + README）；新测试 `miscompile_probes::b25_r30_suanpan_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_beads_0_9_sum | 25 | **25** |
  | T2_beads_2024 | 8 | **8** |
  | T3_beads_9999 | 20 | **20** |
  | T4_beads_5678 | 10 | **10** |
  | T5_beads_12345 | 11 | **11** |
  | T6_beads_88888 | 20 | **20** |
  | T7_beads_100 | 1 | **1** |
  | T8_beads_555 | 3 | **3** |
  | T9_upper_5678 | 4 | **4** |
- **可用**：`dbeads(d)`：v=(d≥5 ? 1 : 0) + d%5（0→0、1→1、2→2、3→3、4→4、5→1、6→2、7→3、8→4、9→5；Σ0..9=25）；`bsum(n)` 逐位 n%10 求和；`uppers(n)` 逐位计 d≥5 个数；数据：2024→8、9999→20、5678→10、12345→11、88888→20、100→1、555→3、6789→14；5678 上珠=4。
- **注意**：仅十进制数字/上述 n 值；算盘规则按“1 上珠=5、下珠 1”标准（无 2 上珠/5 下珠全用）；未测负数/小数/真实拨珠路径；不证明计数；输入写死；exit code 低 8 位（≤25）。
- **矩阵**：JSON `summary.r505` + MD `批 434`；行数 129 不变；`miscompile_probes` 450→**451/451**；tests 2376→**2377**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~01:40 里程碑查询）/ 门 / 锁
- **CI 查询（~01:40）**：B24 success 18；**failure 2**（R6 run2711、R7 run2712；windows-latest LLVM/QEMU 设置步；非测试断言；**保留、不 rerun**）；in_progress 15；queued 5；B25 R1–R30 run 待生成/排队。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/30（B24 clean 0/40）；不称 clean**。
- **下一步**：B25-R31（批 435）起直至 40/40；B25 40/40 后不停、自动开 B26 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
