# B23-R12（B23 第十二轮；GAP-25 / GL-11j 批 336）——**ChaCha20 轮函数（quarter round/列轮/对角轮/10 双轮/加原态）4 O 级**（9 形状）；`miscompile_probes` 353/353；tests 2279；**B23 12/40**——2026-12-29

> **状态（B23-R12，2026-12-29）**：**B23 第十二轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~20:35）：B21 R1–R40 success（40）；B22 R1–R29 success（29）；B22 R30–R39 in_progress（10）；R40 新 run 待跑；未见 failure；不 rerun**；clean 0/12（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 336：ChaCha20 轮函数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r12/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r12_chacha20_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；常量+密钥 1..8+counter0+nonce 9,10,11：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_qr_a | 236 | **236** |
  | T2_qr_b | 30 | **30** |
  | T3_qr_c | 52 | **52** |
  | T4_qr_d | 191 | **191** |
  | T5_col_state1 | 183 | **183** |
  | T6_dbl_state0 | 74 | **74** |
  | T7_dbl_state15 | 73 | **73** |
  | T8_block0 | 3 | **3** |
  | T9_block_sum | 144 | **144** |
- **可用**：`qr(a,b,c,d)` 返回 `[i64;4]`（32 位 `& 4294967295`；rotl 16/12/8/7 用 `((x*k)&mask)|(x/k2)` 乘除代移位）；`cidx`/`didx` 16 元素索引表驱动列轮/对角轮；循环里先取索引再调用 `qr` 回写 4 槽；10 双轮=20 轮；`block = (w + s0) & mask`；`%256` 取低字节入 exit。
- **注意**：非 RFC 8439 标准密钥/向量（自选 key 1..8、nonce 9..11、counter 0，仅低字节探针）；未测字节流 XOR/加密；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r407` + MD `批 336`；行数 129 不变；`miscompile_probes` 352→**353/353**；tests 2278→**2279**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 21:33`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~20:35）**：**B21 R1–R40 success（40）**；**B22 R1–R29 success（29）**；**B22 R30–R39 in_progress（10）**；R40 新 run 待跑；未见 failure；不 rerun。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/12（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R13（批 337）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
