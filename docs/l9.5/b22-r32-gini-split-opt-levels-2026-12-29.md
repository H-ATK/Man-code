# B22-R32（B22 第三十二轮；GAP-25 / GL-11j 批 316）——**决策树 Gini 不纯度与分裂增益（加权 Gini/gain/增益比/argmax）4 O 级**（9 形状）；`miscompile_probes` 333/333；tests 2259；**B22 32/40**——2026-12-29

> **状态（B22-R32，2026-12-29）**：**B22 第三十二轮**（外部主线 AI 唯一 core writer，D459/D460；暂停后 R11 恢复；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI 查询（~19:47）：B21 R1–R40 success（40）；B22 R1–R14 success（14）；B22 R15–R27 in_progress（13）；未见 failure；不 rerun**；clean 0/32（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 316：Gini 不纯度与分裂增益）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r32/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r32_gini_split_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_gini_root | gini(10,6) | **48** |
  | T2_gini_4_1 | gini(5,4) | **32** |
  | T3_gini_3_2 | gini(5,3) | **48** |
  | T4_gini_4_4 | gini(8,4) | **50** |
  | T5_weighted_a | (5·48+5·48)/10 | **48** |
  | T6_weighted_b | (5·32+5·32)/10 | **32** |
  | T7_gain_a | 48−48 | **0** |
  | T8_gain_b | 48−32 | **16** |
  | T9_gain_ratio | 16·100/48 | **33** |
- **可用**：`gini(n,p)=100 − p²·100/n² − (n−p)²·100/n²`（×100 截断）；`weighted=(n1·g1+n2·g2)/(n1+n2)`；gain=root−weighted；gain ratio=gain·100/root；guard 读取全部中间量防 unused。
- **注意**：×100 整数截断；仅两个二分裂（A=(5,3)+(5,3)、B=(5,4)+(5,4)）与四个 Gini 点；未实现完整树/多类别/连续阈值；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r387` + MD `批 316`；行数 129 不变；`miscompile_probes` 332→**333/333**；tests 2258→**2259**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 19:59`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~19:47）**：**B21 R1–R40 success（40）**；**B22 R1–R14 success（14）**；**B22 R15–R27 in_progress（13）**；R28 新 run 待跑；未见 failure；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/32（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R33（批 317）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
