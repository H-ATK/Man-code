# B23-R33（B23 第三十三轮；GAP-25 / GL-11j 批 357）——**罗马数字转换（贪心符号表/字符长度/减法规则解码/规范化校验）4 O 级**（9 形状）；`miscompile_probes` 374/374；tests 2300；**B23 33/40**——2026-12-29

> **状态（B23-R33，2026-12-29）**：**B23 第三十三轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ R14 起恢复自动续轮**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~22:40，runs 2655–2694）：B23 R1–R13、R15、R17 success（15）；R16、R18–R21、R23–R29 in_progress（12）；R22 failure（run 2687，windows-latest 的 LLVM/QEMU 设置步失败；另 3 job success；tests skipped；failure 保留不 rerun）；R14 无独立 run（Lead D461 [skip ci]）；R30 待跑；B22 窗口 R29–R40 success（12）；B21 success 40（前次）**；clean 0/33（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 357：罗马数字转换）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r33/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r33_roman_numerals_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_len_1994 | 7 | **7** |
  | T2_len_2024 | 6 | **6** |
  | T3_len_4 | 2 | **2** |
  | T4_from_1994_mod256 | 202 | **202** |
  | T5_from_2024_mod256 | 232 | **232** |
  | T6_from_444_mod256 | 188 | **188** |
  | T7_match_known | 1 | **1** |
  | T8_len_match | 1 | **1** |
  | T9_invalid_IIII | 1 | **1** |
- **可用**：`roman_len(n)` 贪心表 vals[13]（1000,900,500,400,100,90,50,40,10,9,5,4,1）/ lens[13]（1,2,1,2,…）逐项减算长度；`rval(code)` 字符码→值（I73/V86/X88/L76/C67/D68/M77）；`from_roman(s,n)`：若 v<next → 减 v，否则加 v；数组 `s1..s5` 为 "MCMXCIV"/"MMXXIV"/"CDXLIV"/"XCIV"/"IIII" 字符码；`v1%256` 等压到 0..255；T7 已知解码匹配；T8 长度匹配；T9 `roman_len(from("IIII"))=2 != 4` → 非规范 1。
- **注意**：仅 1..3999 内的 4 个整数与 5 个串；未做完整合法性/边界 0/负数/超大/小写；表示法固定经典；输入写死；exit code 低 8 位。
- **教训**：`match` 是关键字（E-PARSE-TOKEN）→ 变量改名 `okm`。
- **矩阵**：JSON `summary.r428` + MD `批 357`；行数 129 不变；`miscompile_probes` 373→**374/374**；tests 2299→**2300**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~22:40 里程碑查询）/ 门 / 锁
- **CI 查询（~22:40，runs 2655–2694）**：B23 **R1–R13、R15、R17 success（15）**；**R16、R18–R21、R23–R29 in_progress（12）**；**R22 failure（run 2687，commit 8d61459f）**——windows-latest job 在 **“LLVM 23.1.7 + QEMU (Windows test oracle)”设置步失败**，该 job Format/Clippy/Tests 被 skipped；其余 3 job success → **非测试断言失败（工具链/环境设置步）**；**failure 保留、不 rerun（按规则）**；R14 无独立 run（Lead D461 [skip ci]）；B22 窗口 R29–R40 success（12；B22 全 40 success）；B21 R1–R40 success（40，前次）。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/33（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R34（批 358）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
