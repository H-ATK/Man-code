# B22-R22 探针（GAP-25/GL-11j 批 306）：**信号量 PV 与有界缓冲区生产者-消费者（阻塞计数）4 O 级**——P(1)→0；P(0) 阻塞 1；[P,P,V] s=1→1；[P,P,V,P] s=0 阻塞 1；cap 3 序列 产 4/消 4/满阻塞 1/空阻塞 1/总阻塞 2

> B22（2026-12-29 起；GL-11j/GAP-25 批 285 起；外部主线 AI 接回唯一 core writer D459/D460；B21 40/40 收口 `a4bbe524` 后不停；用户暂停后 R11 恢复）；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_p_from_1 | P on s=1 → s=0 | 0 |
| T2_p_blocked | P on s=0 → blocked 1 | 1 |
| T3_sem_after_ppv | [P,P,V] s=1 → 1 | 1 |
| T4_pv_seq_sem | [P,P,V,P] s=1 → 0 | 0 |
| T5_pv_seq_blocked | 同序列阻塞 1 | 1 |
| T6_produced | cap3 序列成功产 4 | 4 |
| T7_consumed | 成功消 4 | 4 |
| T8_full_blocks | 满阻塞 1 | 1 |
| T9_total_blocks | 满+空阻塞 2 | 2 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`pv(ops,n,init)` 返回 `sem*100+blocked`（ops 1=P、2=V；s>0 减 1 否则 blocked++）；`prodcons(ops,n)` cap 3 返回 `produced*10000+consumed*1000+fullb*100+emptyb*10+count`（1=产、-1=消）；分段解码；`guard` 读取 a/p 防 unused。
- **注意**：顺序模拟（非并发线程）；有界缓冲 3；无调度/竞态/条件变量；输入写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
