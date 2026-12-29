# B23-R8 探针（GAP-25/GL-11j 批 332）：**电梯调度 LOOK（上行/下行/换向/停靠/总行程）4 O 级**——10 层，电梯在 5 上行；请求 {1,2,3,7,8,9,10}：上停 4（7,8,9,10）、换向 10、下停 3（3,2,1）、总行程 14、首停 7、末停 1、停靠 7

> **B23（2026-12-29 起；GL-11j/GAP-25 批 325 起；外部主线 AI 唯一 core writer；D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_total_distance | 总行程 14 | 14 |
| T2_first_stop | 首停 7 | 7 |
| T3_last_stop | 末停 1 | 1 |
| T4_up_stops | 上停 4 | 4 |
| T5_down_stops | 下停 3 | 3 |
| T6_max_floor | 至 10 | 10 |
| T7_turn_floor | 换向 10 | 10 |
| T8_stops_total | 停靠 7 | 7 |
| T9_served_all | 全部服务 1 | 1 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`req[11]` 楼层请求位（1..10）；起点 5；上行 `f=start..10` 遇 req → `dist += f−prev; prev=f; up++`；换向 `turn=prev`；下行 `f=start−1..1` 遇 req → `dist += prev−f; prev=f; down++`；`stops=up+down`；guard 读全计数。
- **注意**：固定 10 层/7 请求/起点 5/初始向上；无请求到达时序/容量/多人；LOOK 语义（到最远请求即换向）；输入写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
