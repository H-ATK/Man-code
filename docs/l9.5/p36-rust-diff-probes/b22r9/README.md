# B22-R9 探针（GAP-25/GL-11j 批 293）：**贪吃蛇（6×6 网格/移动/吃食增长/撞墙/撞身/计分）4 O 级**——初始长 3；3 步；吃食分 10；吃食长 4；撞墙 alive 0；撞墙前 4 步；转向 alive 1；下下右 3 步；自撞 alive 0

> B22（2026-12-29 起；GL-11j/GAP-25 批 285 起；外部主线 AI 接回唯一 core writer D459/D460；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_len_start | 初始长度 3 | 3 |
| T2_steps3 | [右,右,右] → 3 步 | 3 |
| T3_eat_score | [右,右] 吃食 → 分 10 | 10 |
| T4_eat_len | [右,右] 吃食 → 长 4 | 4 |
| T5_alive_wall | [右,右,右,右] 撞墙 → alive 0 | 0 |
| T6_steps_wall | 撞墙前走了 4 步 | 4 |
| T7_alive_turn | [下,下] → alive 1 | 1 |
| T8_steps_turn_right | [下,下,右] → 3 步 | 3 |
| T9_alive_self_collision | [下,下,上] 撞身 → alive 0 | 0 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`body[36]` 蛇身（cell=r*6+c，头在 body[0]）；`alive/score/len/steps/food`；方向 0 上/1 右/2 下/3 左；结果编码 `alive*100000 + score*1000 + len*10 + steps` + 分段解码；`while k > 0usize { body[k]=body[k-1]; k=k-1 }` 右移（避免 usize 下溢）；自撞检查排除尾格（`j < len-1`）；吃食时先扩身再改头。
- **注意**：固定 6×6、初始 [(0,2),(0,1),(0,0)]、食物 (0,4)→吃后 (1,4)=10；无穿墙/加速/多食；输入写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
