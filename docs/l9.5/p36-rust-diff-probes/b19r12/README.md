# B19-R12 探针（GAP-25/GL-11j 批 178）：**堆与优先队列（最小堆 push/pop 排序/第 k 大/前 k 大和/三有序数组归并/两有序中位数/堆根/struct 手写堆/第 k 小/最小 k 对和） 4 O 级**

> B19 R1–R40（2026-12-29；Lead D441 派 `b19-mainline` 接 B18 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 178（错编译检测体系化；堆与优先队列（最小堆 push/pop 排序/第 k 大/前 k 大和/三有序数组归并/两有序中位数/堆根/struct 手写堆/第 k 小/最小 k 对和） 4 O 级）**；IR-83 保持 OPEN；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| H1_min_heap_pop_order | 最小堆 push [5,3,8,1,9,2] 后全 pop → [1,2,3,5,8,9] 加权和 128 | 128 |
| H2_kth_largest | 第 k 大（[3,2,1,5,6,4]、k=2）→ 5、k=2 → 52 | 52 |
| H3_top_k_sum | 前 3 大之和（[1,5,3,9,7,2]）→ 9+7+5=21、个数 3 → 213 | 213 |
| H4_merge_three_sorted | 三有序数组合并入最小堆全 pop → 1..9 周期加权和 96 | 96 |
| H5_median_two_sorted | 两有序数组中位数（[1,3]+[2]→2；[1,2]+[3,4]→2+3=5）→ 25 | 25 |
| H6_heap_root_after_pop | 最小堆 [9,7,5,3,1] 根 1、pop 后根 3 → 13 | 13 |
| H7_struct_min_heap | struct MinHeap（数组字段 + &mut self 方法）：push 4,2,7,1；pop→1、2；len=2 → 122 | 122 |
| H8_kth_smallest | 第 k 小（[7,10,4,3,20,15]、k=3）→ 7、k=3 → 73 | 73 |
| H9_k_smallest_pairs | 最小 k 对和（a [1,7,11]、b [2,4,6]、k=3）→ 3+5+7=15 | 15 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`&mut Vec<i64>` 手写最小堆（`sift-up` 用 `(i-1)/2`、`sift-down` 用 `2i+1`/`2i+2`）；`vec_pop` 返回值接住；`while go` 布尔终止；struct `MinHeap { data: [i64; 8], n: i64 }` + `&mut self` 方法（数组字段 push/pop/len）；`vec_sort`；计数排序式第 k 小（#小于==k-1）；两有序数组归并取中位；k 对和排序取前 k
- **注意**：堆容量写死 8；第 k 大/小用排序或计数（未测 quickselect 分区）；未测泛型堆/自定义比较器/惰性删除；两数组中位数仅 2–4 元素；k 对和暴力 9 项排序
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
