# B24-R3 探针（GAP-25/GL-11j 批 367）：**时间轮定时器（8 槽哈希桶/到期遍历/任务 id/过期序）4 O 级**——8 槽；t1 加 A(exp4)、B(exp9)；t2 加 C(exp3)；t4 加 D(exp12)：过期 4 个：C@3、A@4、B@9、D@12；id 和 10；t 和 28；槽 4 加入 2 个

> **B24（2026-12-29 起；GL-11j/GAP-25 批 365 起；外部主线 AI 唯一 core writer；D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；用户指令 2026-12-29 “重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_expired | 4 | 4 |
| T2_first_t | 3 | 3 |
| T3_first_id | 3 | 3 |
| T4_sum_id | 10 | 10 |
| T5_sum_t | 28 | 28 |
| T6_A_t | 4 | 4 |
| T7_B_t | 9 | 9 |
| T8_D_t | 12 | 12 |
| T9_slot4_count | 2 | 2 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`bids/bexp[32]`（8 槽×4）、`blen[8]`、`expired/expt[8]`；每 tick 先加任务（slot=e%8；idx=slot*4+blen[slot]；写入 id/e；blen++；slot==4 → slot4cnt++）；再处理槽 `s=t%8`：遍历 n=blen[s]，`bexp==t` → 记 expired/expt；t 0..13；`nexp`/sumid/sumt；按 id 找 tick（A=1,B=2,D=4）。
- **注意**：仅 8 槽/4 任务/14 tick 一组；未测级联槽/取消任务/重插入/真实时钟；到期条目留在槽中（靠 `bexp==t` 判定）；输入写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
