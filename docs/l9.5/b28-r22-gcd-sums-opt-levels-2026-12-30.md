# B28-R22（B28 第二十二轮；GAP-25 / GL-11j 批 546）——**公约数之和（G(n)=Σgcd(k,n)：G(2/10/12/20/30/100)、ΣG(n) n≤100/1000）4 O 级**（9 形状）；`miscompile_probes` 563/563；tests 2489；**B28 22/40**——2026-12-30

> **状态（B28-R22，2026-12-30）**：**B28 第二十二轮**（**外部主线 AI 唯一 core writer（D470）；`b25-takeover` 暂停、不再推主线（不双写）**；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B27 40/40 后不停、自动开 B28 40 轮；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；CI 查询（~19:05）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；clean 0/22（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 546：公约数之和 Σgcd(k,n)）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b28r22/`（9 `.man` + README）；新测试 `miscompile_probes::b28_r22_gcd_sums_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_g_1 | G(1)=1 | **1** |
  | T2_g_2 | G(2)=3 | **3** |
  | T3_g_10 | G(10)=27 | **27** |
  | T4_g_12 | G(12)=40 | **40** |
  | T5_g_20 | G(20)=72 | **72** |
  | T6_g_30 | G(30)=135 | **135** |
  | T7_g_100_mod256 | G(100)=520→8 | **8** |
  | T8_sum_100 | ΣG≤100 → 145 | **145** |
  | T9_sum_1000 | ΣG≤1000 → 182 | **182** |
- **可用**：公约数之和 G(n)=Σ_{k=1..n}gcd(k,n)（=Σ_{d|n} d·φ(n/d)）：G(1)=1、G(2)=3、G(10)=27、G(12)=40、G(20)=72、G(30)=135、G(100)=520→8；Σ_{n≤100}→145、Σ_{n≤1000}→182。
- **注意**：仅 n≤1000 的欧几里得枚举；不证明 gcd 和公式；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r617` + MD `批 546`；行数 129 不变；`miscompile_probes` 562→**563/563**；tests 2488→**2489**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~19:05 查询）/ 门 / 锁
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B28 clean 0/22（B24 clean 0/40）；不称 clean**。
- **下一步**：B28-R23（批 547）起直至 40/40；B28 40/40 后不停、自动开 B29 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
