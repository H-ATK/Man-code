# B23-R27 探针（GAP-25/GL-11j 批 351）：**稳定婚姻 Gale-Shapley（偏好表/提议/拒绝/换人/稳定性阻塞对检查）4 O 级**——3 男 3 女：男偏好 [0,1,2],[1,0,2],[0,1,2]；女排名 wrank [1,0,2],[0,2,1],[0,1,2]：wife [1,0,2]；proposals 7；blocking 0；stable 1；男排名和 4；女排名和 2；matched 3

> **B23（2026-12-29 起；GL-11j/GAP-25 批 325 起；外部主线 AI 唯一 core writer；D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；用户指令 2026-12-29 “重开40轮然后继续推。每轮结束后自动继续下一轮”→ R14 起恢复自动续轮**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_wife_m0 | 1 | 1 |
| T2_wife_m1 | 0 | 0 |
| T3_wife_m2 | 2 | 2 |
| T4_proposals | 7 | 7 |
| T5_blocking | 0 | 0 |
| T6_stable | 1 | 1 |
| T7_men_rank_sum | 4 | 4 |
| T8_women_rank_sum | 2 | 2 |
| T9_matched | 3 | 3 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`mp[9]` 男偏好表（行×3）；`wrank[9]` 女对男的排名（行×3）；`wife[3]`/`husband[3]`/`nxt[3]`/`free[3]` 栈（fc）；循环：取栈顶男 m，向其下一选择 w 提议 prop++；w 空 → 配对；否则比 `wrank[w][m] < wrank[w][cur]` → 换人（cur 放回栈）；否则 m 回栈；统计男排名和/女排名和/配对；稳定性：对所有 m,w≠wife[m]，男更偏好 w 且 w 更偏好 m → blocking++；stable=blocking==0 且 matched==3。
- **注意**：仅 3×3 一组偏好；固定男女各 3；无不完全偏好/平手/串行/多对多；输入写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
