# B25-R28（B25 第二十八轮；GAP-25 / GL-11j 批 432）——**威尔逊定理验算（(n−1)! mod n：素数为 n−1、合数不为 n−1；逐 i 乘模；n=4/5/6/7/8/9/11/13/17）4 O 级**（9 形状）；`miscompile_probes` 449/449；tests 2375；**B25 28/40**——2026-12-30

> **状态（B25-R28，2026-12-30）**：**B25 第二十八轮**（外部主线 AI 唯一 core writer，D459/D460；B24 40/40 收口 `17a52a76`/终稿 `b24-final-2026-12-30.md` 后不停自动开 B25）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 里程碑查询（~01:40）：B24 success 18；failure 2（R6/R7 windows 设置步，保留不 rerun）；in_progress 15；queued 5；B24 clean 0/40；B25 clean 0/28（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 432：威尔逊定理验算）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b25r28/`（9 `.man` + README）；新测试 `miscompile_probes::b25_r28_wilson_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_w_4 | 2 | **2** |
  | T2_w_5 | 4 | **4** |
  | T3_w_6 | 0 | **0** |
  | T4_w_7 | 6 | **6** |
  | T5_w_8 | 0 | **0** |
  | T6_w_9 | 0 | **0** |
  | T7_w_11 | 10 | **10** |
  | T8_w_13 | 12 | **12** |
  | T9_w_17 | 16 | **16** |
- **可用**：`wmod(n)`：f=1、i=1；while i<n：f=f·i%n；i++；数据：4→2、5→4、6→0、7→6、8→0、9→0、10→0、11→10、12→0、13→12、17→16、19→18（素数 (n−1)!≡n−1；合数多为 0 或非 n−1，如 4→2）。
- **注意**：仅 n≤19；未测大 n/威尔逊定理逆命题/伪素；不证明定理；输入写死；exit code 低 8 位（≤18）。
- **矩阵**：JSON `summary.r503` + MD `批 432`；行数 129 不变；`miscompile_probes` 448→**449/449**；tests 2374→**2375**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~01:40 里程碑查询）/ 门 / 锁
- **CI 查询（~01:40）**：B24 success 18；**failure 2**（R6 run2711、R7 run2712；windows-latest LLVM/QEMU 设置步；非测试断言；**保留、不 rerun**）；in_progress 15；queued 5；B25 R1–R28 run 待生成/排队。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/28（B24 clean 0/40）；不称 clean**。
- **下一步**：B25-R29（批 433）起直至 40/40；B25 40/40 后不停、自动开 B26 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
