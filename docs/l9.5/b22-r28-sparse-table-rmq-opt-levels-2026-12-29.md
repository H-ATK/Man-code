# B22-R28（B22 第二十八轮；GAP-25 / GL-11j 批 312）——**RMQ 稀疏表（ST 预处理/区间最小/区间最大/floor log2）4 O 级**（9 形状）；`miscompile_probes` 329/329；tests 2255；**B22 28/40**——2026-12-29

> **状态（B22-R28，2026-12-29）**：**B22 第二十八轮**（外部主线 AI 唯一 core writer，D459/D460；暂停后 R11 恢复；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI 查询（~19:47，runs 2629–2653）：B21 R1–R40 success（40）；B22 R1–R14 success（14）；B22 R15–R27 in_progress（13）；R28 新 run 待跑；未见 failure；不 rerun**；clean 0/28（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 312：RMQ 稀疏表）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r28/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r28_sparse_table_rmq_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；a=[5,2,8,6,3,7,1,4]：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_min_0_7 | 整段最小 1 | **1** |
  | T2_min_2_4 | [8,6,3] → 3 | **3** |
  | T3_max_1_5 | [2,8,6,3,7] → 8 | **8** |
  | T4_min_3_3 | 单点 6 | **6** |
  | T5_log2_8 | floor log2 8 = 3 | **3** |
  | T6_min_4_7 | [3,7,1,4] → 1 | **1** |
  | T7_max_0_3 | [5,2,8,6] → 8 | **8** |
  | T8_min_0_2 | [5,2,8] → 2 | **2** |
  | T9_max_6_7 | [1,4] → 4 | **4** |
- **可用**：`build`/`buildmax` 建 ST（`k=1..3`：`st[k*8+i]=op(st[(k-1)*8+i], st[(k-1)*8+i+2^(k-1)])`）；`qmin`/`qmax`（k=floor log2(len)；两段 `st[k*8+l]` 与 `st[k*8+r-2^k+1]`）；`lg`；**用 `p2` 数组代替移位**（`<<` 两侧需 u32，`1i64<<n` 报 E-TYPE-MISMATCH → `[1,2,4,8,16]` 查表）；**`&[i64; 8]`/`&[i64; 32]` 形参不可下标 → 用 `&[i64]` 切片**；guard 读取 st/sm 防 unused。
- **注意**：固定 8 元素/4 层；闭区间；无更新；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r383` + MD `批 312`；行数 129 不变；`miscompile_probes` 328→**329/329**；tests 2254→**2255**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 19:46`（Asia/Shanghai）。CI 查询一次 IncompleteRead，重试成功；不逐轮轮询；CI failure 保留不自动 rerun。
- **CI 查询（~19:47）**：**B21 R1–R40 success（40）**；**B22 R1–R14 success（14）**；**B22 R15–R27 in_progress（13）**；R28 新 run 待跑；未见 failure。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/28（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R29（批 313）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
