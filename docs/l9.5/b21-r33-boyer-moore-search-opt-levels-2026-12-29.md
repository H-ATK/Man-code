# B21-R33（B21 第三十三轮；GAP-25 / GL-11j 批 277）——**Boyer-Moore 字符串搜索 4 O 级**（9 形状：命中/未命中/首/尾/模式过长/末次出现/缺席/非重叠计数/比较次数）；`miscompile_probes` 294/294；tests 2220；B21 33/40——2026-12-29

> **状态（B21-R33，2026-12-29）**：**B21 第三十三轮**（外部主线 AI 接回唯一 core writer，D459/D460）；B20 40/40 收口 `c933bed3`；**CI：B21 success 14 轮（R1–R14）**；clean 0/33（锁 busy、全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 277：Boyer-Moore 搜索）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b21r33/`（9 `.man` + README）；新测试 `miscompile_probes::b21_r33_boyer_moore_search_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_found | `bm("xxabcxx","abc")+1` → 索引 2+1 | **3** |
  | T2_not_found | `bm("xabx","abc")+1` → -1+1 | **0** |
  | T3_found_start | `bm("abc","ab")+1` | **1** |
  | T4_found_end | `bm("abc","bc")+1` | **2** |
  | T5_pattern_longer | `bm("abc","abcd")+1` | **0** |
  | T6_last_occ | `last_in("abac",'a')+1` | **3** |
  | T7_last_occ_absent | `last_in("abc",'z')+1` | **0** |
  | T8_count_pattern | `bm_count("aaaa","aa")` 非重叠 | **2** |
  | T9_comparisons | 字符比较次数 | **4** |
- **可用**：`char_at(s, idx)`（`string_remove` 顺序丢弃 + `skip` 累加避免 W-UNUSED-VARIABLE）；`last_in(p, ch)` 末次出现；`bm` 从右向左比较 + 坏字符位移 `shift += max(1, j - last)`；`bm_count` 非重叠计数；`idx+1` 编码避免负退出码。
- **注意**：未建 256 项坏字符表（`last_in` 现算，小串）；仅 ASCII 小写；未测好后缀规则；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r348` + MD `批 277`；行数 129 不变；`miscompile_probes` 293→**294/294**；tests 2219→**2220**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 13:08`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**B21 success 14 轮（R1–R14）**；R15–R32 待回填；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B21 clean 0/33；不称 clean**。
- **下一步**：B21-R34（批 278）起继续；B21 40/40 后不停、自动开 B22 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
