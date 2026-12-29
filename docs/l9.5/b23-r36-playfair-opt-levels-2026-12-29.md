# B23-R36（B23 第三十六轮；GAP-25 / GL-11j 批 360）——**Playfair 双字母密码（关键字方阵/去重/I-J 合并/同行右移/同列下移/矩形互换）4 O 级**（9 形状）；`miscompile_probes` 377/377；tests 2303；**B23 36/40**——2026-12-29

> **状态（B23-R36，2026-12-29）**：**B23 第三十六轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ R14 起恢复自动续轮**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~22:40，runs 2655–2694）：B23 R1–R13、R15、R17 success（15）；R16、R18–R21、R23–R29 in_progress（12）；R22 failure（run 2687，windows-latest 的 LLVM/QEMU 设置步失败；另 3 job success；tests skipped；failure 保留不 rerun）；R14 无独立 run（Lead D461 [skip ci]）；R30 待跑；B22 窗口 R29–R40 success（12）；B21 success 40（前次）**；clean 0/36（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 360：Playfair 双字母密码）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r36/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r36_playfair_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_ct_len | 12 | **12** |
  | T2_ct0 | 71 | **71** |
  | T3_ct1 | 65 | **65** |
  | T4_ct2 | 84 | **84** |
  | T5_ct_last | 65 | **65** |
  | T6_ct_sum_mod256 | 154 | **154** |
  | T7_sq_0_0 | 77 | **77** |
  | T8_sq_2_2 | 71 | **71** |
  | T9_pairs | 6 | **6** |
- **可用**：`sq[25]`（5×5）；key "MONARCHY" 码 [77,79,78,65,82,67,72,89]，alpha A–Z 去 J；先 key 去重填入 n→再补字母表；`find(sq,ch)` 返回下标；`ra=ia/5, ca=ia%5`；加密对：同 row → 右移 `(ca+1)%5`；同 col → 下移 `(ra+1)%5`；否则矩形互换 `sq[ra*5+cb]`、`sq[rb*5+ca]`；明文 "INSTRUMENTSX" 码数组（含 X 补齐）；ct 数组 12；sum%256；pairs=6。
- **注意**：仅 1 组 key/明文（经典 MONARCHY / INSTRUMENTSX）；未测 J 处理/重复字母插 X 规则全流程/解密；无密钥安全；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r431` + MD `批 360`；行数 129 不变；`miscompile_probes` 376→**377/377**；tests 2302→**2303**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~22:40 里程碑查询）/ 门 / 锁
- **CI 查询（~22:40，runs 2655–2694）**：B23 **R1–R13、R15、R17 success（15）**；**R16、R18–R21、R23–R29 in_progress（12）**；**R22 failure（run 2687，commit 8d61459f）**——windows-latest job 在 **“LLVM 23.1.7 + QEMU (Windows test oracle)”设置步失败**，该 job Format/Clippy/Tests 被 skipped；其余 3 job success → **非测试断言失败（工具链/环境设置步）**；**failure 保留、不 rerun（按规则）**；R14 无独立 run（Lead D461 [skip ci]）；B22 窗口 R29–R40 success（12；B22 全 40 success）；B21 R1–R40 success（40，前次）。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/36（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R37（批 361）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
