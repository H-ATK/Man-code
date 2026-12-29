# B22-R31（B22 第三十一轮；GAP-25 / GL-11j 批 315）——**朴素贝叶斯（拉普拉斯平滑/似然/后验/分类）4 O 级**（9 形状）；`miscompile_probes` 332/332；tests 2258；**B22 31/40**——2026-12-29

> **状态（B22-R31，2026-12-29）**：**B22 第三十一轮**（外部主线 AI 唯一 core writer，D459/D460；暂停后 R11 恢复；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI 查询（~19:47）：B21 R1–R40 success（40）；B22 R1–R14 success（14）；B22 R15–R27 in_progress（13）；未见 failure；不 rerun**；clean 0/31（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 315：朴素贝叶斯）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r31/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r31_naive_bayes_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；spam30/ham20；free 25/3；meeting 5/18；|V|=2：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_s_free | P(free\|spam) 分子 26 | **26** |
  | T2_h_free | P(free\|ham) 分子 4 | **4** |
  | T3_sdenom | spam 分母 32 | **32** |
  | T4_hdenom | ham 分母 22 | **22** |
  | T5_s_meet | P(meeting\|spam) 分子 6 | **6** |
  | T6_h_meet | P(meeting\|ham) 分子 19 | **19** |
  | T7_post_spam | 后验×100 截断 75 | **75** |
  | T8_post_ham | 后验×100 截断 24 | **24** |
  | T9_pred | argmax → spam 1 | **1** |
- **可用**：Laplace 分子 `(count+1)`、分母 `(class_n+|V|)`；`sc_s=spam_n*s_free*s_meet`、`sc_h=ham_n*h_free*h_meet`；`ratio(a,b)=a*100/b`；`guard=sd+hd+sc_s+sc_h` 防 unused；**`return if … {} else {}` 不可（E-PARSE-EXPR）→ 用 `if … { return 1 }` 语句**。
- **注意**：整数截断（后验 75+24=99）；词表 2 词；只测 2 词全文；二分类；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r386` + MD `批 315`；行数 129 不变；`miscompile_probes` 331→**332/332**；tests 2257→**2258**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 19:56`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~19:47）**：**B21 R1–R40 success（40）**；**B22 R1–R14 success（14）**；**B22 R15–R27 in_progress（13）**；R28 新 run 待跑；未见 failure；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/31（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R32（批 316）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
