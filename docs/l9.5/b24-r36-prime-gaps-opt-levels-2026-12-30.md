# B24-R36（B24 第三十六轮 / **批 400 里程碑**；GAP-25 / GL-11j 批 400）——**素数筛/素数间隙/孪生素数（埃氏筛 [i64; 1001]；π(10)=4、π(100)=25、π(1000)=168；≤1000 最大间隙 20（887→907）；≤100 最大间隙 8；孪生素数对 35；≤100 素数和 1060→36；gap20 起 887→119、止 907→139）4 O 级**（9 形状）；`miscompile_probes` 417/417；tests 2343；**B24 36/40**——2026-12-30

> **状态（B24-R36，2026-12-30）**：**B24 第三十六轮 / 批 400 里程碑**（外部主线 AI 唯一 core writer，D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success 23；R26、R27、R29–R39 in_progress 13；**R22、R28 failure（windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；保留不 rerun）**；R14 无独立 run；R40 待跑；clean 0/36（B24；锁 busy 全量门未跑）；B23 clean 0/40；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 400：素数筛/素数间隙/孪生素数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b24r36/`（9 `.man` + README）；新测试 `miscompile_probes::b24_r36_prime_gaps_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_pi_10 | 4 | **4** |
  | T2_pi_100 | 25 | **25** |
  | T3_pi_1000 | 168 | **168** |
  | T4_maxgap_1000 | 20 | **20** |
  | T5_maxgap_100 | 8 | **8** |
  | T6_twins_1000 | 35 | **35** |
  | T7_sum_primes_100_mod256 | 36 | **36** |
  | T8_gap20_start_mod256 | 119 | **119** |
  | T9_gap20_end_mod256 | 139 | **139** |
- **可用**：`let mut isp: [i64; 1001] = [1i64; 1001]`（重复字面量）；isp[0]=isp[1]=0；i=2..√1000 若 isp[i] 则 j=i*i 每步 +i 置 0；扫描 2..1000 统计 pi/pi100/pi10/sm100/twins（n+2≤1000 且 isp[n+2]）/prev 与 gap（maxg100 单独记 n≤100）；π(10)=4、π(100)=25、π(1000)=168；maxgap≤1000=20（887→907）；maxgap≤100=8；孪生对 35；≤100 素数和 1060→36；gs=887→119、ge=907→139。
- **注意**：仅 n≤1000 的筛/间隙计数；非证明素数无限/孪生素数猜想；输入写死；exit code 低 8 位。
- **里程碑**：批 400（B24-R36；GL-11j 批 365 起）。
- **矩阵**：JSON `summary.r471` + MD `批 400`；行数 129 不变；`miscompile_probes` 416→**417/417**；tests 2342→**2343**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~23:10 查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；**R22、R28 failure**（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；**failure 保留、不 rerun**）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B24 clean 0/36（B23 clean 0/40）；不称 clean**。
- **下一步**：B24-R37（批 401）起直至 40/40；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
