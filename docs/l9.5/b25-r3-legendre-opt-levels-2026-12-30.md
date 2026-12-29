# B25-R3（B25 第三轮；GAP-25 / GL-11j 批 407）——**勒让德符号（Euler 判别 a^((p−1)/2) mod p → 1 / p−1 / 0；快速模幂 powmod；二次剩余计数）4 O 级**（9 形状）；`miscompile_probes` 424/424；tests 2350；**B25 3/40**——2026-12-30

> **状态（B25-R3，2026-12-30）**：**B25 第三轮**（外部主线 AI 唯一 core writer，D459/D460；B24 40/40 收口 `17a52a76`/终稿 `b24-final-2026-12-30.md` 后不停自动开 B25）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 里程碑查询（~01:40）：B24 success 18；failure 2（R6/R7 windows 设置步，保留不 rerun）；in_progress 15；queued 5；B24 clean 0/40；B25 clean 0/3（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 407：勒让德符号）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b25r3/`（9 `.man` + README）；新测试 `miscompile_probes::b25_r3_legendre_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_leg_1_7 | 1 | **1** |
  | T2_leg_3_7 | 6 | **6** |
  | T3_leg_2_13 | 12 | **12** |
  | T4_leg_3_13 | 1 | **1** |
  | T5_leg_5_13 | 12 | **12** |
  | T6_leg_2_17 | 1 | **1** |
  | T7_leg_3_17 | 16 | **16** |
  | T8_count_res_13 | 6 | **6** |
  | T9_count_res_17 | 8 | **8** |
- **可用**：`powmod(a,e,m)` 快速幂；`legendre(a,p)`：a=a%p；a==0→0；x=powmod(a,(p−1)/2,p)；x==1→1 否则 p−1；p=7：(1/7)=1、(3/7)=6；p=13：(2/13)=12、(3/13)=1、(5/13)=12；p=17：(2/17)=1、(3/17)=16；1..p−1 中 (a/p)=1 的个数：13→6、17→8。
- **注意**：仅 p∈{7,13,17} 与所列 a；不证明二次互反律；输入写死；exit code 低 8 位（值 ≤16）。
- **矩阵**：JSON `summary.r478` + MD `批 407`；行数 129 不变；`miscompile_probes` 423→**424/424**；tests 2349→**2350**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~01:40 里程碑查询）/ 门 / 锁
- **CI 查询（~01:40）**：B24 success 18（R1–R5、R8–R20）；**failure 2**（R6 run2711、R7 run2712；windows-latest LLVM/QEMU 设置步；非测试断言；**保留、不 rerun**）；in_progress 15（R21–R35）；queued 5（R36–R40）；B25 R1–R3 run 待生成/排队。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/3（B24 clean 0/40）；不称 clean**。
- **下一步**：B25-R4（批 408）起直至 40/40；B25 40/40 后不停、自动开 B26 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
