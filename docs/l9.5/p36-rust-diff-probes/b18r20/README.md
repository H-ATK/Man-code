# B18-R20 探针（GAP-25/GL-11j 批 147）：**手写排序算法（冒泡/选择/插入/计数/归并/划分/逆序对）4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 147（错编译检测体系化；手写排序算法（冒泡/选择/插入/计数/归并/划分/逆序对）4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| S1_bubble_sort | 冒泡 [5,1,4,2,3] → 升序；v0*10+v4 | 15 |
| S2_selection_sort | 选择 [9,3,7,1,5] → v1*10+v3=3*10+7 | 37 |
| S3_insertion_sort | 插入 [5,2,4,1,3]（usize 下标）→ v2*10+v3 | 34 |
| S4_counting_sort | 计数排序 cnt[5] → out1*10+out4=1*10+3 | 13 |
| S5_bubble_desc | 冒泡降序 → v0*10+v4=5*10+1 | 51 |
| S6_merge_two | 归并两有序 Vec → len6*10+out3(4) | 64 |
| S7_lomuto_partition | Lomuto pivot=4 → i*10+v0=3*10+3 | 33 |
| S8_insert_sorted | 有序 Vec 插入 4 → v2*10+v3=4*10+5 | 45 |
| S9_count_inversions | O(n²) 逆序对计数 [5..1] → 10 | 10 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：嵌套 `while` + `usize` 循环变量 + `vec_len`；`v[j as usize]` / `v[j - 1usize]` 下标与交换；冒泡/选择/插入（原地）/计数（`[i64;5]` 计数数组）/归并（两有序 Vec）/Lomuto 划分/有序插入/逆序对；`vec_insert(v, pos, x)` 保持有序；两有序 Vec 归并（`a[i] <= b[j]` 分支 + 尾巴循环）
- **注意**：**`-1i64 as usize + 1usize` → usize 溢出 trap（panic_handler loop；4 O 级一致）**；`-1i64 as usize` 单独 = usize::MAX（`as i64` 得 -1 → exit 255）——checked overflow = defined failure（非错编译）；插入排序/选择排序用 `usize` 下标避免负值转 usize；负 j 不可再 `+1usize`；越界下标 = trap（本批全部界内）
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
