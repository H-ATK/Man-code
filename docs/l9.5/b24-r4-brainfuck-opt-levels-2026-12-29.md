# B24-R4（B24 第四轮；GAP-25 / GL-11j 批 368）——**Brainfuck 解释器（tape/指针/+-/<>/[] 循环栈/匹配跳转/步数）4 O 级**（9 形状）；`miscompile_probes` 385/385；tests 2311；**B24 4/40**——2026-12-29

> **状态（B24-R4，2026-12-29）**：**B24 第四轮**（外部主线 AI 唯一 core writer，D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success 23；R26、R27、R29–R39 in_progress 13；**R22、R28 failure（windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；保留不 rerun）**；R14 无独立 run；R40 待跑；clean 0/4（B24；锁 busy 全量门未跑）；B23 clean 0/40；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 368：Brainfuck 解释器）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b24r4/`（9 `.man` + README）；新测试 `miscompile_probes::b24_r4_brainfuck_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；三程序 A="+++[>++++<-]>"、B="++++[>++<-]"、C="+[>+<-]>"：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_A_c1 | 12 | **12** |
  | T2_A_ptr | 1 | **1** |
  | T3_A_steps | 32 | **32** |
  | T4_A_len | 13 | **13** |
  | T5_B_c1 | 8 | **8** |
  | T6_B_steps | 33 | **33** |
  | T7_B_ptr | 0 | **0** |
  | T8_C_c1 | 1 | **1** |
  | T9_C_steps | 9 | **9** |
- **可用**：`bf(code, n) -> [steps, ptr, tape0, tape1]`；`tape[16]`；`stack[16]`+sp；字符码 `>`62 `<`60 `+`43 `-`45 `[`91 `]`93；`[` 零则向前数括号配对跳到 `]` 之后，非零压栈；`]` 弹栈 `ip=stack-1` 再 +1；`ip`/`steps<10000`；三程序（含嵌套循环 B）；返回 4 元组。
- **注意**：仅 3 个小程序（无 `.` 输出/`,` 输入）；tape 16 单元/栈 16；未测负指针/越界/大程序；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r439` + MD `批 368`；行数 129 不变；`miscompile_probes` 384→**385/385**；tests 2310→**2311**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~23:10 查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；**R22、R28 failure**（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；**failure 保留、不 rerun**）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B24 clean 0/4（B23 clean 0/40）；不称 clean**。
- **下一步**：B24-R5（批 369）起直至 40/40；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
