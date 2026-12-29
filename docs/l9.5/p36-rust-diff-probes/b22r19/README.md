# B22-R19 探针（GAP-25/GL-11j 批 303）：**页面置换（FIFO / OPT-Belady 缺页/命中/首次淘汰/不同页）4 O 级**——经典 20 串 3 帧：FIFO 缺页 15、OPT 9；命中 5/11；首次淘汰 7；不同页 6；小串 [1,2,3,4,1,2,5,1,2,3,4,5]：FIFO 9、OPT 7、淘汰 6

> B22（2026-12-29 起；GL-11j/GAP-25 批 285 起；外部主线 AI 接回唯一 core writer D459/D460；B21 40/40 收口 `a4bbe524` 后不停；用户暂停后 R11 恢复）；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_fifo_faults_big | 20 串 3 帧 FIFO 缺页 | 15 |
| T2_opt_faults_big | OPT 缺页（Belady 最优） | 9 |
| T3_fifo_hits_big | 20−15 命中 | 5 |
| T4_opt_hits_big | 20−9 命中 | 11 |
| T5_first_evict | FIFO 首次淘汰页 7 | 7 |
| T6_distinct | 不同页 6 个 | 6 |
| T7_fifo_small | 小串 FIFO 缺页 9 | 9 |
| T8_opt_small | 小串 OPT 缺页 7 | 7 |
| T9_fifo_evicts_small | 小串淘汰 9−3 | 6 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`in_frames(f,p)`；`fifo_plain`/`fifo_evicts`/`fifo_first_evict`（`frames[3]` + 循环指针 `ptr=(ptr+1)%3`）；`opt_faults`（缺页时选未来最远使用 `d` 最大（默认 1000000=永不使用）；`slot` 空位优先）；`distinct`；`guard` 读取 q/s 防 unused。
- **注意**：3 帧、经典 20 串 + 小 12 串；未测 LRU/Clock/可变帧数（LRU 缓存已在 B21-R5 探针）；输入写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
