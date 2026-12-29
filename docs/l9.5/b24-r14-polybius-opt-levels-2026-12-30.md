# B24-R14（B24 第十四轮；GAP-25 / GL-11j 批 378）——**波利比奥斯方阵（5×5 I/J 合并坐标/行列数字对/解码查表/往返）4 O 级**（9 形状）；`miscompile_probes` 395/395；tests 2321；**B24 14/40**——2026-12-30

> **状态（B24-R14，2026-12-30）**：**B24 第十四轮**（外部主线 AI 唯一 core writer，D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success 23；R26、R27、R29–R39 in_progress 13；**R22、R28 failure（windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；保留不 rerun）**；R14 无独立 run；R40 待跑；clean 0/14（B24；锁 busy 全量门未跑）；B23 clean 0/40；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 378：波利比奥斯方阵）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b24r14/`（9 `.man` + README）；新测试 `miscompile_probes::b24_r14_polybius_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；"HELLO" → 23 15 31 31 34：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_len | 10 | **10** |
  | T2_d0 | 2 | **2** |
  | T3_d1 | 3 | **3** |
  | T4_d2 | 1 | **1** |
  | T5_d3 | 5 | **5** |
  | T6_sum | 26 | **26** |
  | T7_pair0 | 23 | **23** |
  | T8_last_pair | 34 | **34** |
  | T9_roundtrip | 1 | **1** |
- **可用**：25 字母（去 J）方阵；`idx = c<=73 ? c−65 : c−66`；row=idx/5+1、col=idx%5+1 → digs[2i],digs[2i+1]；解码 idx2=(r−1)*5+(c−1)，`idx2<9 → 65+idx2 否则 66+idx2`；比 pt → ok；sm=26；pair0=digs0*10+digs1=23；plast=digs8*10+digs9=34。
- **注意**：仅 "HELLO"/5×5/J 合并一种变体；未测 6×6 数字/小写/非字母；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r449` + MD `批 378`；行数 129 不变；`miscompile_probes` 394→**395/395**；tests 2320→**2321**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~23:10 查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；**R22、R28 failure**（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；**failure 保留、不 rerun**）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B24 clean 0/14（B23 clean 0/40）；不称 clean**。
- **下一步**：B24-R15（批 379）起直至 40/40；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
