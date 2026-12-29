# B24-R29（B24 第二十九轮；GAP-25 / GL-11j 批 393）——**哥德巴赫分拆数（偶数 n 写成两素数之和的无序方案数/枚举 p≤n/2/计数/求和/最大/argmax）4 O 级**（9 形状）；`miscompile_probes` 410/410；tests 2336；**B24 29/40**——2026-12-30

> **状态（B24-R29，2026-12-30）**：**B24 第二十九轮**（外部主线 AI 唯一 core writer，D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success 23；R26、R27、R29–R39 in_progress 13；**R22、R28 failure（windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；保留不 rerun）**；R14 无独立 run；R40 待跑；clean 0/29（B24；锁 busy 全量门未跑）；B23 clean 0/40；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 393：哥德巴赫分拆数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b24r29/`（9 `.man` + README）；新测试 `miscompile_probes::b24_r29_goldbach_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_g_4 | 1 | **1** |
  | T2_g_10 | 2 | **2** |
  | T3_g_28 | 2 | **2** |
  | T4_g_100 | 6 | **6** |
  | T5_g_1000 | 28 | **28** |
  | T6_sum_4_100 | 188 | **188** |
  | T7_max_1000 | 52 | **52** |
  | T8_argmax_mod256 | 222 | **222** |
  | T9_g_2 | 0 | **0** |
- **可用**：`is_prime` 试除；`g(n)`：p=2..n/2 计 `is_prime(p)&&is_prime(n−p)`；g(4)=1、g(10)=2、g(28)=2、g(100)=6、g(1000)=28；偶数 4..100 和 188；≤1000 最大 52（argmax=990→%256=222）；g(2)=0。
- **注意**：仅偶数 ≤1000 的计数/枚举；非证明 Goldbach 猜想；未测大数/奇数；输入写死；exit code 低 8 位。
- **瞬态**：定向测试首跑 -O3 遇 `Temp\lanc-32256` 残留目录 permission denied（lld-link failed to write output）；重跑通过（4 O 级全过 25.8s）；非产品失败。
- **矩阵**：JSON `summary.r464` + MD `批 393`；行数 129 不变；`miscompile_probes` 409→**410/410**；tests 2335→**2336**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~23:10 查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；**R22、R28 failure**（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；**failure 保留、不 rerun**）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B24 clean 0/29（B23 clean 0/40）；不称 clean**。
- **下一步**：B24-R30（批 394）起直至 40/40；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
