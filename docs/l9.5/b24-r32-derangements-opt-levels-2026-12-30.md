# B24-R32（B24 第三十二轮；GAP-25 / GL-11j 批 396）——**错排数 D(n)（递推 D(n)=(n−1)(D(n−1)+D(n−2))，D0=1、D1=0；1..20；D3=2、D4=9、D5=44；D7→62；D8→241；D9→120；D10→177；D20→233；1..10 和→153）4 O 级**（9 形状）；`miscompile_probes` 413/413；tests 2339；**B24 32/40**——2026-12-30

> **状态（B24-R32，2026-12-30）**：**B24 第三十二轮**（外部主线 AI 唯一 core writer，D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success 23；R26、R27、R29–R39 in_progress 13；**R22、R28 failure（windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；保留不 rerun）**；R14 无独立 run；R40 待跑；clean 0/32（B24；锁 busy 全量门未跑）；B23 clean 0/40；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 396：错排数 D(n)）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b24r32/`（9 `.man` + README）；新测试 `miscompile_probes::b24_r32_derangements_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_D3 | 2 | **2** |
  | T2_D4 | 9 | **9** |
  | T3_D5 | 44 | **44** |
  | T4_D7_mod256 | 62 | **62** |
  | T5_D8_mod256 | 241 | **241** |
  | T6_D9_mod256 | 120 | **120** |
  | T7_D10_mod256 | 177 | **177** |
  | T8_D20_mod256 | 233 | **233** |
  | T9_sum_1_10_mod256 | 153 | **153** |
- **可用**：dd: [i64; 21]（重复字面量）；dd[0]=1、dd[1]=0；n=2..20：dd[n]=(n−1)*(dd[n−1]+dd[n−2])；D3=2、D4=9、D5=44、D6=265、D7=1854→62、D8=14833→241、D9=133496→120、D10=1334961→177、D20=895014631192902121→233；1..10 和 1485465→153。
- **注意**：仅 D(0..20)（D20 在 i64 内）；>255 取 %256（探针已显式 %256）；不证明递推数学；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r467` + MD `批 396`；行数 129 不变；`miscompile_probes` 412→**413/413**；tests 2338→**2339**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~23:10 查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；**R22、R28 failure**（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；**failure 保留、不 rerun**）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B24 clean 0/32（B23 clean 0/40）；不称 clean**。
- **下一步**：B24-R33（批 397）起直至 40/40；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
