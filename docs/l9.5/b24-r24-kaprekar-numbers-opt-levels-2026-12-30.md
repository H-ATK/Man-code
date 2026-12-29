# B24-R24（B24 第二十四轮；GAP-25 / GL-11j 批 388）——**卡普雷卡数（n² 分拆两段相加=n/逐 10^d 拆分/枚举 1..10000/计数/末项/求和）4 O 级**（9 形状）；`miscompile_probes` 405/405；tests 2331；**B24 24/40**——2026-12-30

> **状态（B24-R24，2026-12-30）**：**B24 第二十四轮**（外部主线 AI 唯一 core writer，D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success 23；R26、R27、R29–R39 in_progress 13；**R22、R28 failure（windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；保留不 rerun）**；R14 无独立 run；R40 待跑；clean 0/24（B24；锁 busy 全量门未跑）；B23 clean 0/40；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 388：卡普雷卡数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b24r24/`（9 `.man` + README）；新测试 `miscompile_probes::b24_r24_kaprekar_numbers_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_kap_9 | 1 | **1** |
  | T2_kap_45 | 1 | **1** |
  | T3_kap_55 | 1 | **1** |
  | T4_kap_99 | 1 | **1** |
  | T5_kap_10 | 1 | **1** |
  | T6_kap_11 | 0 | **0** |
  | T7_count | 20 | **20** |
  | T8_sum_mod256 | 255 | **255** |
  | T9_last_mod256 | 16 | **16** |
- **可用**：`is_kap(n)`：sq=n*n；d=10 起 `while d<=sq`：`sq/d + sq%d == n` → 1；d*=10；枚举 1..10000：cnt=20（9,10,45,55,99,100,297,703,999,1000,2223,2728,4879,4950,5050,5292,7272,7777,9999,10000）、sm=63487→255、last=10000→16；9/45/55/99/10=1；11=0。
- **注意**：仅 ≤10000/十进制；按逐 10^d 切分（含 10/100/1000/10000 等）；未测大数/其他进制；输入写死；exit code 低 8 位。
- **瞬态**：定向测试首跑 -O3、次跑 -Os 均遇 `Temp\lanc-32256` 残留目录 permission denied（lld-link failed to write output；该目录来自 R39 B 树 kill 的 lanc PID 32256，被占不可删）；第三跑通过（4 O 级全过 21.1s）；非产品失败。
- **矩阵**：JSON `summary.r459` + MD `批 388`；行数 129 不变；`miscompile_probes` 404→**405/405**；tests 2330→**2331**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~23:10 查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；**R22、R28 failure**（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；**failure 保留、不 rerun**）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B24 clean 0/24（B23 clean 0/40）；不称 clean**。
- **下一步**：B24-R25（批 389）起直至 40/40；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
