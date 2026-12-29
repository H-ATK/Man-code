# B23-R40（B23 第四十轮 / **40/40 收口**；GAP-25 / GL-11j 批 364）——**Miller-Rabin 素性测试 vs Fermat 伪素数（快速幂/2-adic 分解/见证基）4 O 级**（9 形状）；`miscompile_probes` 381/381；tests 2307；**B23 40/40**——2026-12-29

> **状态（B23-R40，2026-12-29）**：**B23 第四十轮 = B23 40/40 收口**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ R14 起恢复自动续轮**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；R22、R28 failure（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；failure 保留不 rerun）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑**；clean 0/40（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。**B23 40/40 后不停，下一轮自动开 B24 R1（批 365 起）。**

## 1. 本轮增量（GAP-25/GL-11j 批 364：Miller-Rabin 素性测试）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r40/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r40_miller_rabin_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_prime_97 | 1 | **1** |
  | T2_prime_561 | 0 | **0** |
  | T3_prime_1105 | 0 | **0** |
  | T4_prime_2047 | 0 | **0** |
  | T5_prime_1009 | 1 | **1** |
  | T6_fermat_561_b2 | 1 | **1** |
  | T7_fermat_97_b2 | 1 | **1** |
  | T8_witnesses_561 | 4 | **4** |
  | T9_prime_1729 | 0 | **0** |
- **可用**：`pw(base,e,m)` 快速幂（平方乘）；`wit(n,a)`：n−1=d·2^s；`x0=pw(a,d,n)`；x0==1 或 n−1 → 0；循环 r=1..s−1 平方；到 n−1 → 0；否则见证 1；`mr(n)`：n<2/偶数 0；基 [2,3,5,7] 逐个 wit → 有见证 0；全过 1；Fermat 用 `pw(2,560,561)`、`pw(2,96,97)`；561 见证数 = Σ wit(561,a)=4。
- **注意**：仅确定基 [2,3,5,7]（小 n 足够）；未测大 n/随机基/强伪素数全表；非概率化安全结论；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r435` + MD `批 364`；行数 129 不变；`miscompile_probes` 380→**381/381**；tests 2306→**2307**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. B23 收口（40/40）——终稿 `docs/l9.5/b23-final-2026-12-29.md`
- B23 R1–R40 共 40 主题（9 形×4 O 级 / 360 形状 / 1440 运行值）；`miscompile_probes` 2282→**381**（+99）；tests 2282→**2307**（+25）；探针 B23 新增 40 目录/360 `.man`（累计 120 目录/1080 `.man`）；矩阵 129 行不变 + r396…r435；P-693…P-732；21 §929…§968。
- B23 全程 **clean 0/40**（锁旧 busy 未回收→全量门未跑；不追溯不称 clean）；**CI 未全绿**：R22、R28 两次 windows-latest “LLVM 23.1.7 + QEMU (Windows test oracle)” 设置步失败（非测试断言；failure 保留不 rerun）；R14 无独立 run（Lead D461 [skip ci]）；其余可查轮次 success 或 in_progress。
- IR-83 OPEN；GL-04c 未关闭；P-462 FIXED 限定；不发布/P0 不 waiver/L2；不预判 v57。
- **下一步**：B24 R1 = 批 365（B24 第 40 轮序列）；B24 进行中与后续每 40 轮自动续下一批；不新开 IR/P0。

## 3. CI（~23:10 收口查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 **R1–R13、R15–R21、R23–R25 success（23）**；**R26、R27、R29–R39 in_progress（13）**；**R22、R28 failure**——两次均 windows-latest 的 **“LLVM 23.1.7 + QEMU (Windows test oracle)”设置步失败**（其余 3 job success；该 job Format/Clippy/Tests skipped→非测试断言）；**failure 保留、不 rerun**；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/40；不称 clean**。
