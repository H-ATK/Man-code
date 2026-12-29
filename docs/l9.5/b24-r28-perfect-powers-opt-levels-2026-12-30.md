# B24-R28（B24 第二十八轮；GAP-25 / GL-11j 批 392）——**完美幂（n=a^b，a≥2、b≥2/幂函数试指数/枚举 1..1000/计数/末项/求和）4 O 级**（9 形状）；`miscompile_probes` 409/409；tests 2335；**B24 28/40**——2026-12-30

> **状态（B24-R28，2026-12-30）**：**B24 第二十八轮**（外部主线 AI 唯一 core writer，D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success 23；R26、R27、R29–R39 in_progress 13；**R22、R28 failure（windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；保留不 rerun）**；R14 无独立 run；R40 待跑；clean 0/28（B24；锁 busy 全量门未跑）；B23 clean 0/40；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 392：完美幂）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b24r28/`（9 `.man` + README）；新测试 `miscompile_probes::b24_r28_perfect_powers_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_pp_64 | 1 | **1** |
  | T2_pp_100 | 1 | **1** |
  | T3_pp_27 | 1 | **1** |
  | T4_pp_12 | 0 | **0** |
  | T5_pp_1 | 0 | **0** |
  | T6_pp_128 | 1 | **1** |
  | T7_count_1000 | 40 | **40** |
  | T8_sum_mod256 | 249 | **249** |
  | T9_last_mod256 | 232 | **232** |
- **可用**：`ppow(a,b)` 连乘；`is_pp(n)`：n<4→0；b=2 起 `while ppow(2,b)<=n`：a=2 起 `while ppow(a,b)<=n` 找相等；找到→1；n<1000 枚举：cnt=40（4,8,9,16,25,27,32,36,49,64,…,1000）、sm=13049→249、last=1000→232；64/100/27/128=1；12/1=0。
- **注意**：仅 ≤1000/正整数/十进制；按“至少一个 a≥2,b≥2”定义（含平方/立方/更高次）；未测大数/负数；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r463` + MD `批 392`；行数 129 不变；`miscompile_probes` 408→**409/409**；tests 2334→**2335**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~23:10 查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；**R22、R28 failure**（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；**failure 保留、不 rerun**）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B24 clean 0/28（B23 clean 0/40）；不称 clean**。
- **下一步**：B24-R29（批 393）起直至 40/40；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
