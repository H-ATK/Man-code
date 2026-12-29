# B23-R17（B23 第十七轮；GAP-25 / GL-11j 批 341）——**ElGamal 加解密（公钥/随机 k/密文对/模逆/解密回原）4 O 级**（9 形状）；`miscompile_probes` 358/358；tests 2284；**B23 17/40**——2026-12-29

> **状态（B23-R17，2026-12-29）**：**B23 第十七轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ R14 起恢复自动续轮**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~20:35）：B21 R1–R40 success（40）；B22 R1–R29 success（29）；B22 R30–R39 in_progress（10）；R40 新 run 待跑；未见 failure；不 rerun**；clean 0/17（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 341：ElGamal 加解密）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r17/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r17_elgamal_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；p=23,g=5,x=6,k=3,m=7；第二组 k=5,m=11：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_y | y=8 | **8** |
  | T2_c1 | c1=10 | **10** |
  | T3_s | s=6 | **6** |
  | T4_c2 | c2=19 | **19** |
  | T5_dec_shared | 6 | **6** |
  | T6_inv | 4 | **4** |
  | T7_m_dec | m'=7 | **7** |
  | T8_roundtrip_ok | 1 | **1** |
  | T9_c2_second | 15 | **15** |
- **可用**：`pw(base,e,m)`；`y=pw(g,x,p)`；`c1=pw(g,k,p)`；`s=pw(y,k,p)`；`c2=(m*s)%p`；解密 `s2=pw(c1,x,p)`；`inv=pw(s2,p−2,p)`（费马逆元）；`m'=(c2*inv)%p`；往返比较；第二组 k=5,m=11。
- **注意**：仅小素数 p=23、固定 x/k/m；无随机源/填充/大数/CCA 安全；教学用；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r412` + MD `批 341`；行数 129 不变；`miscompile_probes` 357→**358/358**；tests 2283→**2284**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 21:52`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~20:35）**：**B21 R1–R40 success（40）**；**B22 R1–R29 success（29）**；**B22 R30–R39 in_progress（10）**；R40 新 run 待跑；未见 failure；不 rerun。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/17（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R18（批 342）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
