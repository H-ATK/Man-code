# B24-R27（B24 第二十七轮；GAP-25 / GL-11j 批 391）——**CSMA/CD 二进制指数退避（冲突数 c→K∈[0,2^min(c,10)−1]/LCG 取随机槽/上限 10 截断）4 O 级**（9 形状）；`miscompile_probes` 408/408；tests 2334；**B24 27/40**——2026-12-30

> **状态（B24-R27，2026-12-30）**：**B24 第二十七轮**（外部主线 AI 唯一 core writer，D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success 23；R26、R27、R29–R39 in_progress 13；**R22、R28 failure（windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；保留不 rerun）**；R14 无独立 run；R40 待跑；clean 0/27（B24；锁 busy 全量门未跑）；B23 clean 0/40；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 391：CSMA/CD 二进制指数退避）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b24r27/`（9 `.man` + README）；新测试 `miscompile_probes::b24_r27_csmacd_backoff_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_bo_c1 | 0 | **0** |
  | T2_bo_c2 | 3 | **3** |
  | T3_bo_c3 | 4 | **4** |
  | T4_bo_c4 | 5 | **5** |
  | T5_bo_c5 | 10 | **10** |
  | T6_bo_c6 | 59 | **59** |
  | T7_bo_c7 | 24 | **24** |
  | T8_bo_c8 | 113 | **113** |
  | T9_bo_c11_cap | 196 | **196** |
- **可用**：pw=[2,4,…,1024]；seed=12345；c=1..11：`seed=(seed*1103515245+12345)%2^31`；cap=min(c,10)；bo[c]=seed%pw[cap−1]；c=1..8 → 0,3,4,5,10,59,24,113；c=11 → 196（截断到 2^10）。
- **注意**：仅确定性 LCG 模拟 11 次冲突/单站；未测真实介质/多站竞争/16 次上限丢弃/时隙时间；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r462` + MD `批 391`；行数 129 不变；`miscompile_probes` 407→**408/408**；tests 2333→**2334**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~23:10 查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；**R22、R28 failure**（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；**failure 保留、不 rerun**）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B24 clean 0/27（B23 clean 0/40）；不称 clean**。
- **下一步**：B24-R28（批 392）起直至 40/40；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
