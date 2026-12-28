# B19-R31 探针（GAP-25/GL-11j 批 197）：**struct 与方法进阶（builder 链/多 impl 块/字符串方法链/嵌套 struct &mut/结构体排序/数组字段栈/方法返回 struct/相等计数/任务过滤） 4 O 级**

> B19 R1–R40（2026-12-29；Lead D441 派 `b19-mainline` 接 B18 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 197（错编译检测体系化；struct 与方法进阶（builder 链/多 impl 块/字符串方法链/嵌套 struct &mut/结构体排序/数组字段栈/方法返回 struct/相等计数/任务过滤） 4 O 级）**；IR-83 保持 OPEN；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| O1_builder_chain | builder 链 Config::new().with_a(1).with_b(2).with_c(3) → 1*100+2*10+3=123 | 123 |
| O2_multiple_impls | 多 impl 块：Pt(3,4) manhattan=7、norm2=25、scaled(2) manhattan=14 → 46 | 46 |
| O3_string_method_chain | String 字段方法链 push('a','b','c') → 长度 3、链长 1 → 31 | 31 |
| O4_nested_mut | 嵌套 struct &mut：Outer{Inner{0},k=3} 循环 4 次 inner.bump(k) → 12、4 次 → 124 | 124 |
| O5_sort_structs | Vec<Item> 按 score 降序冒泡 → id 序 [2,4,1,3] 加权和 25、4 个 → 254 | 254 |
| O6_array_stack_struct | 数组字段栈 push 4,7,2 → pop 2、pop 7（和 9）、余 1 → 91 | 91 |
| O7_point_offset | 方法返回 struct：Point(1,1) 三次 offset → (7,6) → 76 | 76 |
| O8_point_eq_count | struct 相等计数 [(1,2),(1,2),(3,4),(1,2)] → 3 对、4 个 → 34 | 34 |
| O9_task_filter | 任务过滤：完成项 prio 5+3=8、完成 2 个 → 82 | 82 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：builder 模式（`fn with_a(self, v: i64) Config` 按值 self 返回新 struct 链式）；同类型多个 `impl` 块（方法互调）；String 字段 struct 方法链（`self.s` 移出 + `string_push_char`）；嵌套 struct 字段 `self.inner.bump(self.k)` 的 `&mut self`；`Vec<Item>` 元素字段交换冒泡排序（`v[j].score`）；数组字段 `[i64; 8]` + `n` 的栈 push/pop；方法返回 struct `fn offset(&self, dx,dy) Point`；相等/过滤谓词方法；`bool` 字段
- **注意**：struct 字段 ≤3、元素 ≤8；未测 Copy 派生/默认字段/泛型 struct；未测 trait 对象字段（R27 已测）；排序为 O(n²) 冒泡；未测 struct 嵌套 Vec 深拷贝；未测模式解构构造
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
