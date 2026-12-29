# B23-R9 探针（GAP-25/GL-11j 批 333）：**DNS 缓存（TTL 过期/命中/未命中/LRU 淘汰）4 O 级**——容量 3、TTL 5、12 次查询 (t,name) A..E：命中 3；未命中 9；淘汰 5；TTL 过期 1；末缓存 3（A,C,E，IP 和 9）；有 A 1、有 B 0；首次淘汰 IP 2

> **B23（2026-12-29 起；GL-11j/GAP-25 批 325 起；外部主线 AI 唯一 core writer；D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_hits | 命中 3 | 3 |
| T2_misses | 未命中 9 | 9 |
| T3_evictions | 淘汰 5 | 5 |
| T4_expired | 过期 1 | 1 |
| T5_final_count | 末缓存 3 | 3 |
| T6_final_ip_sum | IP 和 9 | 9 |
| T7_final_has_A | 有 A 1 | 1 |
| T8_final_has_B | 有 B 0 | 0 |
| T9_first_evicted_ip | 首次淘汰 IP 2 | 2 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：槽数组 `sn/sip/sexp/slast[3]`；名字→ip 同行；查询：找同 name 槽 → `sexp>t` 则 hit（更新 slast）否则 miss（若存在则 expired++ 清槽）；满 3 时扫最小 slast 淘汰（记录 firstev）；找空槽插入 `exp=t+5`；末计数/ip 和/含 A/B 判定。
- **注意**：固定 12 次查询/5 个名字/容量 3/TTL 5；无负缓存/并发/真实 IP 文本；LRU 仅按 slast；输入写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
