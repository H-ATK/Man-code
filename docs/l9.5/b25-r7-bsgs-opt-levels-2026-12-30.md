# B25-R7（B25 第七轮；GAP-25 / GL-11j 批 411）——**离散对数 Baby-step giant-step（m=⌈√(p−1)⌉；baby 表 g^0..g^(m−1)；factor=g^(p−1−m)；γ=b·factor^j 匹配得 x=jm+k）4 O 级**（9 形状）；`miscompile_probes` 428/428；tests 2354；**B25 7/40**——2026-12-30

> **状态（B25-R7，2026-12-30）**：**B25 第七轮**（外部主线 AI 唯一 core writer，D459/D460；B24 40/40 收口 `17a52a76`/终稿 `b24-final-2026-12-30.md` 后不停自动开 B25）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 里程碑查询（~01:40）：B24 success 18；failure 2（R6/R7 windows 设置步，保留不 rerun）；in_progress 15；queued 5；B24 clean 0/40；B25 clean 0/7（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 411：离散对数 BSGS）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b25r7/`（9 `.man` + README）；新测试 `miscompile_probes::b25_r7_bsgs_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_dlog_4_5_23 | 4 | **4** |
  | T2_dlog_17_5_23 | 7 | **7** |
  | T3_dlog_11_5_23 | 9 | **9** |
  | T4_dlog_18_5_23 | 12 | **12** |
  | T5_dlog_3_5_23 | 16 | **16** |
  | T6_dlog_7_5_23 | 19 | **19** |
  | T7_dlog_12_5_23 | 20 | **20** |
  | T8_dlog_5_3_17 | 5 | **5** |
  | T9_dlog_2_3_17 | 14 | **14** |
- **可用**：powmod；`bsgs(g,b,p)`：m=1 起 while m²<p−1 m++；baby[16] 存 g^i（i=0..m−1）；factor=powmod(g,p−1−m,p)；γ=b%p；j=0..m：查 baby 得 k → 返回 j·m+k；γ=γ·factor%p；无解 −1；p=23,g=5：b=4→4、17→7、11→9、18→12、3→16、7→19、12→20；p=17,g=3：b=5→5、2→14。
- **注意**：仅所列 (g,b,p)（p∈{17,23}，g 为生成元）；未测非生成元/无解/大 p；不证明 BSGS 复杂度；输入写死；exit code 低 8 位（x≤20）。
- **矩阵**：JSON `summary.r482` + MD `批 411`；行数 129 不变；`miscompile_probes` 427→**428/428**；tests 2353→**2354**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~01:40 里程碑查询）/ 门 / 锁
- **CI 查询（~01:40）**：B24 success 18；**failure 2**（R6 run2711、R7 run2712；windows-latest LLVM/QEMU 设置步；非测试断言；**保留、不 rerun**）；in_progress 15；queued 5；B25 R1–R7 run 待生成/排队。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/7（B24 clean 0/40）；不称 clean**。
- **下一步**：B25-R8（批 412）起直至 40/40；B25 40/40 后不停、自动开 B26 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
