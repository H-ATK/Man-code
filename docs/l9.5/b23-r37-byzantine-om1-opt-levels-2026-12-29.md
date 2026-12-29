# B23-R37（B23 第三十七轮；GAP-25 / GL-11j 批 361）——**拜占庭将军 OM(1) 口头消息/多数表决（4 将 1 叛、转发值、maj3、忠实一致）4 O 级**（9 形状）；`miscompile_probes` 378/378；tests 2304；**B23 37/40**——2026-12-29

> **状态（B23-R37，2026-12-29）**：**B23 第三十七轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ R14 起恢复自动续轮**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~22:40，runs 2655–2694）：B23 R1–R13、R15、R17 success（15）；R16、R18–R21、R23–R29 in_progress（12）；R22 failure（run 2687，windows-latest 的 LLVM/QEMU 设置步失败；另 3 job success；tests skipped；failure 保留不 rerun）；R14 无独立 run（Lead D461 [skip ci]）；R30 待跑；B22 窗口 R29–R40 success（12）；B21 success 40（前次）**；clean 0/37（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 361：拜占庭将军 OM(1)）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r37/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r37_byzantine_om1_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_A_d1 | 1 | **1** |
  | T2_A_d2 | 0 | **0** |
  | T3_A_d3 | 1 | **1** |
  | T4_A_loyal_agree | 1 | **1** |
  | T5_A_all_agree | 0 | **0** |
  | T6_B_d1 | 1 | **1** |
  | T7_B_d2 | 1 | **1** |
  | T8_B_d3 | 1 | **1** |
  | T9_B_all_agree | 1 | **1** |
- **可用**：`maj3(a,b,c)`：`a+b+c>=2 → 1 else 0`；场景 A：v=[1,1,1]（指挥官发值），`ra[6]`=向 L1 报的(L2=0,L3=1)与向 L3 报的(L1=1,L2=0)；L1=maj3(1,0,1)=1；L3=maj3(1,1,0)=1；L2 叛官自定 d=0；忠实一致 (d1==d3)=1；全体一致 0。场景 B：v=[1,0,1]（指挥官叛），全忠互报各自 v：bd1=maj3(1,0,1)=1、bd2=maj3(0,1,1)=1、bd3=maj3(1,1,0)=1 → 全体一致 1。
- **注意**：仅 4 将 1 叛/OM(1)/二值；未测 OM(m>1)/签名消息/多轮/一般 n；traitor 决策直接设 0；非完整 BFT 实现；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r432` + MD `批 361`；行数 129 不变；`miscompile_probes` 377→**378/378**；tests 2303→**2304**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~22:40 里程碑查询）/ 门 / 锁
- **CI 查询（~22:40，runs 2655–2694）**：B23 **R1–R13、R15、R17 success（15）**；**R16、R18–R21、R23–R29 in_progress（12）**；**R22 failure（run 2687，commit 8d61459f）**——windows-latest job 在 **“LLVM 23.1.7 + QEMU (Windows test oracle)”设置步失败**，该 job Format/Clippy/Tests 被 skipped；其余 3 job success → **非测试断言失败（工具链/环境设置步）**；**failure 保留、不 rerun（按规则）**；R14 无独立 run（Lead D461 [skip ci]）；B22 窗口 R29–R40 success（12；B22 全 40 success）；B21 R1–R40 success（40，前次）。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/37（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R38（批 362）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
