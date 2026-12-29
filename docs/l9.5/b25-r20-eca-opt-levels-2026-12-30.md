# B25-R20（B25 第二十轮 / **半程 20/40**；GAP-25 / GL-11j 批 424）——**初等元胞自动机 Rule 30 / Rule 110（61 宽、单种子居中；pat=l·4+c·2+r；rule 的第 pat 位；t=1..10 的 1 个数与总数）4 O 级**（9 形状）；`miscompile_probes` 441/441；tests 2367；**B25 20/40**——2026-12-30

> **状态（B25-R20，2026-12-30）**：**B25 第二十轮 / 半程**（外部主线 AI 唯一 core writer，D459/D460；B24 40/40 收口 `17a52a76`/终稿 `b24-final-2026-12-30.md` 后不停自动开 B25）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 里程碑查询（~01:40）：B24 success 18；failure 2（R6/R7 windows 设置步，保留不 rerun）；in_progress 15；queued 5；B24 clean 0/40；B25 clean 0/20（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 424：初等元胞自动机 Rule 30/110）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b25r20/`（9 `.man` + README）；新测试 `miscompile_probes::b25_r20_eca_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_r30_ones_t1 | 3 | **3** |
  | T2_r30_ones_t3 | 6 | **6** |
  | T3_r30_ones_t5 | 9 | **9** |
  | T4_r30_ones_t7 | 12 | **12** |
  | T5_r30_ones_t10 | 11 | **11** |
  | T6_r30_total_0_10 | 73 | **73** |
  | T7_r110_ones_t2 | 3 | **3** |
  | T8_r110_ones_t8 | 8 | **8** |
  | T9_r110_total_0_10 | 47 | **47** |
- **可用**：`step(rule,l,c,r)`：pat=l·4+c·2+r；v=rule 右移 pat 位（循环除 2）取 v%2；数组 row[63]/nxt[63] 带 0 边界（index 1..61，种子 31）；t=1..10 逐代，记录指定行的 1 个数与总量；Rule30 每行 ones [1,3,3,6,4,9,5,12,7,12,11]、total=73；Rule110 [1,2,3,3,5,3,5,6,8,5,6]、total=47。
- **注意**：仅 61 宽、t≤10 的有限窗口（边界填 0）与两规则；非无限网格/非 Rule 30 密码学性质；输入写死；exit code 低 8 位（≤73）。
- **矩阵**：JSON `summary.r495` + MD `批 424`；行数 129 不变；`miscompile_probes` 440→**441/441**；tests 2366→**2367**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。
- **半程**：B25 20/40（R1–R20；批 405–424；矩阵 r476–r495）；余 R21–R40（批 425–444）。

## 2. CI（~01:40 里程碑查询）/ 门 / 锁
- **CI 查询（~01:40）**：B24 success 18；**failure 2**（R6 run2711、R7 run2712；windows-latest LLVM/QEMU 设置步；非测试断言；**保留、不 rerun**）；in_progress 15；queued 5；B25 R1–R20 run 待生成/排队。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/20（B24 clean 0/40）；不称 clean**。
- **下一步**：B25-R21（批 425）起直至 40/40；B25 40/40 后不停、自动开 B26 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
