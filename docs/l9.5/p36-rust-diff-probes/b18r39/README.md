# B18-R39 探针（GAP-25/GL-11j 批 166）：**综合大程序（库存/词频/矩阵乘/购物车/成绩单/图书/银行/字符频次/机器人）4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 166（错编译检测体系化；综合大程序（库存/词频/矩阵乘/购物车/成绩单/图书/银行/字符频次/机器人）4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| P1_inventory | Vec<Item> 库存：总价 qty*price 和、贵项计数 2 → 126 | 126 |
| P2_word_stats | 词频统计：35 字母/8 空格/4 个 'o' → words*10+os=94 | 94 |
| P3_matrix_product | 2×2 矩阵乘 → c00*10+c11=19*10+50 | 240 |
| P4_shopping_cart | 购物车小计 115>100 → 9 折 104 | 104 |
| P5_scoreboard | 成绩单 avg=74、pass=4 → 78 | 78 |
| P6_library | 图书 total/10=76；maxid=2 | 76 |
| P7_bank | Vec<Account> 字段写：存/取/余额不足；终值 120+70+30 | 220 |
| P8_char_freq | HashMap 字符频次 banana（a=3）→ 3 | 3 |
| P9_robot_walk | 5×5 机器人行走（越界跳过）→ 终位 (2,1) → 21 | 21 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：struct + Vec + for-in + 字段写（`ac[idx].balance = ...`）；String 逐字符统计（pop→letters/spaces/'o'）；二维矩阵乘（`[[i64;2];2]`）；折扣分支 `sub - sub/10`；avg/max/min/pass 成绩单；`Vec<Book>` max 追踪 id；`HashMap<char as i64, i64>` 频次（contains→get 递增）；方向数组 + 坐标模拟 + 越界检查
- **注意**：输入规模写死（4 项/43 字符/5 学生/5×5 网格）；未测多文件/模块；程序规模仍单文件；未测错误处理与 I/O
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
