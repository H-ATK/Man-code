# B25-R11（B25 第十一轮；GAP-25 / GL-11j 批 415）——**Farey 序列（F_n；下一项 k=(n+b)/d、新项 (k·c−a, k·d−b)；邻项 bc−ad=1 计数；长度/分母和/分子和/偶分母计数）4 O 级**（9 形状）；`miscompile_probes` 432/432；tests 2358；**B25 11/40**——2026-12-30

> **状态（B25-R11，2026-12-30）**：**B25 第十一轮**（外部主线 AI 唯一 core writer，D459/D460；B24 40/40 收口 `17a52a76`/终稿 `b24-final-2026-12-30.md` 后不停自动开 B25）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 里程碑查询（~01:40）：B24 success 18；failure 2（R6/R7 windows 设置步，保留不 rerun）；in_progress 15；queued 5；B24 clean 0/40；B25 clean 0/11（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 415：Farey 序列）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b25r11/`（9 `.man` + README）；新测试 `miscompile_probes::b25_r11_farey_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_len_F5 | 11 | **11** |
  | T2_len_F10 | 33 | **33** |
  | T3_len_F20 | 129 | **129** |
  | T4_len_F100_mod256 | 229 | **229** |
  | T5_sumden_F10_mod256 | 218 | **218** |
  | T6_sumnum_F10_mod256 | 109 | **109** |
  | T7_pairs_F10 | 32 | **32** |
  | T8_even_den_F10 | 13 | **13** |
  | T9_even_den_F20 | 45 | **45** |
- **可用**：Farey 迭代：a=0,b=1,c=1,d=n；while c≤n：统计（pairs 判 c·b−a·d==1；cnt++；sd+=d；sn+=c；d 偶→ev++）；k=(n+b)/d；na=c、nb=d；c=k·c−a；d=k·d−b；a=na、b=nb；数组 [i64;4] 存各 n 统计；数据：|F5|=11、|F10|=33、|F20|=129、|F100|=3045→229；F10 分母和 218、分子和 109、pairs 32、偶分母 13；F20 偶分母 45。
- **注意**：仅 n∈{5,10,20,100}；未测中位分数生成/大 n；不证明 Farey 性质；输入写死；exit code 低 8 位（值 ≤229）。
- **矩阵**：JSON `summary.r486` + MD `批 415`；行数 129 不变；`miscompile_probes` 431→**432/432**；tests 2357→**2358**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~01:40 里程碑查询）/ 门 / 锁
- **CI 查询（~01:40）**：B24 success 18；**failure 2**（R6 run2711、R7 run2712；windows-latest LLVM/QEMU 设置步；非测试断言；**保留、不 rerun**）；in_progress 15；queued 5；B25 R1–R11 run 待生成/排队。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/11（B24 clean 0/40）；不称 clean**。
- **下一步**：B25-R12（批 416）起直至 40/40；B25 40/40 后不停、自动开 B26 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
