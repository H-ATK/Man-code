# B24-R1（B24 第一轮；GAP-25 / GL-11j 批 365）——**Myers diff（最短编辑脚本 SES/对角线 V 数组/蛇形前进/DP 对照）4 O 级**（9 形状）；`miscompile_probes` 382/382；tests 2308；**B24 1/40**——2026-12-29

> **状态（B24-R1，2026-12-29）**：**B24 第一轮**（外部主线 AI 唯一 core writer，D459/D460；**B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24**）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success 23；R26、R27、R29–R39 in_progress 13；**R22、R28 failure（windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；保留不 rerun）**；R14 无独立 run；R40 待跑；clean 0/1（B24；锁 busy 全量门未跑）；B23 clean 0/40；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 365：Myers diff）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b24r1/`（9 `.man` + README）；新测试 `miscompile_probes::b24_r1_myers_diff_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；A="ABCABBA"(7)、B="CBABAC"(6)：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_D | 5 | **5** |
  | T2_lenA | 7 | **7** |
  | T3_lenB | 6 | **6** |
  | T4_matches | 4 | **4** |
  | T5_dp_edit | 4 | **4** |
  | T6_v_d1_k1 | 1 | **1** |
  | T7_v_d2_k0 | 2 | **2** |
  | T8_v_d3_k1 | 5 | **5** |
  | T9_v_d2_k2 | 3 | **3** |
- **可用**：A/B 字符码数组；`v[41]`、`off=20`；d=0..13、k=−d..d 步 2：`k==−d || (k!=d && v[off+k−1]<v[off+k+1])` → `x=v[off+k+1]` 否则 `x=v[off+k−1]+1`；`y=x−k`；蛇形前进 `while x<na && y<nb && a[x]==b[y]`；`v[off+k]=x`；到 `x>=na && y>=nb` → dd=d；快照 s1..s4；另 7×6 DP（substitution 代价 1）编辑距离对照 = 4（Myers SES 只数插入/删除 = 5；matches=(7+6−5)/2=4）。
- **注意**：仅 1 组字符串（Myers 论文例）；未测回溯生成脚本/多解并列/大输入/线性空间变体；DP 代价=替换 1 与 Myers SES 定义不同属正常；输入写死；exit code 低 8 位。
- **瞬态**：首轮验证中 T3 的 -Os、T4 的 -O0 各出现一次 15s 超时（系统负载）；复测 4 级全通过（T4 -O0 9.1s）；非稳定失败。
- **矩阵**：JSON `summary.r436` + MD `批 365`；行数 129 不变；`miscompile_probes` 381→**382/382**；tests 2307→**2308**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~23:10 查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；**R22、R28 failure**（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；**failure 保留、不 rerun**）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B24 clean 0/1（B23 clean 0/40）；不称 clean**。
- **下一步**：B24-R2（批 366）起直至 40/40；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
