# B24-R10（B24 第十轮 / **10/40 里程碑**；GAP-25 / GL-11j 批 374）——**康托展开 / 逆康托展开（4 元排列 rank 0..23；阶乘系数；选未用第 idx 个；全 24 往返）4 O 级**（9 形状）；`miscompile_probes` 391/391；tests 2317；**B24 10/40**——2026-12-29

> **状态（B24-R10，2026-12-29）**：**B24 第十轮 / 10/40 里程碑**（外部主线 AI 唯一 core writer，D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success 23；R26、R27、R29–R39 in_progress 13；**R22、R28 failure（windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；保留不 rerun）**；R14 无独立 run；R40 待跑；clean 0/10（B24；锁 busy 全量门未跑）；B23 clean 0/40；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 374：康托展开）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b24r10/`（9 `.man` + README）；新测试 `miscompile_probes::b24_r10_cantor_expansion_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_rank_3142 | 13 | **13** |
  | T2_rank_1234 | 0 | **0** |
  | T3_rank_4321 | 23 | **23** |
  | T4_unrank_13_0 | 3 | **3** |
  | T5_unrank_13_1 | 1 | **1** |
  | T6_unrank_13_2 | 4 | **4** |
  | T7_unrank_13_3 | 2 | **2** |
  | T8_rank_2413 | 10 | **10** |
  | T9_roundtrip | 1 | **1** |
- **可用**：`rank4(p)`：f=[6,2,1,1]；c_i=数右侧比 p[i] 小的个数；r+=c_i*f[i]；`unrank4(r)`：av=[1,2,3,4]、m=4；i=0..3：fct=f[i]、idx=r/fct、r%=fct、out[i]=av[idx]、左移删 av[idx]、m−−；全 24 个 r 做 rank(unrank(r))==r → ok=1。
- **注意**：仅 n=4（24 排列）；未测 n>4/大数/带重复元素/字典序第 k 个（只测一个 13）；输入写死；exit code 低 8 位。
- **里程碑**：B24 10/40（B24 R1–R10：Myers diff、倒排索引、时间轮、Brainfuck、仿射密码、下一个排列、栅栏密码、培根密码、海明码、康托展开）。
- **矩阵**：JSON `summary.r445` + MD `批 374`；行数 129 不变；`miscompile_probes` 390→**391/391**；tests 2316→**2317**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~23:10 查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；**R22、R28 failure**（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；**failure 保留、不 rerun**）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B24 clean 0/10（B23 clean 0/40）；不称 clean**。
- **下一步**：B24-R11（批 375）起直至 40/40；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
