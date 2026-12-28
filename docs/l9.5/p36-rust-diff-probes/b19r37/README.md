# B19-R37 探针（GAP-25/GL-11j 批 203）：**借用与切片组合（&mut [i64] 反转/冒泡/旋转；&mut i64 交换；&mut Vec push；&mut struct bump；&[i64] 统计；&mut String 追加；切片计数；多参数借用组合） 4 O 级**

> B19 R1–R40（2026-12-29；Lead D441 派 `b19-mainline` 接 B18 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 203（错编译检测体系化；借用与切片组合（&mut [i64] 反转/冒泡/旋转；&mut i64 交换；&mut Vec push；&mut struct bump；&[i64] 统计；&mut String 追加；切片计数；多参数借用组合） 4 O 级）**；IR-83 保持 OPEN；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| V1_reverse_slice | &mut [i64] 反转 [1,2,3,4,5] → [5,4,3,2,1] 加权和 35 | 35 |
| V2_bubble_slice | &mut [i64] 冒泡 [5,1,4,2,3] → [1,2,3,4,5] 和 15、n=5 → 155 | 155 |
| V3_swap_mut_refs | &mut i64 解引用交换：x=3,y=8 → 交换后 8,3 → 83 | 83 |
| V4_push_twice | &mut Vec push：push_twice 5、push_twice 2 → [5,5,2,2] 和 14、4 个 → 144 | 144 |
| V5_bump_point | &mut struct：Point(3,4) bump 2 → (5,6)、norm2 61 → 61 | 61 |
| V6_slice_stats | &[i64] 统计 [4,9,2,7]：和 22、min 2、max 9 → 22*10+(9−2)=227 | 227 |
| V7_count_gt | &[i64] 计数 >4：[3,8,1,9,5] → 3 个、n=5 → 35 | 35 |
| V8_append_mut_string | &mut String 追加 'a','b','c' → 长度 3、1 个串 → 31 | 31 |
| V9_rotate_left | &mut [i64] 左旋 2：[1,2,3,4,5] → [3,4,5,1,2] 加权和 40 | 40 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`&mut [i64]` 切片参数（带 `n` 长度；`a[i]` 读写、双指针交换）；`&mut i64` 解引用读写（`*a`/`*b`）；`&mut Vec<i64>` push + `vec_len`；`&mut Point` 字段写；`&[i64]` 统计（sum/min/max 写 `&mut [i64]` out）；`&mut String` + `string_push_char`；`&[i64]` 计数；原地旋转（`tmp` 数组 / 逐次左移）；多 `&mut` 参数组合
- **注意**：切片长度写死 4–5；未测重叠切片/别名冲突负例（应诊断 E-BORROW-*，本批全为合法借用）；未测引用返回（E-BORROW-ESCAPE 见 R27）；未测 `&mut [T]` 泛型；旋转用 O(nk)
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
