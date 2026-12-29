# B21-R31 探针（GAP-25/GL-11j 批 275）：**跳表（Skip List）搜索/层遍历/高度/极值 4 O 级**——找 50→1；找 55→0；搜索步数 1；L0 计数 8；L1 计数 4；L2 计数 2；高度 3；最小 10；最大 80

> B21（2026-12-29；GL-11j/GAP-25 批 245 起；外部主线 AI 接回唯一 core writer D459/D460）；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_search_50 | top-down 搜索 50 → 找到 | 1 |
| T2_search_absent_55 | 搜索 55 → 未找到 | 0 |
| T3_search_steps_50 | 前向跳数（2 层→4，40<50） | 1 |
| T4_level0_count | L0 链 8 个键（10..80） | 8 |
| T5_level1_count | L1：20,40,60,80 | 4 |
| T6_level2_count | L2：40,80 | 2 |
| T7_height | 层数 3 | 3 |
| T8_search_min | 最小键 | 10 |
| T9_search_max | 最大键（逐层跳到底） | 80 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`key: [i64; 9]` + `nxt: [i64; 27]`（`node*3+level`，-1 表链尾）；`nxt[(cur as usize)*3usize + lv as usize]`；top-down 搜索（逐层找 `< target` 并下降）；内层 `while nx != -1` 跳到该层末端（求 max）；`key` 未用时加 `let guard = key[0]; if guard < 0 { return -1 }` 避免 W-UNUSED-VARIABLE；**语句须在 `let key`/`let nxt` 之后声明**。
- **注意**：静态固定 8 节点/3 层跳表（无随机层/插入/删除）；输入写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
