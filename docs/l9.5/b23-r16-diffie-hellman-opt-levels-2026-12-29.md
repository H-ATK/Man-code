# B23-R16（B23 第十六轮；GAP-25 / GL-11j 批 340）——**Diffie-Hellman 密钥交换（模幂/公开值/共享密钥/一致性）4 O 级**（9 形状）；`miscompile_probes` 357/357；tests 2283；**B23 16/40**——2026-12-29

> **状态（B23-R16，2026-12-29）**：**B23 第十六轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ R14 起恢复自动续轮**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~20:35）：B21 R1–R40 success（40）；B22 R1–R29 success（29）；B22 R30–R39 in_progress（10）；R40 新 run 待跑；未见 failure；不 rerun**；clean 0/16（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 340：Diffie-Hellman）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r16/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r16_diffie_hellman_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；p=23,g=5,a=6,b=15 与 p=47,g=5,a=7,b=11：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_A | A=8 | **8** |
  | T2_B | B=19 | **19** |
  | T3_shared_alice | 2 | **2** |
  | T4_shared_bob | 2 | **2** |
  | T5_shared_equal | 1 | **1** |
  | T6_AB_mod_p | 14 | **14** |
  | T7_g_ab_mod_p | 14 | **14** |
  | T8_A2 | 11 | **11** |
  | T9_shared2 | 39 | **39** |
- **可用**：`pw(base,e,m)` 逐次乘 `r=(r*base)%m`（小指数 ≤21，无溢出）；`A=pw(g,a,p)`、`B=pw(g,b,p)`、`s1=pw(B,a,p)`、`s2=pw(A,b,p)`；相等标志；`(A*B)%p` 与 `pw(g,a+b,p)` 对照；第二组 p=47。
- **注意**：仅小素数（23/47）与固定私钥；无大数/安全素数/椭圆/中间人/签名；教学用；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r411` + MD `批 340`；行数 129 不变；`miscompile_probes` 356→**357/357**；tests 2282→**2283**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 21:49`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~20:35）**：**B21 R1–R40 success（40）**；**B22 R1–R29 success（29）**；**B22 R30–R39 in_progress（10）**；R40 新 run 待跑；未见 failure；不 rerun。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/16（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R17（批 341）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
