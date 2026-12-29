# B22-R16（B22 第十六轮；GAP-25 / GL-11j 批 300）——**银行家算法（安全序列/Need/Work/资源释放）4 O 级**（9 形状）；`miscompile_probes` 317/317；tests 2243；**B22 16/40**——2026-12-29

> **状态（B22-R16，2026-12-29）**：**B22 第十六轮**（外部主线 AI 唯一 core writer，D459/D460；暂停后 R11 恢复；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI：B21 R1–R40 success（40）；B22 R1–R10 success（10）；R11 新 run 待跑（~18:47 查询）**；clean 0/16（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 300：银行家算法）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r16/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r16_banker_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；5 进程 3 资源（Avail [3,3,2]，经典快照）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_need_p0_r0 | Need[0][0]=7 | **7** |
  | T2_need_p2_r1 | Need[2][1]=0 | **0** |
  | T3_safe_first | 首进程 P1 | **1** |
  | T4_safe_count | 安全序列长 5 | **5** |
  | T5_safe_last | 末进程 P2 | **2** |
  | T6_work0 | 完成 Work[0]=10 | **10** |
  | T7_work1 | 完成 Work[1]=5 | **5** |
  | T8_order_code | seq0·10+seq1=13 | **13** |
  | T9_need_total | ΣNeed=35 | **35** |
- **可用**：扁平 `alloc[15]`/`mx[15]`（进程×3 资源）；Need 现算 `mx−alloc`；`finish[5]`、`work[3]`、`seq[5]`；`changed` 外循环 + 内层找可满足进程（`need<=work` 三项）→ 释放 `work+=alloc`；结果打包 `[i64;16]`。
- **注意**：固定 5 进程 3 资源（经典快照）；未测不安全状态/拒绝请求；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r371` + MD `批 300`；行数 129 不变；`miscompile_probes` 316→**317/317**；tests 2242→**2243**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 19:01`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~18:47）**：**B21 R1–R40 success（40）**；**B22 R1–R10 success（10）**；R11 新 run 待跑；未见 failure；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/16（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R17（批 301）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
