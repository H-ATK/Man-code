# B22-R39（B22 第三十九轮；GAP-25 / GL-11j 批 323）——**B 树（t=2；插入/分裂/提升/查找/中序/高度）4 O 级**（9 形状）；`miscompile_probes` 340/340；tests 2266；**B22 39/40**——2026-12-29

> **状态（B22-R39，2026-12-29）**：**B22 第三十九轮**（外部主线 AI 唯一 core writer，D459/D460；暂停后 R11 恢复；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI 查询（~19:47）：B21 R1–R40 success（40）；B22 R1–R14 success（14）；B22 R15–R27 in_progress（13）；未见 failure；不 rerun**；clean 0/39（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 323：B 树）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r39/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r39_btree_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；插 10,20,30,40,50,25,35,5,15,45：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_nodes | 节点 5 | **5** |
  | T2_root_nkeys | 根键数 3 | **3** |
  | T3_root_key0 | 根首键 20 | **20** |
  | T4_height | 高 1（边） | **1** |
  | T5_inorder_count | 键数 10 | **10** |
  | T6_min | 最小 5 | **5** |
  | T7_max | 最大 50 | **50** |
  | T8_search_35 | 命中 1 | **1** |
  | T9_inorder_sum_mod256 | 和 275 → 19 | **19** |
- **可用**：`keys[32×4]`、`ch[32×5]`（**子指针 stride=5：4 键溢出时最多 5 子**）、`nk[32]`；自顶向下迭代插入 + `path_n/path_i/depth` 路径栈；满(4 键)分裂：提升 `keys[1]`、左留 1 键 2 子、右 2 键 3 子；根分裂新建根；`insum` 递归中序和；`find` 迭代查找；`height/min/max` 沿最左/最右子走。
- **注意**：仅 10 键/无删除/无重复键；t=2（最大 3 键）；**`[-1i64; N]` 负常量重复字面量 E-UNSUPPORTED（v1 只支持常量初值，负号非 const）→ 用 `[0i64; N]` 后循环写 −1**；**`ch` stride 用 4 会越界覆盖相邻节点并死循环（曾超时）→ 用 5**；exit code 低 8 位。
- **矩阵**：JSON `summary.r394` + MD `批 323`；行数 129 不变；`miscompile_probes` 339→**340/340**；tests 2265→**2266**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 20:32`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~19:47）**：**B21 R1–R40 success（40）**；**B22 R1–R14 success（14）**；**B22 R15–R27 in_progress（13）**；R28 新 run 待跑；未见 failure；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/39（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R40（批 324）为 B22 收口轮 → 终稿 `b22-final-2026-12-29.md` + 里程碑 CI 查询 + 自动开 B23；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
