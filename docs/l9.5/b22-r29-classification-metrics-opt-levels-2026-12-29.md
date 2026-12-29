# B22-R29（B22 第二十九轮；GAP-25 / GL-11j 批 313）——**分类评估指标（混淆矩阵/准确率/精确率/召回率/F1/特异度/FPR/FNR）4 O 级**（9 形状）；`miscompile_probes` 330/330；tests 2256；**B22 29/40**——2026-12-29

> **状态（B22-R29，2026-12-29）**：**B22 第二十九轮**（外部主线 AI 唯一 core writer，D459/D460；暂停后 R11 恢复；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI 查询（~19:47）：B21 R1–R40 success（40）；B22 R1–R14 success（14）；B22 R15–R27 in_progress（13）；未见 failure；不 rerun**；clean 0/29（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 313：分类评估指标）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r29/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r29_classification_metrics_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；TP=40, FP=10, FN=20, TN=30：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_accuracy | (40+30)/100 → 70 | **70** |
  | T2_precision | 40/50 → 80 | **80** |
  | T3_recall | 40/60 → 66 | **66** |
  | T4_specificity | 30/40 → 75 | **75** |
  | T5_f1 | 80/(80+10+20) → 72 | **72** |
  | T6_support_pos | 40+20 | **60** |
  | T7_support_neg | 30+10 | **40** |
  | T8_fpr | 10/40 → 25 | **25** |
  | T9_fnr | 20/60 → 33 | **33** |
- **可用**：`ratio(a,b)=a*100/b`（整数向下取整）；准确率/精确率/召回率/特异度/F1（`2TP/(2TP+FP+FN)`）/FPR/FNR；`guard` 读取 tp/fp/fn_/tn 防 unused（`guard<0` 恒假）。
- **注意**：整数 ×100 截断（非四舍五入；recall 66.67→66、F1 72.7→72）；二分类；无宏平均/多分类/AUC；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r384` + MD `批 313`；行数 129 不变；`miscompile_probes` 329→**330/330**；tests 2255→**2256**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 19:49`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~19:47）**：**B21 R1–R40 success（40）**；**B22 R1–R14 success（14）**；**B22 R15–R27 in_progress（13）**；R28 新 run 待跑；未见 failure；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/29（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R30（批 314）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
