# B18-R26 探针（GAP-25/GL-11j 批 153）：**HashMap 排序/去重/Top-K（词频/众数/键排序/两数和/最长连续序列）4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 153（错编译检测体系化；HashMap 排序/去重/Top-K（词频/众数/键排序/两数和/最长连续序列）4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| D1_word_count | 词频 [1,2,1,3,2,1]：c1*10+c3 | 31 |
| D2_dedup | HashMap 去重（len 前后比较）→ 4 | 4 |
| D3_max_freq | 最大频次（3 出现 3 次） | 3 |
| D4_majority | 众数 1（4 次）→ bk*10+bc | 14 |
| D5_top2_sum | Top-2 键和（3+1）→ 4 | 4 |
| D6_sort_keys | 键集 Vec + vec_sort：ks0*10+ks4=1*10+5 | 15 |
| D7_char_freq | 字符频次（`char as i64` 键；a=5） | 5 |
| D8_two_sum_hash | 两数和哈希（2+7=9）→ i*10+j=0*10+1 | 1 |
| D9_longest_consecutive | 最长连续序列 [100,4,200,1,3,2] → 4 | 4 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`HashMap<i64,i64>`：`hashmap_insert`/`hashmap_get`/`hashmap_contains`/`hashmap_len`/`hashmap_keys`/`hashmap_values`/`hashmap_remove`；**`hashmap_contains(m,k)` 先判存在再 `get`**（`hashmap_get` 缺键 = panic，旧已知）；去重：`hashmap_len` 前后比较；Top-2：keys 遍历 + best/second；键集 `Vec<i64>` + `vec_sort`；`char as i64` 作 HashMap 键（HashMap 仅支持 i64,i64）；`char as i64` 可用；两数和哈希（存 index+1 避开 0 哨兵）；最长连续序列（contains 邻居 + 扩张）
- **注意**：**`hashmap_get` 缺键 = panic（旧已知）** → 首版 5 形全 O 级 timeout；必须 `hashmap_contains` 或保证键存在；**`HashMap` 仅支持 `<i64,i64>`**（char 键 → E-UNSUPPORTED；`char as i64` 作键可行）；键序不保证（本批对 keys 显式 `vec_sort`；Top-2 只依赖计数，与键序无关）
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
