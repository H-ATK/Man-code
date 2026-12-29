# B22-R17（B22 第十七轮；GAP-25 / GL-11j 批 301）——**磁盘调度（FCFS/SSTF/SCAN-LOOK 寻道距离与顺序）4 O 级**（9 形状）；`miscompile_probes` 318/318；tests 2244；**B22 17/40**——2026-12-29

> **状态（B22-R17，2026-12-29）**：**B22 第十七轮**（外部主线 AI 唯一 core writer，D459/D460；暂停后 R11 恢复；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI：B21 R1–R40 success（40）；B22 R1–R10 success（10）；R11 新 run 待跑（~18:47 查询）**；clean 0/17（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 301：磁盘调度）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r17/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r17_disk_scheduling_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；队列 [98,183,37,122,14,124,65,67]、头 53：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_fcfs_total_div10 | FCFS 640/10 | **64** |
  | T2_sstf_total_div10 | SSTF 236/10 | **23** |
  | T3_scan_total_div10 | LOOK 299/10 | **29** |
  | T4_fcfs_first | FCFS 首 98 | **98** |
  | T5_sstf_first | 最近 65 | **65** |
  | T6_sstf_second | 次 67 | **67** |
  | T7_scan_first | 上行首 65 | **65** |
  | T8_scan_last | 末 14 | **14** |
  | T9_sstf_fourth | SSTF 第 4 个 14 | **14** |
- **可用**：`fcfs_total`（顺序累加 |r−head|）；`sstf_at`/`sstf_total`（`used[16]` 标记 + 每轮扫最小距离 `absv`）；`scan_at`/`scan_total`（复制+选择排序；先 `>=h0` 升序再 `<h0` 降序 = LOOK）；`absv`。
- **注意**：固定队列/头 53/LOOK 不到盘端；未测 SCAN 到 199/C-SCAN；输入写死；exit code 低 8 位（总量 /10）。
- **矩阵**：JSON `summary.r372` + MD `批 301`；行数 129 不变；`miscompile_probes` 317→**318/318**；tests 2243→**2244**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 19:04`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~18:47）**：**B21 R1–R40 success（40）**；**B22 R1–R10 success（10）**；R11 新 run 待跑；未见 failure；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/17（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R18（批 302）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
