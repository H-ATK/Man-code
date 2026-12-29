# B24-R15（B24 第十五轮；GAP-25 / GL-11j 批 379）——**水仙花数/阿姆斯特朗数（三位数各位立方和/枚举 100..999/计数/首末/求和）4 O 级**（9 形状）；`miscompile_probes` 396/396；tests 2322；**B24 15/40**——2026-12-30

> **状态（B24-R15，2026-12-30）**：**B24 第十五轮**（外部主线 AI 唯一 core writer，D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success 23；R26、R27、R29–R39 in_progress 13；**R22、R28 failure（windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；保留不 rerun）**；R14 无独立 run；R40 待跑；clean 0/15（B24；锁 busy 全量门未跑）；B23 clean 0/40；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 379：水仙花数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b24r15/`（9 `.man` + README）；新测试 `miscompile_probes::b24_r15_armstrong_numbers_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_is_153 | 1 | **1** |
  | T2_is_370 | 1 | **1** |
  | T3_is_371 | 1 | **1** |
  | T4_is_407 | 1 | **1** |
  | T5_is_123 | 0 | **0** |
  | T6_count_3digit | 4 | **4** |
  | T7_sum_mod256 | 21 | **21** |
  | T8_first | 153 | **153** |
  | T9_last_mod256 | 151 | **151** |
- **可用**：`is_arm(n)`：各位立方和（d*d*d）== n → 1；枚举 100..999 计 cnt/sm/first/last；tot=sm%256=1301−1280=21；lastm=407−256=151；153/370/371/407=1；123=0。
- **注意**：仅三位数立方和/枚举 900 个；未测 4 位（k=4）等一般 k/负数/0；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r450` + MD `批 379`；行数 129 不变；`miscompile_probes` 395→**396/396**；tests 2321→**2322**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~23:10 查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；**R22、R28 failure**（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；**failure 保留、不 rerun**）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B24 clean 0/15（B23 clean 0/40）；不称 clean**。
- **下一步**：B24-R16（批 380）起直至 40/40；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
