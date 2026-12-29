# B21-R34 探针（GAP-25/GL-11j 批 278）：**LFU 缓存淘汰（命中/未命中/最小频淘汰/顺序/频次递增/平局 LRU/命中计数/提升/淘汰数）4 O 级**——hit 1；miss 0；淘汰 2；淘汰和 3；freq 2；平局淘汰 2；命中计数 2；提升后淘汰 1；淘汰数 3

> B21（2026-12-29；GL-11j/GAP-25 批 245 起；外部主线 AI 接回唯一 core writer D459/D460）；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_hit | cap2 put1,put2,get1 → hits | 1 |
| T2_miss | get9 → hits 0 | 0 |
| T3_evict_minfreq | put1,put2,get1,put3 → 淘汰 2 | 2 |
| T4_evict_order | put1..put4 → 淘汰 1+2 | 3 |
| T5_freq_inc | get1 两次 → freq[1]=2 | 2 |
| T6_tie_break | 1:2 次、2:1 次 → 淘汰 2 | 2 |
| T7_hit_count | cap3 … get1,get2 → hits 2 | 2 |
| T8_promote | get2×2 后 put3 → 淘汰 1 | 1 |
| T9_evict_count | put1..put5 → 淘汰 3 次 | 3 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`keys[8]`/`fr[8]`/`ts[8]`/`n`/`clock`/`hits`/`evicted`/`evsum`；put 查找+容量/淘汰；淘汰选 min freq，平局 min ts（LRU）；get 递增 fr 并写 ts；**Man 不允许裸 `{ }` 块**（用唯一变量名 `i0`,`i1`,`k0` 等区分每次操作，否则 E-RESOLVE-DUPLICATE）；所有 `let mut hits` 须被读取（在无 get 的用例 return 里加 hits 以防 W-UNUSED-VARIABLE）。
- **注意**：固定小容量 2/3；无并发/过期；未测 O(1) 频次桶实现（线性扫描）；输入写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
