# B23-R21 探针（GAP-25/GL-11j 批 345）：**死锁检测（wait-for 图/等待链/环/环长/死锁进程数）4 O 级**——4 进程 4 资源 owner [0,1,2,-1]；A req [1,2,0,3] 环长 3、死锁 3、和 3；B req [1,0,3,3] 环长 2、死锁 2、和 1；C req [1,3,3,0] 无环 0

> **B23（2026-12-29 起；GL-11j/GAP-25 批 325 起；外部主线 AI 唯一 core writer；D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；用户指令 2026-12-29 “重开40轮然后继续推。每轮结束后自动继续下一轮”→ R14 起恢复自动续轮**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_A_deadlocked | 死锁 3 | 3 |
| T2_A_cycle_len | 环长 3 | 3 |
| T3_A_has_cycle | 有环 1 | 1 |
| T4_B_deadlocked | 死锁 2 | 2 |
| T5_B_cycle_len | 环长 2 | 2 |
| T6_C_has_cycle | 无环 0 | 0 |
| T7_C_deadlocked | 0 | 0 |
| T8_A_deadlocked_sum | pid 和 3 | 3 |
| T9_B_deadlocked_sum | pid 和 1 | 1 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`owner[4]` 资源→进程（−1 空闲）；`req[4]` 进程→资源；`wait[p]=owner[req[p]]`；沿等待链走 ≤n 步，若回到 p → 在环上（steps=环长）；统计死锁数/最小 pid/环长/pid 和；`dead(owner,req,n)` 返回 `[cnt,minp,cyc,sum]`。
- **注意**：单实例资源/每进程至多 1 请求/固定 4 进程；只检测不恢复；未测多实例/资源分配图；输入写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
