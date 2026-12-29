# B21-R31（B21 第三十一轮；GAP-25 / GL-11j 批 275）——**跳表（Skip List）搜索/层遍历/高度/极值 4 O 级**（9 形状）；`miscompile_probes` 292/292；tests 2218；B21 31/40——2026-12-29

> **状态（B21-R31，2026-12-29）**：**B21 第三十一轮**（外部主线 AI 接回唯一 core writer，D459/D460）；B20 40/40 收口 `c933bed3`；**CI：B21 success 14 轮（R1–R14）**；clean 0/31（锁 busy、全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 275：跳表）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b21r31/`（9 `.man` + README）；新测试 `miscompile_probes::b21_r31_skip_list_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；静态 8 节点/3 层（L1：20,40,60,80；L2：40,80）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_search_50 | top-down 搜索 50 | **1** |
  | T2_search_absent_55 | 搜索 55 | **0** |
  | T3_search_steps_50 | 前向跳数 | **1** |
  | T4_level0_count | L0 计数 8 | **8** |
  | T5_level1_count | L1 计数 4 | **4** |
  | T6_level2_count | L2 计数 2 | **2** |
  | T7_height | 层数 3 | **3** |
  | T8_search_min | 最小键 10 | **10** |
  | T9_search_max | 最大键 80 | **80** |
- **可用**：`key: [i64; 9]` + `nxt: [i64; 27]`（`node*3+level`，-1 表链尾）；top-down 搜索（逐层 `< target` 下降）；内层 `while nx != -1` 跳到层末；`key` 未用时加 `guard` 读取防 W-UNUSED-VARIABLE；**guard 要在 `let key`/`let nxt` 之后声明**。
- **注意**：静态固定 8 节点/3 层跳表（无随机层/插入/删除）；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r346` + MD `批 275`；行数 129 不变；`miscompile_probes` 291→**292/292**；tests 2217→**2218**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 13:01`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**B21 success 14 轮（R1–R14）**；R15–R30 待回填；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B21 clean 0/31；不称 clean**。
- **下一步**：B21-R32（批 276）起继续；B21 40/40 后不停、自动开 B22 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
