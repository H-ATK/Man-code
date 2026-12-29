# B23-R4（B23 第四轮；GAP-25 / GL-11j 批 328）——**ID3 信息熵与信息增益（log2 定点表/条件熵/加权/增益）4 O 级**（9 形状）；`miscompile_probes` 345/345；tests 2271；**B23 4/40**——2026-12-29

> **状态（B23-R4，2026-12-29）**：**B23 第四轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~20:35）：B21 R1–R40 success（40）；B22 R1–R29 success（29）；B22 R30–R39 in_progress（10）；R40 新 run 待跑；未见 failure；不 rerun**；clean 0/4（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 328：ID3 信息熵/信息增益）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r4/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r4_id3_entropy_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；14 样本 9 正 5 负（×100 定点）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_ent_root | H(14,9) | **95** |
  | T2_ent_sunny | H(5,2) | **98** |
  | T3_ent_overcast | H(4,4) | **0** |
  | T4_ent_rain | H(5,3) | **98** |
  | T5_weighted_outlook | 加权熵 | **70** |
  | T6_gain_outlook | 增益 25 | **25** |
  | T7_weighted_humidity | 加权熵 | **79** |
  | T8_gain_humidity | 增益 16 | **16** |
  | T9_ent_10_5 | H(10,5) | **100** |
- **可用**：`ent(n,p,lg) = lg[n] − (p·lg[p] + (n−p)·lg[n−p]) / n`（×100 定点）；`lg = [0,0,100,158,200,232,258,281,300,317,332,346,358,370,381]`（round(log2(k)·100) 查表）；加权 `(n1·H1 + n2·H2)/N`；增益 `root − weighted`。
- **注意**：定点近似（×100 取整，非精确数学熵；H(root)=0.95 位、outlook 增益 0.25 位）；12/14 数据点固定（9 正 5 负）；无完整树/连续阈值/剪枝；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r399` + MD `批 328`；行数 129 不变；`miscompile_probes` 344→**345/345**；tests 2270→**2271**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 20:51`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~20:35）**：**B21 R1–R40 success（40）**；**B22 R1–R29 success（29）**；**B22 R30–R39 in_progress（10）**；R40 新 run 待跑；未见 failure；不 rerun。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/4（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R5（批 329）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
