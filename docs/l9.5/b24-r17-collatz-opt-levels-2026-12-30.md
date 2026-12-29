# B24-R17（B24 第十七轮；GAP-25 / GL-11j 批 381）——**Collatz 角谷序列（3n+1/n/2 迭代/步数/峰值/模 256）4 O 级**（9 形状）；`miscompile_probes` 398/398；tests 2324；**B24 17/40**——2026-12-30

> **状态（B24-R17，2026-12-30）**：**B24 第十七轮**（外部主线 AI 唯一 core writer，D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success 23；R26、R27、R29–R39 in_progress 13；**R22、R28 failure（windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；保留不 rerun）**；R14 无独立 run；R40 待跑；clean 0/17（B24；锁 busy 全量门未跑）；B23 clean 0/40；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 381：Collatz 角谷序列）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b24r17/`（9 `.man` + README）；新测试 `miscompile_probes::b24_r17_collatz_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_steps_6 | 8 | **8** |
  | T2_steps_7 | 16 | **16** |
  | T3_steps_9 | 19 | **19** |
  | T4_steps_27 | 111 | **111** |
  | T5_peak_27_mod256 | 16 | **16** |
  | T6_steps_97 | 118 | **118** |
  | T7_steps_871 | 178 | **178** |
  | T8_steps_1 | 0 | **0** |
  | T9_peak_871_mod256 | 20 | **20** |
- **可用**：`csteps(n)`：`while n!=1`：偶数 n/=2，奇数 n=3n+1，c++；`cpeak(n)` 同循环记录 max；`cpeak(27)%256=9232%256=16`；`cpeak(871)%256=190996%256=20`；csteps(27)=111（经典）；1→0。
- **注意**：仅 8 个起点（≤871）；未测大数/不可达未证情形；非“证明 Collatz”；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r452` + MD `批 381`；行数 129 不变；`miscompile_probes` 397→**398/398**；tests 2323→**2324**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~23:10 查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；**R22、R28 failure**（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；**failure 保留、不 rerun**）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B24 clean 0/17（B23 clean 0/40）；不称 clean**。
- **下一步**：B24-R18（批 382）起直至 40/40；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
