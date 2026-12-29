# B24-R21（B24 第二十一轮；GAP-25 / GL-11j 批 385）——**亲和数（真因子和 s(n)/互查 s(s(a))=a/枚举 <10000 数对/计数/最值/求和）4 O 级**（9 形状）；`miscompile_probes` 402/402；tests 2328；**B24 21/40**——2026-12-30

> **状态（B24-R21，2026-12-30）**：**B24 第二十一轮**（外部主线 AI 唯一 core writer，D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success 23；R26、R27、R29–R39 in_progress 13；**R22、R28 failure（windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；保留不 rerun）**；R14 无独立 run；R40 待跑；clean 0/21（B24；锁 busy 全量门未跑）；B23 clean 0/40；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 385：亲和数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b24r21/`（9 `.man` + README）；新测试 `miscompile_probes::b24_r21_amicable_numbers_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_sdiv220_mod256 | 28 | **28** |
  | T2_sdiv_284 | 220 | **220** |
  | T3_sdiv1184_mod256 | 186 | **186** |
  | T4_sdiv1210_mod256 | 160 | **160** |
  | T5_count_pairs | 5 | **5** |
  | T6_sum_mod256 | 138 | **138** |
  | T7_min | 220 | **220** |
  | T8_max_mod256 | 224 | **224** |
  | T9_amicable_220 | 1 | **1** |
- **可用**：`sdiv(n)` 真因子和（s=1；d=2..√n：n%d==0 → s+=d、q=n/d、q≠d 则 s+=q）；枚举 a=2..9999：b=sdiv(a)；b>a 且 b<10000 且 sdiv(b)==a → 亲和对；cnt=5、sm=31626→138、mn=220、mx=6368→224；sdiv(220)=284（%256=28）、sdiv(1184)=1210（%256=186）、sdiv(1210)=1184（%256=160）；sdiv(284)=220；T9=1。
- **注意**：仅 <10000/正整数/十进制；未测大数/多对链/社交数；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r456` + MD `批 385`；行数 129 不变；`miscompile_probes` 401→**402/402**；tests 2327→**2328**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~23:10 查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；**R22、R28 failure**（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；**failure 保留、不 rerun**）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B24 clean 0/21（B23 clean 0/40）；不称 clean**。
- **下一步**：B24-R22（批 386）起直至 40/40；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
