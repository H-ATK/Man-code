# B21-R29（B21 第二十九轮；GAP-25 / GL-11j 批 273）——**AVL 旋转与平衡 4 O 级**（9 形状：高度、BF、LL/RR 单旋、LR/RL 双旋、旋转后 BF、平衡判定、LR 后高度）；`miscompile_probes` 290/290；tests 2216；B21 29/40——2026-12-29

> **状态（B21-R29，2026-12-29）**：**B21 第二十九轮**（外部主线 AI 接回唯一 core writer，D459/D460）；B20 40/40 收口 `c933bed3`；**CI：B21 success 14 轮（R1–R14）**；clean 0/29（锁 busy、全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 273：AVL 旋转与平衡）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b21r29/`（9 `.man` + README）；新测试 `miscompile_probes::b21_r29_avl_rotations_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_height | 30(20(10,25),40) → 高 3 | **3** |
  | T2_balance_factor | 根 30 BF = h(左2)−h(右1) | **1** |
  | T3_rotate_right | LL 树右旋后根键 | **20** |
  | T4_rotate_left | RR 树左旋后根键 | **30** |
  | T5_lr_rotation | 30←10→20 左旋 10 再右旋 30 → 根 | **20** |
  | T6_rl_rotation | 10→30←20 右旋 30 再左旋 10 → 根 | **20** |
  | T7_bf_after_rotate | LR 后根 20（子 10、30）BF | **0** |
  | T8_is_balanced | 平衡→1（×10）+ 不平衡（30-20-10-5 链）→0 | **10** |
  | T9_height_after_lr | LR 后高度 | **2** |
- **可用**：`k`/`l`/`r` 数组（0=空，节点 1..5）+ `root: usize`；递归 `h(i,&l,&r)`；`bal` 递归平衡判定；`absv`；单旋 3 行（`nr=l[root]; l[root]=r[nr]; r[nr]=root; root=nr`）；LR/RL 双旋就地改指针；`root as i64`。
- **注意**：静态小树上的旋转/平衡函数（未实现递归插入+自动再平衡）；数组大小 6 固定；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r344` + MD `批 273`；行数 129 不变；`miscompile_probes` 289→**290/290**；tests 2215→**2216**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 12:54`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**B21 success 14 轮（R1–R14）**；R15–R28 待回填；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B21 clean 0/29；不称 clean**。
- **下一步**：B21-R30（批 274）起继续；B21 40/40 后不停、自动开 B22 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
