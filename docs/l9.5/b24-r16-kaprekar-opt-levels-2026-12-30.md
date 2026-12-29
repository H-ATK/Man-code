# B24-R16（B24 第十六轮；GAP-25 / GL-11j 批 380）——**卡布列克常数 6174（4 位数字降/升序相减/冒泡排序/步数/全 4 位数可达统计）4 O 级**（9 形状）；`miscompile_probes` 397/397；tests 2323；**B24 16/40**——2026-12-30

> **状态（B24-R16，2026-12-30）**：**B24 第十六轮**（外部主线 AI 唯一 core writer，D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success 23；R26、R27、R29–R39 in_progress 13；**R22、R28 failure（windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；保留不 rerun）**；R14 无独立 run；R40 待跑；clean 0/16（B24；锁 busy 全量门未跑）；B23 clean 0/40；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 380：卡布列克常数 6174）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b24r16/`（9 `.man` + README）；新测试 `miscompile_probes::b24_r16_kaprekar_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_steps_3524 | 3 | **3** |
  | T2_steps_2111 | 5 | **5** |
  | T3_steps_6174 | 0 | **0** |
  | T4_steps_1000 | 5 | **5** |
  | T5_steps_9831 | 7 | **7** |
  | T6_reach_1111 | 0 | **0** |
  | T7_max_steps | 7 | **7** |
  | T8_reach_count | 31 | **31** |
  | T9_steps_2005 | 7 | **7** |
- **可用**：`knext(n)`：4 位数拆 ds[4] → 冒泡升序 → asc/desc → desc−asc（含 1000→0999 前导零自然处理）；`ksteps(n)`：`while n!=6174 && c<20`：n=knext(n)、c++；到 6174 返 c 否则 −1；`kreach`：ksteps≥0→1 否则 0；全 4 位数 1000..9999 统计：mx=7、可达 cnt=8991；T8 返 `cnt%256=31`（exit code 低 8 位）；1111 不入 6174 → reach 0。
- **注意**：仅 4 位数/十进制/步数上限 20；未测 3 位/更多位/任意 k；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r451` + MD `批 380`；行数 129 不变；`miscompile_probes` 396→**397/397**；tests 2322→**2323**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~23:10 查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；**R22、R28 failure**（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；**failure 保留、不 rerun**）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B24 clean 0/16（B23 clean 0/40）；不称 clean**。
- **下一步**：B24-R17（批 381）起直至 40/40；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
