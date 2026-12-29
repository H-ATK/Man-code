# B24-R9（B24 第九轮；GAP-25 / GL-11j 批 373）——**海明码 Hamming(7,4)（偶校验 p1/p2/p4/编码 7 位/校验子/单比特纠错/解码）4 O 级**（9 形状）；`miscompile_probes` 390/390；tests 2316；**B24 9/40**——2026-12-29

> **状态（B24-R9，2026-12-29）**：**B24 第九轮**（外部主线 AI 唯一 core writer，D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success 23；R26、R27、R29–R39 in_progress 13；**R22、R28 failure（windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；保留不 rerun）**；R14 无独立 run；R40 待跑；clean 0/9（B24；锁 busy 全量门未跑）；B23 clean 0/40；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 373：海明码 Hamming(7,4)）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b24r9/`（9 `.man` + README）；新测试 `miscompile_probes::b24_r9_hamming_code_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；数据 1011：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_code | 51 | **51** |
  | T2_p1 | 0 | **0** |
  | T3_p2 | 1 | **1** |
  | T4_p4 | 0 | **0** |
  | T5_syn_flip5 | 5 | **5** |
  | T6_corrected | 51 | **51** |
  | T7_data | 11 | **11** |
  | T8_syn_none | 0 | **0** |
  | T9_detected | 1 | **1** |
- **可用**：`syn(c)`：s1=(c1+c3+c5+c7)%2、s2=(c2+c3+c6+c7)%2、s4=(c4+c5+c6+c7)%2 → s1+2s2+4s4；`val(c)` c[1]为 MSB；d=[1,0,1,1]；p1=(d1+d2+d4)%2、p2=(d1+d3+d4)%2、p4=(d2+d3+d4)%2；c=[_,p1,p2,d1,p4,d2,d3,d4]；码字 51；flip c[5] → syn=5 → 翻转 c2[5] 复原 → corr=51；data=8c3+4c5+2c6+c7=11；无错 syn=0；detected（syn≠0）=1。
- **注意**：仅 (7,4)/偶校验/单比特错/1 组数据；未测双比特错/扩展海明/交织/多组；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r444` + MD `批 373`；行数 129 不变；`miscompile_probes` 389→**390/390**；tests 2315→**2316**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~23:10 查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；**R22、R28 failure**（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；**failure 保留、不 rerun**）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B24 clean 0/9（B23 clean 0/40）；不称 clean**。
- **下一步**：B24-R10（批 374）起直至 40/40；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
