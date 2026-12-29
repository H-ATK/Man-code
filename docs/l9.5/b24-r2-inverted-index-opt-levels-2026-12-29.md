# B24-R2（B24 第二轮；GAP-25 / GL-11j 批 366）——**倒排索引（词项/文档位掩码 posting/AND 查询/首命中/popcount）4 O 级**（9 形状）；`miscompile_probes` 383/383；tests 2309；**B24 2/40**——2026-12-29

> **状态（B24-R2，2026-12-29）**：**B24 第二轮**（外部主线 AI 唯一 core writer，D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success 23；R26、R27、R29–R39 in_progress 13；**R22、R28 failure（windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；保留不 rerun）**；R14 无独立 run；R40 待跑；clean 0/2（B24；锁 busy 全量门未跑）；B23 clean 0/40；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 366：倒排索引）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b24r2/`（9 `.man` + README）；新测试 `miscompile_probes::b24_r2_inverted_index_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；D0="the cat sat"、D1="the dog sat"、D2="cat and dog"：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_terms | 5 | **5** |
  | T2_docs | 3 | **3** |
  | T3_post_cat | 2 | **2** |
  | T4_post_the | 2 | **2** |
  | T5_and_cat_dog | 1 | **1** |
  | T6_and_the_sat | 2 | **2** |
  | T7_and_cat_sat | 1 | **1** |
  | T8_first_post_cat | 0 | **0** |
  | T9_total_postings | 9 | **9** |
- **可用**：词项位掩码 `masks[5]`=[3(the),5(cat),3(sat),6(dog),4(and)]；`pc(m)` 循环 `m%2` 计数后 `m/=2`；AND 查询 = `pc(m1 & m2)`；`firstbit(m)` 按位找首个 1（乘 2 累 `1<<i`）；总 posting = Σ pc。
- **注意**：仅 3 文档 5 词项；位掩码限 ≤64 文档；未测分词/停用词/stemming/TF-IDF/OR 查询/排序；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r437` + MD `批 366`；行数 129 不变；`miscompile_probes` 382→**383/383**；tests 2308→**2309**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~23:10 查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；**R22、R28 failure**（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；**failure 保留、不 rerun**）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B24 clean 0/2（B23 clean 0/40）；不称 clean**。
- **下一步**：B24-R3（批 367）起直至 40/40；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
