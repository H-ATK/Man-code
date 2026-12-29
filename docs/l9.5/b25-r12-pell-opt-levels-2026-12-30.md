# B25-R12（B25 第十二轮；GAP-25 / GL-11j 批 416）——**Pell 方程 x²−D·y²=1 最小解 x（y 从 1 递增；isqrt(Newton) 判平方；返回最小正整数解 x）4 O 级**（9 形状）；`miscompile_probes` 433/433；tests 2359；**B25 12/40**——2026-12-30

> **状态（B25-R12，2026-12-30）**：**B25 第十二轮**（外部主线 AI 唯一 core writer，D459/D460；B24 40/40 收口 `17a52a76`/终稿 `b24-final-2026-12-30.md` 后不停自动开 B25）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 里程碑查询（~01:40）：B24 success 18；failure 2（R6/R7 windows 设置步，保留不 rerun）；in_progress 15；queued 5；B24 clean 0/40；B25 clean 0/12（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 416：Pell 方程最小解）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b25r12/`（9 `.man` + README）；新测试 `miscompile_probes::b25_r12_pell_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_pell_x_2 | 3 | **3** |
  | T2_pell_x_3 | 2 | **2** |
  | T3_pell_x_5 | 9 | **9** |
  | T4_pell_x_6 | 5 | **5** |
  | T5_pell_x_7 | 8 | **8** |
  | T6_pell_x_10 | 19 | **19** |
  | T7_pell_x_11 | 10 | **10** |
  | T8_pell_x_12 | 7 | **7**（见瞬态） |
  | T9_pell_x_14 | 15 | **15** |
- **可用**：isqrt 整数牛顿；`pell_x(d)`：y=1 起 x2=d·y·y+1、x=isqrt(x2)；x·x==x2 → 返回 x；y<1000 上限否则 −1；D=2→3、3→2、5→9、6→5、7→8、10→19、11→10、12→7、14→15。
- **瞬态（如实记）**：首次批量跑探针时 `T8_pell_x_12` 的 **`-O0` 一次返回 1**（其余 O 级 7）；随后单独重跑 `-O0` **10/10 次 = 7**（`-O2` 5/5 = 7），定向 cargo 测试 4 O 级通过。未定位原因（疑进程/临时目录瞬态，非确定性差异）；**不称 clean/安全**，已记 P-784；若复现再报 Lead。
- **注意**：仅 D∈{2,3,5,6,7,10,11,12,14}（小 D）；未测大 D/非平方 D 全解/Pell 递推；不证明理论；输入写死；exit code 低 8 位（值 ≤19）。
- **矩阵**：JSON `summary.r487` + MD `批 416`；行数 129 不变；`miscompile_probes` 432→**433/433**；tests 2358→**2359**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~01:40 里程碑查询）/ 门 / 锁
- **CI 查询（~01:40）**：B24 success 18；**failure 2**（R6 run2711、R7 run2712；windows-latest LLVM/QEMU 设置步；非测试断言；**保留、不 rerun**）；in_progress 15；queued 5；B25 R1–R12 run 待生成/排队。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/12（B24 clean 0/40）；不称 clean**。
- **下一步**：B25-R13（批 417）起直至 40/40；B25 40/40 后不停、自动开 B26 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
