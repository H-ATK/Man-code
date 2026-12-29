# B24-R38（B24 第三十八轮；GAP-25 / GL-11j 批 402）——**第一类斯特林数（无符号）c(n,k)（n 排列恰 k 个循环；递推 c(n,k)=c(n−1,k−1)+(n−1)c(n−1,k)；c(0,0)=1；1..20 一维 [i64; 441] stride 21）4 O 级**（9 形状）；`miscompile_probes` 419/419；tests 2345；**B24 38/40**——2026-12-30

> **状态（B24-R38，2026-12-30）**：**B24 第三十八轮**（外部主线 AI 唯一 core writer，D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success 23；R26、R27、R29–R39 in_progress 13；**R22、R28 failure（windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；保留不 rerun）**；R14 无独立 run；R40 待跑；clean 0/38（B24；锁 busy 全量门未跑）；B23 clean 0/40；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 402：第一类斯特林数（无符号））
- 新探针 `docs/l9.5/p36-rust-diff-probes/b24r38/`（9 `.man` + README）；新测试 `miscompile_probes::b24_r38_stirling_first_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_c3_2 | 3 | **3** |
  | T2_c4_2 | 11 | **11** |
  | T3_c5_2 | 50 | **50** |
  | T4_c5_3 | 35 | **35** |
  | T5_c6_2_mod256 | 18 | **18** |
  | T6_c6_3 | 225 | **225** |
  | T7_c7_3_mod256 | 88 | **88** |
  | T8_c10_5_mod256 | 13 | **13** |
  | T9_c20_10_mod256 | 115 | **115** |
- **可用**：一维 `[i64; 441]` 展平 21×21（stride 21）；c[0]=1；n=1..20：k=1..n：c[n*21+k]=c[(n−1)*21+k−1]+(n−1)*c[(n−1)*21+k]；c(3,2)=3、c(4,2)=11、c(5,2)=50、c(5,3)=35、c(6,2)=274→18、c(6,3)=225、c(7,3)=1624→88、c(10,5)=269325→13、c(20,10)=381922055502195→115。
- **注意**：仅 n≤20（最大项 668609730341153280 在 i64 内）；>255 显式 %256；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r473` + MD `批 402`；行数 129 不变；`miscompile_probes` 418→**419/419**；tests 2344→**2345**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~23:10 查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；**R22、R28 failure**（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；**failure 保留、不 rerun**）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B24 clean 0/38（B23 clean 0/40）；不称 clean**。
- **下一步**：B24-R39（批 403）起直至 40/40；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
