# B22-R27（B22 第二十七轮；GAP-25 / GL-11j 批 311）——**红黑树（插入/BST 定位/旋转/颜色修复/黑高/中序）4 O 级**（9 形状）；`miscompile_probes` 328/328；tests 2254；**B22 27/40**——2026-12-29

> **状态（B22-R27，2026-12-29）**：**B22 第二十七轮**（外部主线 AI 唯一 core writer，D459/D460；暂停后 R11 恢复；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI：B21 R1–R40 success（40）；B22 R1–R10 success（10）；B22 R11–R19 in_progress（9）（~19:12 查询）**；clean 0/27（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 311：红黑树）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r27/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r27_red_black_tree_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；插入 10,20,30,15,25,5,1,7,40,50：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_rootkey | 根 20 | **20** |
  | T2_nodes | 节点 10 | **10** |
  | T3_red_count | 红节点 5 | **5** |
  | T4_black_height | 黑高 2（含根，min=max） | **2** |
  | T5_height | 高 4 | **4** |
  | T6_min | 最小 1 | **1** |
  | T7_max | 最大 50 | **50** |
  | T8_root_color | 根黑 0 | **0** |
  | T9_inorder_sum | 中序和 203 (%256) | **203** |
- **可用**：`key/l/r/par/col` 节点数组（0=黑/NIL，1=红）+ root；BST 插入定位；CLRS 修复（叔红改色/叔黑旋转+变色）；**旋转内联**（`&mut i64` 形参赋值不可行 → 内联更新 root/l/r/par）；`height`/`red_count`/`bh` 递归（bh 累加黑节点、NIL 返回 0）；校验：minbh==maxbh==2、red-red 违规 0、中序和 203。
- **注意**：固定 10 键序列（无删除/重复键）；递归最多 32 节点；**`&mut i64` 形参不能直接赋值（E-ASSIGN-IMMUTABLE/E-TYPE-MISMATCH）→ 内联或返回新值**；exit code 低 8 位。
- **矩阵**：JSON `summary.r382` + MD `批 311`；行数 129 不变；`miscompile_probes` 327→**328/328**；tests 2253→**2254**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 19:40`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~19:12）**：**B21 R1–R40 success（40）**；**B22 R1–R10 success（10）**；**B22 R11–R19 in_progress（9）**；R20 新 run 待跑；未见 failure；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/27（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R28（批 312）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
