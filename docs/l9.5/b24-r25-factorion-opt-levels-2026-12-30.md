# B24-R25（B24 第二十五轮；GAP-25 / GL-11j 批 389）——**阶乘和数 factorion（各位数字阶乘和=n/查表 0!..9!/枚举 1..100000/计数/末项/求和）4 O 级**（9 形状）；`miscompile_probes` 406/406；tests 2332；**B24 25/40**——2026-12-30

> **状态（B24-R25，2026-12-30）**：**B24 第二十五轮**（外部主线 AI 唯一 core writer，D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success 23；R26、R27、R29–R39 in_progress 13；**R22、R28 failure（windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；保留不 rerun）**；R14 无独立 run；R40 待跑；clean 0/25（B24；锁 busy 全量门未跑）；B23 clean 0/40；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 389：阶乘和数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b24r25/`（9 `.man` + README）；新测试 `miscompile_probes::b24_r25_factorion_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_fact_145 | 1 | **1** |
  | T2_fact_40585 | 1 | **1** |
  | T3_fact_1 | 1 | **1** |
  | T4_fact_2 | 1 | **1** |
  | T5_fact_3 | 0 | **0** |
  | T6_fact_10 | 0 | **0** |
  | T7_count | 4 | **4** |
  | T8_sum_mod256 | 29 | **29** |
  | T9_last_mod256 | 137 | **137** |
- **可用**：`is_fact(n)`：ft 表 [1,1,2,6,24,120,720,5040,40320,362880]；m=n 逐位取 m%10 查表累加 s；s==n → 1；枚举 1..100000：cnt=4（1,2,145,40585）、sm=40733→29、last=40585→137；1/2/145/40585=1；3/10=0。
- **注意**：仅 ≤100000/十进制；未测 0/大数/其他进制；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r460` + MD `批 389`；行数 129 不变；`miscompile_probes` 405→**406/406**；tests 2331→**2332**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~23:10 查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；**R22、R28 failure**（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；**failure 保留、不 rerun**）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B24 clean 0/25（B23 clean 0/40）；不称 clean**。
- **下一步**：B24-R26（批 390）起直至 40/40；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
