# B25-R1（B25 第一轮；GAP-25 / GL-11j 批 405）——**阿克曼函数 A(m,n)（A(0,n)=n+1；A(m,0)=A(m−1,1)；A(m,n)=A(m−1,A(m,n−1))；递归）4 O 级**（9 形状）；`miscompile_probes` 422/422；tests 2348；**B25 1/40**——2026-12-30

> **状态（B25-R1，2026-12-30）**：**B25 第一轮**（外部主线 AI 唯一 core writer，D459/D460；**B24 40/40 收口 `17a52a76`/终稿 `b24-final-2026-12-30.md` 后不停自动开 B25**）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 里程碑查询（~01:40）：B24 success 18；failure 2（R6/R7 windows 设置步，保留不 rerun）；in_progress 15；queued 5；B25 R1 CI pending；B24 clean 0/40；B25 clean 0/1（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 405：阿克曼函数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b25r1/`（9 `.man` + README）；新测试 `miscompile_probes::b25_r1_ackermann_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_A1_1 | 3 | **3** |
  | T2_A2_2 | 7 | **7** |
  | T3_A2_3 | 9 | **9** |
  | T4_A3_0 | 5 | **5** |
  | T5_A3_1 | 13 | **13** |
  | T6_A3_2 | 29 | **29** |
  | T7_A3_3 | 61 | **61** |
  | T8_A3_4 | 125 | **125** |
  | T9_A3_5 | 253 | **253** |
- **可用**：递归 `ack(m,n)`：m==0 → n+1；n==0 → ack(m−1,1)；否则 ack(m−1, ack(m,n−1))；A(1,1)=3、A(2,2)=7、A(2,3)=9、A(3,0)=5、A(3,1)=13、A(3,2)=29、A(3,3)=61、A(3,4)=125、A(3,5)=253（=2^(5+3)−3）。
- **注意**：仅 m≤3、n≤5 的小参数（A(4,1)=65533 计算量过大未纳入本探针；递归深度约 5）；非证明 Ackermann 闭式；输入写死；exit code 低 8 位（≤255）。
- **矩阵**：JSON `summary.r476` + MD `批 405`；行数 129 不变；`miscompile_probes` 421→**422/422**；tests 2347→**2348**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。
- **B25 开批**：新台账 `docs/l9.5/mainline-40-rounds-2026-12-30-b25.md`（+ `.backup.md` + 仓外 `b25-work\ledger-backup.md`）。

## 2. CI（~01:40 里程碑查询）/ 门 / 锁
- **CI 查询（~01:40）**：B24 R1–R40 40 runs（2706–2745）：success 18（R1–R5、R8–R20）；**failure 2**（R6 run2711、R7 run2712；windows-latest LLVM/QEMU 设置步；另 3 job success；非测试断言；**保留、不 rerun**）；in_progress 15（R21–R35）；queued 5（R36–R40；R40 run2745）；B25 R1 run 待生成。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/1（B24 clean 0/40）；不称 clean**。
- **下一步**：B25-R2（批 406）起直至 40/40；B24 收口后不停；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
