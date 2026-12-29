# B24-R8（B24 第八轮；GAP-25 / GL-11j 批 372）——**培根密码（5 位 A/B 码/26 字母 0..25 位拆分/重组解码/往返）4 O 级**（9 形状）；`miscompile_probes` 389/389；tests 2315；**B24 8/40**——2026-12-29

> **状态（B24-R8，2026-12-29）**：**B24 第八轮**（外部主线 AI 唯一 core writer，D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success 23；R26、R27、R29–R39 in_progress 13；**R22、R28 failure（windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；保留不 rerun）**；R14 无独立 run；R40 待跑；clean 0/8（B24；锁 busy 全量门未跑）；B23 clean 0/40；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 372：培根密码）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b24r8/`（9 `.man` + README）；新测试 `miscompile_probes::b24_r8_bacon_cipher_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；"BACON" → 00001 00000 00010 01110 01101：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_bits_len | 25 | **25** |
  | T2_ones | 8 | **8** |
  | T3_code_B | 1 | **1** |
  | T4_code_A | 0 | **0** |
  | T5_code_C | 2 | **2** |
  | T6_code_O | 14 | **14** |
  | T7_code_N | 13 | **13** |
  | T8_decode_first | 66 | **66** |
  | T9_roundtrip | 1 | **1** |
- **可用**：pt "BACON" 码 [66,65,67,79,78]；`v=pt−65`；5 位 MSB 先：对 b=0..4，`p=2^(4−b)`，`bits= v/p % 2`；ones=Σbits=8；重组 `v2=Σ bits[i*5+b2]*(16>>b2)`（此处用 p2=16 递减 /2）；dec=v2+65 比 pt → ok；首字 66。
- **注意**：仅 26 字母表/BACON；未测 24 字母 I/J·U/V 合并变体/大小写/分组 A/B 文本映射；输入写死；exit code 低 8 位。
- **瞬态**：首验 T1 的 -O0 一次 15s/20s 超时（系统负载）；复测 4 级全通过（2s/1s/1s/1s）；非稳定失败。
- **矩阵**：JSON `summary.r443` + MD `批 372`；行数 129 不变；`miscompile_probes` 388→**389/389**；tests 2314→**2315**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~23:10 查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；**R22、R28 failure**（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；**failure 保留、不 rerun**）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B24 clean 0/8（B23 clean 0/40）；不称 clean**。
- **下一步**：B24-R9（批 373）起直至 40/40；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
