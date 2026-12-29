# B22-R11（B22 第十一轮；GAP-25 / GL-11j 批 295；暂停后恢复首轮）——**Blackjack / 21 点（A 软硬点数/爆牌/庄家补牌/比大小）4 O 级**（9 形状）；`miscompile_probes` 312/312；tests 2238；**B22 11/40**——2026-12-29

> **状态（B22-R11，2026-12-29）**：**B22 第十一轮**（外部主线 AI 唯一 core writer，D459/D460；**用户暂停（R10 后）→ 本轮恢复，从 B22-R11 继续**；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI 查询（约 18:47，runs 2623–2636）：B21 R1–R40 success（40）；B22 R1–R10 success（10）；R11 新 run 待跑；未见 failure；不 rerun**；clean 0/11（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 295：Blackjack / 21 点）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r11/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r11_blackjack_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；rank 编码 1=A,11=J,12=Q,13=K：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_total17 | [10,7] | **17** |
  | T2_ace21 | [10,A] | **21** |
  | T3_ace_flex16 | [10,5,A] → A 降 1 | **16** |
  | T4_two_aces21 | [A,A,9] | **21** |
  | T5_bust24 | [10,9,5] | **24** |
  | T6_soft18 | [A,7] | **18** |
  | T7_dealer_draw21 | 庄 [10,6] 抽 5 → 21 | **21** |
  | T8_dealer_bust26 | 庄 [10,6] 抽 10 → 26 | **26** |
  | T9_compare_win | 玩家 20 vs 庄 18 → 胜 | **1** |
- **可用**：`cval(r)`（A=11；10/J/Q/K=10；2–9 面值）；`total(cards,n)` 先按 A=11 求和，再 `while sum>21 && aces>0 { sum-=10; aces-=1 }` 软硬转换；`dealer(hand,hn,deck,dn)`：`while sum<17 && k<dn` 抽牌并同样降 A；比较返回 1/0/-1（负返回→exit 255）。
- **注意**：不看花色/分牌/双倍/保险/多副牌；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r366` + MD `批 295`；行数 129 不变；`miscompile_probes` 311→**312/312**；tests 2237→**2238**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁 / 恢复
- **读数**：`local 18:46`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（约 18:47，runs 2623–2636）**：**B21 R1–R40 success（40）**；**B22 R1–R10 success（10）**；R11 新 run 待跑；未见 failure；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/11（B21 clean 0/40）；不称 clean**。
- **恢复**：用户 13:5x 指令“本轮结束后先暂停”→ B22-R10 收口后暂停（goal paused）；18:44 goal 恢复（round 33），继续 **B22-R11（批 295）**；暂停记录已清（manifest `paused` 移除、state 回 ACTIVE）。
- **下一步**：B22-R12（批 296）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
