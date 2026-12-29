# B23-R7（B23 第七轮；GAP-25 / GL-11j 批 331）——**向量时钟（本地事件/发送接收合并/偏序 happens-before/并发判定）4 O 级**（9 形状）；`miscompile_probes` 348/348；tests 2274；**B23 7/40**——2026-12-29

> **状态（B23-R7，2026-12-29）**：**B23 第七轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~20:35）：B21 R1–R40 success（40）；B22 R1–R29 success（29）；B22 R30–R39 in_progress（10）；R40 新 run 待跑；未见 failure；不 rerun**；clean 0/7（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 331：向量时钟）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r7/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r7_vector_clock_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；3 进程 8 事件：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_c0_after_e4 | P0 发后 c0=2 | **2** |
  | T2_c1_after_e5_b | P1 收后 c1=2 | **2** |
  | T3_c0_after_e5 | e5 的 c0=2 | **2** |
  | T4_hb_e4_e5 | 发→收 1 | **1** |
  | T5_hb_e4_e6 | 并发 0 | **0** |
  | T6_hb_e6_e7 | P2 发→P1 收 1 | **1** |
  | T7_sum_e7 | (2,2,3) 和 7 | **7** |
  | T8_concurrent_e4_e6 | 并发标志 1 | **1** |
  | T9_hb_e1_e8 | P0 e1→e8 1 | **1** |
- **可用**：`hb_at(ev,i,j)` 对平铺向量 `ev[9×3]` 做逐分量 ≤ 比较：le=全部 a≤b 且 ge=全部 a≥b → hb=le&&!ge；并发 = hb(i,j)==0 && hb(j,i)==0；本地事件自增本人分量；接收先 `max` 合并消息向量再自增；发送 = 自增后发当前向量。
- **注意**：3 进程 8 事件固定脚本；只测 1 对并发/4 对 hb；无消息丢失/重排/进程崩溃；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r402` + MD `批 331`；行数 129 不变；`miscompile_probes` 347→**348/348**；tests 2273→**2274**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 21:03`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~20:35）**：**B21 R1–R40 success（40）**；**B22 R1–R29 success（29）**；**B22 R30–R39 in_progress（10）**；R40 新 run 待跑；未见 failure；不 rerun。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/7（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R8（批 332）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
