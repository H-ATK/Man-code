# B22-R27 探针（GAP-25/GL-11j 批 311）：**红黑树（插入/BST 定位/旋转/颜色修复/黑高/中序）4 O 级**——插入 10,20,30,15,25,5,1,7,40,50：根 20；节点 10；红 5；黑高 2（min=max）；高 4；最小 1；最大 50；根色黑 0；中序和 203

> B22（2026-12-29 起；GL-11j/GAP-25 批 285 起；外部主线 AI 接回唯一 core writer D459/D460；B21 40/40 收口 `a4bbe524` 后不停；用户暂停后 R11 恢复）；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_rootkey | 根键 20 | 20 |
| T2_nodes | 节点 10 | 10 |
| T3_red_count | 红节点 5 | 5 |
| T4_black_height | 黑高 2（min=max；含根） | 2 |
| T5_height | 高 4 | 4 |
| T6_min | 最小 1 | 1 |
| T7_max | 最大 50 | 50 |
| T8_root_color | 根黑 0 | 0 |
| T9_inorder_sum | 中序和 203（%256） | 203 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：节点数组 `key/l/r/par/col`（0=黑/NIL，1=红）+ root；BST 插入定位；CLRS 修复（叔红改色、叔黑旋转 + 变色）；**旋转内联**（`&mut i64` 形参赋值不可行 → 内联 `root/l/r/par` 更新）；`height`/`red_count`/`bh` 递归（`bh` 需累加黑节点、NIL 返回 0）；校验：minbh==maxbh==2、red-red 违规 0、中序和 203。
- **注意**：固定 10 键序列（无删除/重复键）；递归高度最多 32 节点；**`&mut i64` 形参不能直接赋值（E-ASSIGN-IMMUTABLE/E-TYPE-MISMATCH）→ 内联或返回新值**；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
