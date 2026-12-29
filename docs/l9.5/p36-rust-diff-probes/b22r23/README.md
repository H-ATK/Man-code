# B22-R23 探针（GAP-25/GL-11j 批 307）：**TCP/AIMD 拥塞窗口（慢启动/拥塞避免/快恢复/超时）4 O 级**——慢启动 3 轮→8、2 轮→4；CA 8→9、9→10；快恢复 4；超时 cwnd 1、ssthresh 4；到 16 需 11 轮；超时后 3 轮→5

> B22（2026-12-29 起；GL-11j/GAP-25 批 285 起；外部主线 AI 接回唯一 core writer D459/D460；B21 40/40 收口 `a4bbe524` 后不停；用户暂停后 R11 恢复）；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_slow_start_3rtt | 1→2→4→8 | 8 |
| T2_slow_start_2rtt | 1→2→4 | 4 |
| T3_ca_step_8 | cwnd8=ssthresh8 → +1 | 9 |
| T4_ca_step_9 | 9→10 | 10 |
| T5_fast_recovery | 3 dup ACK：ssthresh=cwnd/2=4 且 cwnd=4 | 4 |
| T6_timeout_cwnd | 超时 cwnd=1 | 1 |
| T7_timeout_ssthresh | 超时 ssthresh=cwnd/2 | 4 |
| T8_rounds_to_16 | 到 16 的 RTT 数 | 11 |
| T9_after_timeout_3 | 超时后 (cwnd1,ss4) 3 轮 | 5 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`next_cwnd(cwnd,ssthresh)`（cwnd<ssthresh 翻倍，否则 +1）；`after_rounds(cwnd,ss,k)`；`rounds_to(limit,ss)`；快恢复/超时 ssthresh=cwnd/2、cwnd=ssthresh/1。
- **注意**：整数 cwnd、无延迟 ACK/丢包概率/多流；单位 MSS 抽象；输入写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
