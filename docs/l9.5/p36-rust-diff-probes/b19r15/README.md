# B19-R15 探针（GAP-25/GL-11j 批 181）：**BST 与有序集合（插入/查找/中序有序/高度/合法性验证/最小最大/floor-ceil/第 k 小/范围计数/前驱后继） 4 O 级**

> B19 R1–R40（2026-12-29；Lead D441 派 `b19-mainline` 接 B18 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 181（错编译检测体系化；BST 与有序集合（插入/查找/中序有序/高度/合法性验证/最小最大/floor-ceil/第 k 小/范围计数/前驱后继） 4 O 级）**；IR-83 保持 OPEN；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| B1_insert_search | BST 插入 [5,3,7,1,4,6,8] 查找 4/8 命中、9 未命中 → 21 | 21 |
| B2_inorder_sorted | BST 中序 [5,3,7,1,4,6,8] → [1,3,4,5,6,7,8] 加权和 167 | 167 |
| B3_bst_height | BST 高度（节点数）→ 3、节点 7 → 37 | 37 |
| B4_validate_bst | BST 合法性：有效树真、左子树含 6 的树假 → 11 | 11 |
| B5_min_max | BST 最小 1、最大 8 → 18 | 18 |
| B6_floor_ceil | BST floor/ceil：floor(6)=6、ceil(6)=6、floor(2)=1、ceil(2)=3 → 16 | 16 |
| B7_kth_smallest | BST 第 3 小 → 4、k=3 → 43 | 43 |
| B8_range_count | BST 范围 [3,7] 计数 5、和 25 → 75 | 75 |
| B9_pred_succ | BST 前驱/后继（5 的前驱 4、后继 6）→ 46 | 46 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：数组节点池 BST（`vals`/`left`/`right` 各 16，-1 空；`meta[0]=n`、`meta[1]=root`）；迭代插入/查找/floor/ceil/pred/succ；递归中序（`&mut Vec<i64>` 收集）；递归高度/合法性（值域 `lo/hi` 边界）；`vals[cur]` 比较分支 `x < v`；查找走 `left`/`right`
- **注意**：节点数 ≤8（池 16）；未测删除/平衡/重复键；未测退化链的迭代深度（递归高度仅 3）；floor/ceil 以 -1 表示无；未测大量随机插入
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
