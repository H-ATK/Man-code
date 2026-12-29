# B24-R22（B24 第二十二轮；GAP-25 / GL-11j 批 386）——**回文素数（试除素性/十进制反转判回文/枚举 2..1000/计数/末项/求和）4 O 级**（9 形状）；`miscompile_probes` 403/403；tests 2329；**B24 22/40**——2026-12-30

> **状态（B24-R22，2026-12-30）**：**B24 第二十二轮**（外部主线 AI 唯一 core writer，D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success 23；R26、R27、R29–R39 in_progress 13；**R22、R28 failure（windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；保留不 rerun）**；R14 无独立 run；R40 待跑；clean 0/22（B24；锁 busy 全量门未跑）；B23 clean 0/40；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 386：回文素数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b24r22/`（9 `.man` + README）；新测试 `miscompile_probes::b24_r22_palindromic_primes_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_pp_2 | 1 | **1** |
  | T2_pp_11 | 1 | **1** |
  | T3_pp_101 | 1 | **1** |
  | T4_pp_131 | 1 | **1** |
  | T5_pp_121 | 0 | **0** |
  | T6_pp_13 | 0 | **0** |
  | T7_count_1000 | 20 | **20** |
  | T8_sum_mod256 | 209 | **209** |
  | T9_last_mod256 | 161 | **161** |
- **可用**：`is_prime(n)` 试除 d=2..√n；`is_pal(n)` 反转十进制数字比 n；`is_pp = prime && pal`；枚举 2..1000：cnt=20（2,3,5,7,11,101,…929）、sm%256=209、last=929→161；2/11/101/131=1；121/13=0。
- **注意**：仅 ≤1000/十进制；未测大数/其他进制；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r457` + MD `批 386`；行数 129 不变；`miscompile_probes` 402→**403/403**；tests 2328→**2329**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~23:10 查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；**R22、R28 failure**（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；**failure 保留、不 rerun**）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B24 clean 0/22（B23 clean 0/40）；不称 clean**。
- **下一步**：B24-R23（批 387）起直至 40/40；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
