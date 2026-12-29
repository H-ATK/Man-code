# B22-R24（B22 第二十四轮；GAP-25 / GL-11j 批 308）——**模幂与 RSA（快速幂/扩展欧几里得求逆元/加解密）4 O 级**（9 形状）；`miscompile_probes` 325/325；tests 2251；**B22 24/40**——2026-12-29

> **状态（B22-R24，2026-12-29）**：**B22 第二十四轮**（外部主线 AI 唯一 core writer，D459/D460；暂停后 R11 恢复；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI：B21 R1–R40 success（40）；B22 R1–R10 success（10）；B22 R11–R19 in_progress（9）（~19:12 查询）**；clean 0/24（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 308：模幂与 RSA）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r24/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r24_rsa_modpow_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；RSA 小参数 p=61,q=53,n=3233,φ=3120,e=17,d=2753：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_pow_3_5_mod7 | 3⁵ mod 7 | **5** |
  | T2_pow_2_10_mod1000 | 2¹⁰ mod 1000 | **24** |
  | T3_phi_div16 | φ/16 | **195** |
  | T4_e | e=17 | **17** |
  | T5_n_mod256 | n=3233 %256 | **161** |
  | T6_c_mod256 | 65¹⁷ mod 3233=2790 %256 | **230** |
  | T7_decrypt | 2790²⁷⁵³ mod 3233 | **65** |
  | T8_inv_mod256 | d=2753 %256 | **193** |
  | T9_gcd | gcd(17,3120) | **1** |
- **可用**：`modpow(b,e,m)`（`exp%2==1 → res=res*base%m`；`base=base*base%m`；`exp/=2`）；`invmod(a,m)` 迭代扩展欧几里得（`t/newt/r/newr`；负 t 加 m）；`gcd` 欧几里得。
- **注意**：小整数（不涉大数/字节编码/PKCS#1）；无填充；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r379` + MD `批 308`；行数 129 不变；`miscompile_probes` 324→**325/325**；tests 2250→**2251**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 19:26`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~19:12）**：**B21 R1–R40 success（40）**；**B22 R1–R10 success（10）**；**B22 R11–R19 in_progress（9）**；R20 新 run 待跑；未见 failure；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/24（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R25（批 309）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
