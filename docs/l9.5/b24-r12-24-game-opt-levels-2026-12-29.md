# B24-R12（B24 第十二轮；GAP-25 / GL-11j 批 376）——**24 点游戏（有理数四则/5 种括号形状/4! 排列×64 运算枚举/除零跳过）4 O 级**（9 形状）；`miscompile_probes` 393/393；tests 2319；**B24 12/40**——2026-12-29

> **状态（B24-R12，2026-12-29）**：**B24 第十二轮**（外部主线 AI 唯一 core writer，D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success 23；R26、R27、R29–R39 in_progress 13；**R22、R28 failure（windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；保留不 rerun）**；R14 无独立 run；R40 待跑；clean 0/12（B24；锁 busy 全量门未跑）；B23 clean 0/40；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 376：24 点游戏）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b24r12/`（9 `.man` + README）；新测试 `miscompile_probes::b24_r12_24_game_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；各数集解计数：
  | 用例 | 数集 | run |
  |---|---|---|
  | T1_cnt_3388 | [3,3,8,8] | **4** |
  | T2_cnt_1234 | [1,2,3,4] | **242** |
  | T3_cnt_5555 | [5,5,5,5] | **24** |
  | T4_cnt_2346 | [2,3,4,6] | **100** |
  | T5_cnt_7733 | [7,7,3,3] | **16** |
  | T6_cnt_1346 | [1,3,4,6] | **1** |
  | T7_cnt_1111 | [1,1,1,1] | **0** |
  | T8_cnt_9999 | [9,9,9,9] | **0** |
  | T9_total_mod256 | 六集总和 387%256 | **131** |
- **可用**：有理数用 (num,den) 不约分；`on(an,ad,bn,bd,o)`/`od(ad,bn,bd,o)`：o=0 +、1 −、2 ×、3 ÷；`count24(a,b,c,d)`：4! 排列（i,j,k,l 互异）× o1,o2,o3∈0..3 × 5 形状（((a b)c)d、(a(b c))d、(a b)(c d)、a((b c)d)、a(b(c d))）；除法前检查除数分子 !=0（否则跳过该分支）；计数 z 满足 `zn==24*zd`；c1..c8；tot=(c1..c6)%256。
- **注意**：仅 8 组 4 数/整数输入；分数不约分（i64 安全范围内）；解计数含排列/形状重复（按枚举定义）故与“独立解”不同；未测浮点/负数/零输入；输入写死；exit code 低 8 位。
- **教训**：`od` 曾声明未用参数 an → W-UNUSED-VARIABLE（stderr 非空）；删去未用形参后 stderr 空。
- **矩阵**：JSON `summary.r447` + MD `批 376`；行数 129 不变；`miscompile_probes` 392→**393/393**；tests 2318→**2319**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~23:10 查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；**R22、R28 failure**（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；**failure 保留、不 rerun**）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B24 clean 0/12（B23 clean 0/40）；不称 clean**。
- **下一步**：B24-R13（批 377）起直至 40/40；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
