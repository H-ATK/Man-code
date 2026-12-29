# B22-R38（B22 第三十八轮；GAP-25 / GL-11j 批 322）——**动态分区内存分配（首次适应/最佳适应；整块分配）4 O 级**（9 形状）；`miscompile_probes` 339/339；tests 2265；**B22 38/40**——2026-12-29

> **状态（B22-R38，2026-12-29）**：**B22 第三十八轮**（外部主线 AI 唯一 core writer，D459/D460；暂停后 R11 恢复；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI 查询（~19:47）：B21 R1–R40 success（40）；B22 R1–R14 success（14）；B22 R15–R27 in_progress（13）；未见 failure；不 rerun**；clean 0/38（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 322：首次适应/最佳适应内存分配）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r38/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r38_fit_allocation_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；块 [10,50,20,30,60]，请求 [21,42,11,43]：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_ff_allocs | 首次适应成功 3 | **3** |
  | T2_ff_firstblock | 21 取首块 50 | **50** |
  | T3_ff_fails | 首次适应失败 1 | **1** |
  | T4_bf_allocs | 最佳适应成功 4 | **4** |
  | T5_bf_firstblock | 21 取块 30 | **30** |
  | T6_bf_fails | 0 | **0** |
  | T7_ff_remaining | 空闲块 10+30 | **40** |
  | T8_bf_remaining | 空闲块 10 | **10** |
  | T9_bf_firstrem | 30−21 | **9** |
- **可用**：`sim(blocks,reqs,nreqs,mode)` 返回 `[allocs,fails,firstblock,remaining,firstrem]`；`u[6]` 占用标志；首次适应取**最小下标**满足；最佳适应取**空闲块中最小 size** 满足；整块分配（不分割/不合并）；余量=空闲块合计；guard 读取 ff/bf 防 unused。
- **注意**：整块分配的内部碎片不计入剩余（剩余仅空闲块）；未模拟释放/合并/分裂；固定 5 块 4 请求；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r393` + MD `批 322`；行数 129 不变；`miscompile_probes` 338→**339/339**；tests 2264→**2265**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 20:23`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~19:47）**：**B21 R1–R40 success（40）**；**B22 R1–R14 success（14）**；**B22 R15–R27 in_progress（13）**；R28 新 run 待跑；未见 failure；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/38（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R39（批 323）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
