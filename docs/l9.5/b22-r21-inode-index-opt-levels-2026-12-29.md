# B22-R21（B22 第二十一轮；GAP-25 / GL-11j 批 305）——**inode 多级索引与块数计算（direct/single/double、逻辑块级联、索引块计数）4 O 级**（9 形状）；`miscompile_probes` 322/322；tests 2248；**B22 21/40**——2026-12-29

> **状态（B22-R21，2026-12-29）**：**B22 第二十一轮**（外部主线 AI 唯一 core writer，D459/D460；暂停后 R11 恢复；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI：B21 R1–R40 success（40）；B22 R1–R10 success（10）；B22 R11–R19 in_progress（9）（~19:12 查询）**；clean 0/21（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 305：inode 多级索引）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r21/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r21_inode_index_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；块 4096B、指针 4B、直接 12：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_direct_ptrs | 直接指针 12 | **12** |
  | T2_ptrs_per_block_div16 | (4096/4)/16 | **64** |
  | T3_level_11 | 逻辑块 11 → 直接级 | **0** |
  | T4_level_12 | 逻辑块 12 → 单间接 | **1** |
  | T5_level_1036 | 逻辑块 1036 → 双间接 | **2** |
  | T6_single_idx_14 | 14−12 | **2** |
  | T7_double_l1_2060 | (2060−1036)/1024 | **1** |
  | T8_double_l2_3085 | (3085−1036)%1024 | **1** |
  | T9_blocks_50000 | 50000B → 数据 13+索引 1 | **14** |
- **可用**：`level(lb)`（<12 直接；<1036 单间接；否则双间接）；`blocks_for(size)`（data=ceil(size/4096)；data>12 加 1 索引块；data>1036 加双间接：1 顶层 + 每 1024 数据块 1 个二级块）；每块 1024 指针、指针 4B。
- **注意**：仅 12 direct + 1 单 + 1 双（未算三级）；索引块计数简化；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r376` + MD `批 305`；行数 129 不变；`miscompile_probes` 321→**322/322**；tests 2247→**2248**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 19:16`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~19:12）**：**B21 R1–R40 success（40）**；**B22 R1–R10 success（10）**；**B22 R11–R19 in_progress（9）**；R20 新 run 待跑；未见 failure；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/21（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R22（批 306）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
