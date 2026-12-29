# B25-R14（B25 第十四轮；GAP-25 / GL-11j 批 418）——**高合成数（反素数）：d(n) 试除计数；n=1..10000 中 d(n)>此前最大 → 记录；计数/最大值/约数个数 4 O 级**（9 形状）；`miscompile_probes` 435/435；tests 2361；**B25 14/40**——2026-12-30

> **状态（B25-R14，2026-12-30）**：**B25 第十四轮**（外部主线 AI 唯一 core writer，D459/D460；B24 40/40 收口 `17a52a76`/终稿 `b24-final-2026-12-30.md` 后不停自动开 B25）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 里程碑查询（~01:40）：B24 success 18；failure 2（R6/R7 windows 设置步，保留不 rerun）；in_progress 15；queued 5；B24 clean 0/40；B25 clean 0/14（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 418：高合成数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b25r14/`（9 `.man` + README）；新测试 `miscompile_probes::b25_r14_hcn_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位；840 mod 256=72）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_hcn_count_100 | 9 | **9** |
  | T2_hcn_count_1000 | 15 | **15** |
  | T3_hcn_count_10000 | 20 | **20** |
  | T4_hcn_max_1000_mod256 | 72 | **72** |
  | T5_hcn_max_100 | 60 | **60** |
  | T6_d_120 | 16 | **16** |
  | T7_d_360 | 24 | **24** |
  | T8_d_720 | 30 | **30** |
  | T9_d_840 | 32 | **32** |
- **可用**：`divisors(n)` 试除 i=1..√n（i²≠n 时 +2）；n=1..10000：d=divisors(n)；d>best → best=d、计数++、记录 ≤100/≤1000 的 max；数据：HCN ≤1000 = {1,2,4,6,12,24,36,48,60,120,180,240,360,720,840}（15 个）；≤100 共 9；≤10000 共 20；m1000=840→72；m100=60；d(120)=16、d(360)=24、d(720)=30、d(840)=32。
- **注意**：仅 n≤10000；未测大 n/反素数性质/素因子分解式；840>255 故 mod 256（72）；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r489` + MD `批 418`；行数 129 不变；`miscompile_probes` 434→**435/435**；tests 2360→**2361**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~01:40 里程碑查询）/ 门 / 锁
- **CI 查询（~01:40）**：B24 success 18；**failure 2**（R6 run2711、R7 run2712；windows-latest LLVM/QEMU 设置步；非测试断言；**保留、不 rerun**）；in_progress 15；queued 5；B25 R1–R14 run 待生成/排队。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/14（B24 clean 0/40）；不称 clean**。
- **下一步**：B25-R15（批 419）起直至 40/40；B25 40/40 后不停、自动开 B26 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
