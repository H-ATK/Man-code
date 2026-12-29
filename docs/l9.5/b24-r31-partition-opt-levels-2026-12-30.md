# B24-R31（B24 第三十一轮；GAP-25 / GL-11j 批 395）——**整数分拆数 p(n)（DP 硬币式递推 w[s]+=w[s−k]；1..100；p(1)=1、p(5)=7、p(10)=42；p(20)=627→115；p(30)→228；p(40)→218；p(50)→194；p(100)→76；1..20 和→153）4 O 级**（9 形状）；`miscompile_probes` 412/412；tests 2338；**B24 31/40**——2026-12-30

> **状态（B24-R31，2026-12-30）**：**B24 第三十一轮**（外部主线 AI 唯一 core writer，D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success 23；R26、R27、R29–R39 in_progress 13；**R22、R28 failure（windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；保留不 rerun）**；R14 无独立 run；R40 待跑；clean 0/31（B24；锁 busy 全量门未跑）；B23 clean 0/40；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 395：整数分拆数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b24r31/`（9 `.man` + README）；新测试 `miscompile_probes::b24_r31_partition_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_p1 | 1 | **1** |
  | T2_p5 | 7 | **7** |
  | T3_p10 | 42 | **42** |
  | T4_p20_mod256 | 115 | **115** |
  | T5_p30_mod256 | 228 | **228** |
  | T6_p40_mod256 | 218 | **218** |
  | T7_p50_mod256 | 194 | **194** |
  | T8_p100_mod256 | 76 | **76** |
  | T9_sum_1_20_mod256 | 153 | **153** |
- **可用**：`let mut w: [i64; 101] = [0i64; 101]`（数组重复字面量可用）；w[0]=1；k=1..100：s=k..100：w[s]+=w[s−k]；p(1)=1、p(5)=7、p(10)=42、p(20)=627→115、p(30)=5604→228、p(40)=37338→218、p(50)=204226→194、p(100)=190569292→76；1..20 和 2713→153。
- **注意**：仅 p(1..100)/i64（p(100)=190569292 在 i64 内）；不证明递推数学；输入写死；exit code 低 8 位（>255 取值 %256）。
- **瞬态**：定向测试首跑遇 `Temp\lanc-32256` 残留目录 permission denied（lld-link failed to write output）；重跑通过（4 O 级全过 23.1s）；非产品失败。
- **矩阵**：JSON `summary.r466` + MD `批 395`；行数 129 不变；`miscompile_probes` 411→**412/412**；tests 2337→**2338**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~23:10 查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；**R22、R28 failure**（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；**failure 保留、不 rerun**）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B24 clean 0/31（B23 clean 0/40）；不称 clean**。
- **下一步**：B24-R32（批 396）起直至 40/40；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
