# B21-R34（B21 第三十四轮；GAP-25 / GL-11j 批 278）——**LFU 缓存淘汰 4 O 级**（9 形状：命中/未命中/最小频淘汰/淘汰顺序/频次递增/平局 LRU/命中计数/提升/淘汰数）；`miscompile_probes` 295/295；tests 2221；B21 34/40——2026-12-29

> **状态（B21-R34，2026-12-29）**：**B21 第三十四轮**（外部主线 AI 接回唯一 core writer，D459/D460）；B20 40/40 收口 `c933bed3`；**CI：B21 success 14 轮（R1–R14）**；clean 0/34（锁 busy、全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 278：LFU 缓存淘汰）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b21r34/`（9 `.man` + README）；新测试 `miscompile_probes::b21_r34_lfu_cache_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_hit | cap2 put1,put2,get1 → hits | **1** |
  | T2_miss | get9 → hits | **0** |
  | T3_evict_minfreq | put1,put2,get1,put3 → 淘汰 2 | **2** |
  | T4_evict_order | put1..put4 → 淘汰 1+2 | **3** |
  | T5_freq_inc | get1 两次 → freq[1] | **2** |
  | T6_tie_break | 1:2 次、2:1 次 → 淘汰 2 | **2** |
  | T7_hit_count | cap3 … get1,get2 → hits | **2** |
  | T8_promote | get2×2 后 put3 → 淘汰 1 | **1** |
  | T9_evict_count | put1..put5 → 淘汰 3 次 | **3** |
- **可用**：`keys[8]`/`fr[8]`/`ts[8]`/`n`/`clock`/`hits`/`evicted`/`evsum`；put 查找+容量/淘汰；淘汰选 min freq，平局 min ts（LRU）；get 递增 fr 并写 ts；**Man 不允许裸 `{ }` 块**（用唯一变量名 `i0`,`i1`,`k0` 等区分每次操作，否则 E-RESOLVE-DUPLICATE）；所有 `let mut hits` 须被读取（无 get 用例在 return 里加 hits 防 W-UNUSED-VARIABLE）。
- **注意**：固定小容量 2/3；无并发/过期；未测 O(1) 频次桶实现（线性扫描）；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r349` + MD `批 278`；行数 129 不变；`miscompile_probes` 294→**295/295**；tests 2220→**2221**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 13:11`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**B21 success 14 轮（R1–R14）**；R15–R33 待回填；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B21 clean 0/34；不称 clean**。
- **下一步**：B21-R35（批 279）起继续；B21 40/40 后不停、自动开 B22 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
