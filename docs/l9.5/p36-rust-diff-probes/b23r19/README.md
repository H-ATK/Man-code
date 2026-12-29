# B23-R19 探针（GAP-25/GL-11j 批 343）：**熔断器状态机（CLOSED/OPEN/HALF_OPEN、阈值 3、冷却 2、短路拒绝、半开试探）4 O 级**——12 步 S,F,F,F,F,S,F,F,F,F,F,F：成功 2；失败 7；拒绝 3；打开 3；试探 2；末态 OPEN=1；首次打开 t=3；t5 后 CLOSED=0；末 openUntil=12

> **B23（2026-12-29 起；GL-11j/GAP-25 批 325 起；外部主线 AI 唯一 core writer；D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；用户指令 2026-12-29 “重开40轮然后继续推。每轮结束后自动继续下一轮”→ R14 起恢复自动续轮**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_successes | 成功 2 | 2 |
| T2_failures | 失败 7 | 7 |
| T3_rejected | 拒绝 3 | 3 |
| T4_opens | 打开 3 | 3 |
| T5_trials | 试探 2 | 2 |
| T6_final_state | OPEN 1 | 1 |
| T7_first_open_t | 3 | 3 |
| T8_state_after_t5 | CLOSED 0 | 0 |
| T9_final_open_until | 12 | 12 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：状态码 CLOSED=0/OPEN=1/HALF=2；`oc[12]`（1 成功/0 失败）；OPEN 时 `t<until` → rejected++（`handled=1` 跳过）；`t>=until` → HALF、trials++；HALF 成功→CLOSED，失败→OPEN (`until=t+2`, opens++)；CLOSED 连续失败 `cf>=3` → OPEN；记录 firstopen/state5/until。
- **注意**：固定阈值 3/冷却 2/12 步；单实例；无并发/时钟抖动/半开限流；输入写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
