# B22-R35（B22 第三十五轮；GAP-25 / GL-11j 批 319）——**读者-写者问题（写者优先读写锁/读者计数/等待队列/授予计数）4 O 级**（9 形状）；`miscompile_probes` 336/336；tests 2262；**B22 35/40**——2026-12-29

> **状态（B22-R35，2026-12-29）**：**B22 第三十五轮**（外部主线 AI 唯一 core writer，D459/D460；暂停后 R11 恢复；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI 查询（~19:47）：B21 R1–R40 success（40）；B22 R1–R14 success（14）；B22 R15–R27 in_progress（13）；未见 failure；不 rerun**；clean 0/35（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 319：读者-写者读写锁）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r35/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r35_reader_writer_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；12 步序列 [R,R,W,R,r,r,W,R,w,w,r,r]；ops 1=R+、2=W+、3=r−、4=w−：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_readers_a2 | 步 2 后 readers | **2** |
  | T2_ww_a3 | 步 3 后 waiting_writers | **1** |
  | T3_wr_a4 | 步 4 后 waiting_readers | **1** |
  | T4_wa_a6 | 步 6 后 writer_active | **1** |
  | T5_gw_a9 | 步 9 后写授予数 | **2** |
  | T6_ww_a8 | 步 8 后 waiting_writers | **1** |
  | T7_wr_a8 | 步 8 后 waiting_readers | **2** |
  | T8_readers_a10 | 步 10 后 readers | **2** |
  | T9_total_grants | 读 4+写 2 | **6** |
- **可用**：状态 r/wa/wr/ww/gr/gw；写者优先：读者到达需 `wa==0 && ww==0`；读者离开 r==0 且 ww>0 授写者；写者离开先授等待写者、否则 `r=wr; gr+=r; wr=0`；`h[78]`（13 步×6 字段）记录；`if/else if` 链。
- **注意**：顺序模拟（非并发线程/无调度竞态）；固定 12 步序列；写者优先策略；无公平性/饥饿分析；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r390` + MD `批 319`；行数 129 不变；`miscompile_probes` 335→**336/336**；tests 2261→**2262**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 20:11`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~19:47）**：**B21 R1–R40 success（40）**；**B22 R1–R14 success（14）**；**B22 R15–R27 in_progress（13）**；R28 新 run 待跑；未见 failure；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/35（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R36（批 320）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
