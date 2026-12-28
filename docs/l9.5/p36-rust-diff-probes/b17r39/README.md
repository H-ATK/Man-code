# B17-R39 探针（GAP-25/GL-11j 批 127）：**HashMap 算法（频次统计/更新/删除/keys/entries/长度/包含/get_or_insert）4 O 级**——[1,2,2,3,3,3] 频次 → get(2)*10+get(3)=23；len+contains→21；remove→bool + len→11；keys 和→3；entries 和 e.0+e.1→33；get_or_insert 两次→20；[5,5,7] 计数→21；remove 后 keys 和 1+3→42；distinct 数→3

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第三十九轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 127（错编译检测体系化；HashMap 算法 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| H1_freq_count | for-in Vec 计数：contains→get+1 else insert 1；get(2)*10+get(3) | 23 |
| H2_len_contains | len*10 + 命中 1 + 未命中 0 | 21 |
| H3_remove_bool | `hashmap_remove(m,1)` 返回 **bool**；true → 10+len(1) | 11 |
| H4_keys_sum | `hashmap_keys(m)` → Vec<i64> 求和 1+2 | 3 |
| H5_entries_sum | `hashmap_entries(m)` → Vec<(i64,i64)>；e.0+e.1 | 33 |
| H6_get_or_insert | 第一次插入返回 10；第二次返回已有 10（不覆盖 99） | 20 |
| H7_counts_two_keys | [5,5,7] 计数 → get(5)*10+get(7) | 21 |
| H8_remove_then_keys | 插 1/2/3 删 2 → keys 和 4 → 4*10+len(2) | 42 |
| H9_distinct | [1,1,2,2,2,3] insert（覆盖）→ len | 3 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`hashmap_new()`；`hashmap_insert(m,k,v)`；`hashmap_get(m,k)`；`hashmap_contains(m,k)`；`hashmap_len(m) as i64`；**`hashmap_remove(m,k)` 返回 `bool`**（非被删值；命中 true）；`hashmap_keys(m)` → `Vec<i64>`（for-in）；`hashmap_entries(m)` → **`Vec<(i64,i64)>`**（for-in `e.0`/`e.1`）；`hashmap_get_or_insert(m,k,default)` 返回已有值或插入 default。
- **注意**：`hashmap_remove` 结果当 `i64` 用 → **E-TYPE-MISMATCH**（「hashmap_remove 的结果需要 i64，却得到 bool」）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
