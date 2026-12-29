# B22-R17 探针（GAP-25/GL-11j 批 301）：**磁盘调度（FCFS/SSTF/SCAN-LOOK 寻道距离与顺序）4 O 级**——队列 [98,183,37,122,14,124,65,67] 头 53：FCFS 总 640/10=64；SSTF 236/10=23；LOOK 299/10=29；首 98；SSTF 首 65 次 67 第四 14；LOOK 首 65 末 14

> B22（2026-12-29 起；GL-11j/GAP-25 批 285 起；外部主线 AI 接回唯一 core writer D459/D460；B21 40/40 收口 `a4bbe524` 后不停；用户暂停后 R11 恢复）；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_fcfs_total_div10 | FCFS 总移动 640/10 | 64 |
| T2_sstf_total_div10 | SSTF 总 236/10 | 23 |
| T3_scan_total_div10 | LOOK 总 299/10 | 29 |
| T4_fcfs_first | FCFS 先到 98 | 98 |
| T5_sstf_first | 最近 65 | 65 |
| T6_sstf_second | 次 67 | 67 |
| T7_scan_first | 上行首 65 | 65 |
| T8_scan_last | 末 14 | 14 |
| T9_sstf_fourth | SSTF 第 4 个 14 | 14 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`fcfs_total`（顺序累加 |r−head|）；`sstf_at`/`sstf_total`（`used[16]` 标记 + 每轮扫最小距离 `absv`）；`scan_at`/`scan_total`（复制+选择排序；先 `>=h0` 升序再 `<h0` 降序 = LOOK）；`absv` 绝对值。
- **注意**：固定队列/头 53/LOOK 不到盘端；未测 SCAN 到 199/C-SCAN/电梯双向端；输入写死；exit code 低 8 位（总量 /10）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
