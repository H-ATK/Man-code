# B21-R25（B21 第二十五轮；GAP-25 / GL-11j 批 269）——**行级 diff（LCS/编辑脚本/增删/相似度）4 O 级**（9 形状：LCS 3/2、编辑脚本、新增、删除、相同、空→3、相似度、多重 LCS）；`miscompile_probes` 286/286；tests 2212；B21 25/40——2026-12-29

> **状态（B21-R25，2026-12-29）**：**B21 第二十五轮**（外部主线 AI 接回唯一 core writer，D459/D460）；B20 40/40 收口 `c933bed3`；**CI：B21 success 14 轮（R1–R14）**；clean 0/25（锁 busy、全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 269：行级 diff LCS）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b21r25/`（9 `.man` + README）；新测试 `miscompile_probes::b21_r25_line_diff_lcs_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_lcs_len | a=[1,2,3,4,5]，b=[1,3,5] → LCS 3 | **3** |
  | T2_lcs_len2 | a=[1,2,3,4,5]，b=[2,4,6] → LCS 2 | **2** |
  | T3_edit_script | a=[1,2,3]，b=[1,9,2,3]；n+m−2·LCS = 7−6 | **1** |
  | T4_added | b 中新增 = m−LCS = 4−3 | **1** |
  | T5_removed | a=[1,2,3,4]，b=[1,3] → n−LCS = 4−2 | **2** |
  | T6_identical | a==b=[1,2,3] → 6−2·3 | **0** |
  | T7_empty_a | a=[]，b=[1,2,3] → 3 | **3** |
  | T8_similarity | a=[1,2,3,4]，b=[1,3,5,7] → LCS2·100/(4+4) | **25** |
  | T9_lcs_multi | a=[1,2,3,2,4]，b=[2,3,2] → LCS 3 | **3** |
- **可用**：`[i64; 64]` 扁平 DP（8×8）+ `&[i64]` 数组 + 长度参数；`dp[(i*8+j) as usize]`；LCS 递推（相等→左上+1；否则 max(上,左)）；编辑脚本 `n+m−2·LCS`；相似度 `LCS*100/(n+m)` 整除。
- **注意**：行用整数 id 代替字符串；规模 ≤7 行；未测字符串行切分/Unicode/性能；输入写死。
- **矩阵**：JSON `summary.r340` + MD `批 269`；行数 129 不变；`miscompile_probes` 285→**286/286**；tests 2211→**2212**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 12:43`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**B21 success 14 轮（R1–R14）**；R15–R24 待回填；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B21 clean 0/25；不称 clean**。
- **下一步**：B21-R26（批 270）起继续；B21 40/40 后不停、自动开 B22 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
