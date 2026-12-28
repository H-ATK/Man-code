# B18-R32 探针（GAP-25/GL-11j 批 159）：**递归数据结构（堆式数组二叉树/BST 搜索/最小堆 heapify+提取）4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 159（错编译检测体系化；递归数据结构（堆式数组二叉树/BST 搜索/最小堆 heapify+提取）4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| H1_tree_sum | 堆式数组树节点和 [5,3,8,1,4,7,9] | 37 |
| H2_inorder | 递归中序 `&mut Vec<i64>` → out[6]*10+out[0]=9*10+1 | 91 |
| H3_preorder | 递归前序 → out[0]*10+out[4]=5*10+8 | 58 |
| H4_height | 递归树高 → 3 | 3 |
| H5_leaves | 叶子数 → 4 | 4 |
| H6_count_nodes | 节点数 → 7 | 7 |
| H7_bst_search_depth | BST 搜索深度 depth(7)*10+depth(3)=20+1 | 21 |
| H8_min_heap_extract | 最小堆 heapify + 提取 3 次（1+3+4） | 8 |
| H9_max_root_leaf | 最大根叶路径和 5+8+9 | 22 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：堆式数组树 `[i64;8]`（i 的子 2i/2i+1；`i>=8` 空）；**递归函数收 `t: &[i64]`、`i: usize`、`out: &mut Vec<i64>`**（`&t` 传切片）；递归中序/前序往 `&mut Vec<i64>` push；递归树高/叶子/节点/最大路径；BST 迭代搜索（`x<t[i]` 走 2i）及深度；最小堆 `sift-down`（`l<=size` 边界）+ heapify 循环 + 提取 3 次
- **注意**：树节点数固定 7（堆式数组 `[i64;8]`）；未测超深递归栈；BST 搜索假设 5/3/8/1/4/7/9 的堆式 BST 形状；最小堆用 1-indexed 数组；h[0] 占位
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
