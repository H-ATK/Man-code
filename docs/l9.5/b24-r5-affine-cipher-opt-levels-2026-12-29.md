# B24-R5（B24 第五轮；GAP-25 / GL-11j 批 369）——**仿射密码（E(x)=(5x+8) mod 26/逆元 a⁻¹=21/解密/往返/字符和）4 O 级**（9 形状）；`miscompile_probes` 386/386；tests 2312；**B24 5/40**——2026-12-29

> **状态（B24-R5，2026-12-29）**：**B24 第五轮**（外部主线 AI 唯一 core writer，D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success 23；R26、R27、R29–R39 in_progress 13；**R22、R28 failure（windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；保留不 rerun）**；R14 无独立 run；R40 待跑；clean 0/5（B24；锁 busy 全量门未跑）；B23 clean 0/40；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 369：仿射密码）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b24r5/`（9 `.man` + README）；新测试 `miscompile_probes::b24_r5_affine_cipher_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；明文 "AFFINE"(6)：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_c0 | 73 | **73** |
  | T2_c1 | 72 | **72** |
  | T3_c3 | 87 | **87** |
  | T4_inva | 21 | **21** |
  | T5_invb | 14 | **14** |
  | T6_roundtrip | 1 | **1** |
  | T7_ct_sum_mod256 | 201 | **201** |
  | T8_len | 6 | **6** |
  | T9_dec_first | 65 | **65** |
- **可用**：`norm(x,m)` 负余归正；pt "AFFINE" 码 [65,70,70,73,78,69]；`ct=norm(a*(x−65)+b,26)+65`（a=5,b=8）；`inva` 暴力 1..25 找 `a*i%26==1` → 21；`invb=norm(−inva*b,26)`=14；解密 `norm(inva*((c−65)−b),26)+65`；往返全等 → ok=1；csum=457→201；len 6；首字 65。
- **注意**：仅 a=5,b=8/明文 AFFINE；a 需 gcd(a,26)=1（本数据成立）；未测全部 12 个可逆 a/非字母/空格；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r440` + MD `批 369`；行数 129 不变；`miscompile_probes` 385→**386/386**；tests 2311→**2312**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~23:10 查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；**R22、R28 failure**（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；**failure 保留、不 rerun**）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B24 clean 0/5（B23 clean 0/40）；不称 clean**。
- **下一步**：B24-R6（批 370）起直至 40/40；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
