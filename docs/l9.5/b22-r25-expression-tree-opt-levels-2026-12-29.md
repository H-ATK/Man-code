# B22-R25（B22 第二十五轮；GAP-25 / GL-11j 批 309）——**表达式树（后缀建树/求值/高度/叶子/内部节点）4 O 级**（9 形状）；`miscompile_probes` 326/326；tests 2252；**B22 25/40**——2026-12-29

> **状态（B22-R25，2026-12-29）**：**B22 第二十五轮**（外部主线 AI 唯一 core writer，D459/D460；暂停后 R11 恢复；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI：B21 R1–R40 success（40）；B22 R1–R10 success（10）；B22 R11–R19 in_progress（9）（~19:12 查询）**；clean 0/25（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 309：表达式树）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r25/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r25_expression_tree_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_eval_1 | [3,4,+,2,*] | **14** |
  | T2_height_1 | 高 3 | **3** |
  | T3_leaves_1 | 叶 3 | **3** |
  | T4_eval_2 | [5,1,2,+,4,*,+,3,−] → 14 | **14** |
  | T5_height_2 | 高 5 | **5** |
  | T6_leaves_2 | 叶 5 | **5** |
  | T7_eval_3 | [8,2,/,3,−] → 1 | **1** |
  | T8_eval_4 | [9,3,*,2,+] → 29 | **29** |
  | T9_internal_2 | 内部节点 4 | **4** |
- **可用**：`expr(toks,n)` 后缀 token（非负=操作数；−1 +、−2 −、−3 ×、−4 ÷）；节点数组 `left/right/val/ev/h/lf/inn`（`[i64;32]`）；栈 `st[32]`/`sp`；叶 h=1；内部 h=1+max、lf 相加、inn=1+两子树；四则求值；返回 `[eval,height,leaves,internal]`。
- **注意**：单字符后缀 token（无中缀解析/括号/优先级）；整除；32 节点上限；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r380` + MD `批 309`；行数 129 不变；`miscompile_probes` 325→**326/326**；tests 2251→**2252**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 19:30`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~19:12）**：**B21 R1–R40 success（40）**；**B22 R1–R10 success（10）**；**B22 R11–R19 in_progress（9）**；R20 新 run 待跑；未见 failure；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/25（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R26（批 310）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
