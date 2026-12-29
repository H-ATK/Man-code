# B25-R24（B25 第二十四轮；GAP-25 / GL-11j 批 428）——**干支/生肖（天干 10、地支 12、生肖 12、六十甲子 60：索引=(year−4) mod 10/12/60）4 O 级**（9 形状）；`miscompile_probes` 445/445；tests 2371；**B25 24/40**——2026-12-30

> **状态（B25-R24，2026-12-30）**：**B25 第二十四轮**（外部主线 AI 唯一 core writer，D459/D460；B24 40/40 收口 `17a52a76`/终稿 `b24-final-2026-12-30.md` 后不停自动开 B25）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 里程碑查询（~01:40）：B24 success 18；failure 2（R6/R7 windows 设置步，保留不 rerun）；in_progress 15；queued 5；B24 clean 0/40；B25 clean 0/24（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 428：干支/生肖）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b25r24/`（9 `.man` + README）；新测试 `miscompile_probes::b25_r24_ganzhi_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_stem_2024 | 0 | **0** |
  | T2_branch_2024 | 4 | **4** |
  | T3_zodiac_2024 | 4 | **4** |
  | T4_stem_2000 | 6 | **6** |
  | T5_branch_2000 | 4 | **4** |
  | T6_stem_2026 | 2 | **2** |
  | T7_branch_2026 | 6 | **6** |
  | T8_sexagenary_2024 | 40 | **40** |
  | T9_sexagenary_2000 | 16 | **16** |
- **可用**：stem(y)=(y−4)%10（0=甲…9=癸）；branch(y)=(y−4)%12（0=子…11=亥；生肖同索引 0=鼠…11=猪）；sexa(y)=(y−4)%60（0=甲子）；数据：1984→(0,0,0) 甲子；2000→(6,4,16) 庚辰；2024→(0,4,40) 甲辰/龙；2026→(2,6,42) 丙午；1900→(6,0,36)；2044→(0,0,0)。
- **注意**：仅公历年份→索引（post-4 CE 约定）；未测农历年界/月日/八字；不证明历法；输入写死；exit code 低 8 位（≤40）。
- **矩阵**：JSON `summary.r499` + MD `批 428`；行数 129 不变；`miscompile_probes` 444→**445/445**；tests 2370→**2371**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~01:40 里程碑查询）/ 门 / 锁
- **CI 查询（~01:40）**：B24 success 18；**failure 2**（R6 run2711、R7 run2712；windows-latest LLVM/QEMU 设置步；非测试断言；**保留、不 rerun**）；in_progress 15；queued 5；B25 R1–R24 run 待生成/排队。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/24（B24 clean 0/40）；不称 clean**。
- **下一步**：B25-R25（批 429）起直至 40/40；B25 40/40 后不停、自动开 B26 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
