# B21-R30 探针（GAP-25/GL-11j 批 274）：**关键路径/CPM（ES/EF/项目工期/关键任务数/松弛/LS/LF/关键路径时长）4 O 级**——6 任务 A3·B2·C4·D2·E3·F2：D 的 ES 5、E 的 EF 10、工期 12、关键任务 4、B/D 松弛 3、C 的 LS 3、A 的 LF 3、关键任务时长和 12

> B21（2026-12-29；GL-11j/GAP-25 批 245 起；外部主线 AI 接回唯一 core writer D459/D460）；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_es_d | D(2) 依赖 B：ES[D]=5 | 5 |
| T2_ef_e | E(3) 依赖 C：EF[E]=10 | 10 |
| T3_duration | 项目工期 max EF | 12 |
| T4_critical_count | slack=0 的任务数 4（A,C,E,F） | 4 |
| T5_slack_b | B：LS−ES = 6−3 | 3 |
| T6_slack_d | D：LS−ES = 8−5 | 3 |
| T7_late_start_c | C 的 LS | 3 |
| T8_late_finish_a | A 的 LF | 3 |
| T9_critical_sum | 关键任务时长和 3+4+3+2 | 12 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`dur`/`eu`/`ev` 边表；前向 ES 循环（拓扑序边表）；**后向 LF 须以项目工期 `pd` 初始化**（不是 dur[i]，否则 LS 为负）；`ls[i]=lf[i]-dur[i]`；slack=`ls-es`；`while i >= 0i64 { ... i = i - 1i64 }` 倒序循环可用。
- **注意**：6 任务固定 DAG（边序即拓扑序）；未测环/多起点/通用拓扑排序；输入写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
