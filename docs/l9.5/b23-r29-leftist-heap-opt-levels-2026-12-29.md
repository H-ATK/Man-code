# B23-R29（B23 第二十九轮；GAP-25 / GL-11j 批 353）——**左偏树/可并堆（节点 dist/右链合并/迭代栈/插入与弹出最小）4 O 级**（9 形状）；`miscompile_probes` 370/370；tests 2296；**B23 29/40**——2026-12-29

> **状态（B23-R29，2026-12-29）**：**B23 第二十九轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ R14 起恢复自动续轮**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~22:00，runs 2645–2684）：B23 R1–R8 success（8）；B23 R9–R13、R15–R19 in_progress（10）；R14 无独立 run（Lead D461 [skip ci]）；R20 待跑；B22 R19–R40 success（22，窗口）；B21 R1–R40 success（40，前次）；未见 failure；不 rerun**；clean 0/29（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 353：左偏树/可并堆）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r29/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r29_leftist_heap_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；插入 keys [5,3,8,1,7,2]：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_root_val | 1 | **1** |
  | T2_n_nodes | 6 | **6** |
  | T3_pop0 | 1 | **1** |
  | T4_pop1 | 2 | **2** |
  | T5_pop2 | 3 | **3** |
  | T6_pop3 | 5 | **5** |
  | T7_pop4 | 7 | **7** |
  | T8_pop5 | 8 | **8** |
  | T9_pop_sum | 26 | **26** |
- **可用**：`val/lc/rc/dist` 数组（0 为空，dist[0]=0）；**迭代 merge**：`x=a,y=b,sp=0`；当 x,y 非 0：若 `val[x]>val[y]` 交换；压 x 入栈 `stk[sp]=x`；`x=rc[x]`；循环后 `r = x!=0 ? x : y`；回溯出栈：`rc[n]=r`；若 `dist[lc[n]]<dist[rc[n]]` 交换左右；`dist[n]=dist[rc[n]]+1`；`r=n`；最终 root=r。**插入** = merge(root, 新节点)；**弹出最小** = 记 val[root]，再 merge(lc[root],rc[root])；插入 6 键后连弹 6 次。
- **注意**：固定 6 键/数组容量 32；迭代实现避免函数内改数组；未测删除任意节点/合并两棵大树；输入写死；exit code 低 8 位。
- **事故（如实）**：一次定向测试 `-Os` 因 stale temp 目录 `Temp\lanc-32256\a.out`（R39 B 树 kill 的 lanc PID 32256；PID 复用）permission denied 失败；重跑通过（22.3s）；非产品失败。
- **矩阵**：JSON `summary.r424` + MD `批 353`；行数 129 不变；`miscompile_probes` 369→**370/370**；tests 2295→**2296**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **CI 查询（~22:00，runs 2645–2684）**：B23 R1–R8 success（8）；R9–R13、R15–R19 in_progress（10）；R14 无独立 run（Lead D461 `[skip ci]`）；R20 待跑；B22 R19–R40 success（22，窗口内）；B21 R1–R40 success（40，前次）；未见 failure；不 rerun。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/29（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R30（批 354；**30/40 里程碑**）→ 里程碑 CI 查询；B23-R31 起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
