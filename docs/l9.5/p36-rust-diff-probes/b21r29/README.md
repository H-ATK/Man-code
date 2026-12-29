# B21-R29 探针（GAP-25/GL-11j 批 273）：**AVL 旋转与平衡（高度/BF/LL/RR/LR/RL/平衡判定）4 O 级**——高度 3；BF 1；右旋根 20；左旋根 30；LR 根 20；RL 根 20；旋转后 BF 0；平衡判定 10；LR 后高度 2

> B21（2026-12-29；GL-11j/GAP-25 批 245 起；外部主线 AI 接回唯一 core writer D459/D460）；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_height | 30(20(10,25),40) → 高度 3 | 3 |
| T2_balance_factor | 根 30 的 BF = h(左2)−h(右1) = 1 | 1 |
| T3_rotate_right | LL 树右旋后根键 20 | 20 |
| T4_rotate_left | RR 树左旋后根键 30 | 30 |
| T5_lr_rotation | 30←10→20：左旋 10 再右旋 30 → 根 20 | 20 |
| T6_rl_rotation | 10→30←20：右旋 30 再左旋 10 → 根 20 | 20 |
| T7_bf_after_rotate | LR 后根 20（子 10、30）BF=0 | 0 |
| T8_is_balanced | 平衡树→1（×10）+ 不平衡（30-20-10-5 链）→0 | 10 |
| T9_height_after_lr | LR 后高度 2 | 2 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`k`/`l`/`r` 数组（0=空，节点 1..5）+ `root: usize`；递归 `h(i, &l, &r)` 高度；`bal` 递归平衡判定；`absv`；单旋 3 行（`nr = l[root]`；`l[root] = r[nr]`；`r[nr] = root`；`root = nr`）；LR/RL 双旋就地改指针；`root as i64`。
- **注意**：静态小树上的旋转/平衡函数（未实现递归插入+自动再平衡）；数组大小 6 固定；输入写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
