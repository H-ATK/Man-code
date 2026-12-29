# B25-R27（B25 第二十七轮；GAP-25 / GL-11j 批 431）——**梅森素数（M_p=2^p−1；p 为素数；试除判素 is_prime；p≤31 计数；mod256）4 O 级**（9 形状）；`miscompile_probes` 448/448；tests 2374；**B25 27/40**——2026-12-30

> **状态（B25-R27，2026-12-30）**：**B25 第二十七轮**（外部主线 AI 唯一 core writer，D459/D460；B24 40/40 收口 `17a52a76`/终稿 `b24-final-2026-12-30.md` 后不停自动开 B25）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 里程碑查询（~01:40）：B24 success 18；failure 2（R6/R7 windows 设置步，保留不 rerun）；in_progress 15；queued 5；B24 clean 0/40；B25 clean 0/27（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 431：梅森素数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b25r27/`（9 `.man` + README）；新测试 `miscompile_probes::b25_r27_mersenne_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位；M11 mod256=255）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_mp2_prime | 1 | **1** |
  | T2_mp7_prime | 1 | **1** |
  | T3_mp11_prime | 0 | **0** |
  | T4_mp13_prime | 1 | **1** |
  | T5_mp19_prime | 1 | **1** |
  | T6_mp23_prime | 0 | **0** |
  | T7_mp31_prime | 1 | **1** |
  | T8_count_mp_le_31 | 8 | **8** |
  | T9_mp11_mod256 | 255 | **255** |
- **可用**：`is_prime(x)`：x<2→0；偶→(x==2)；i=3 起步 2 至 i²≤x 试除；`mersenne(p)`：v=1 乘 2 p 次 −1；`mp(p)=is_prime(mersenne(p))`；ps=[2,3,5,7,11,13,17,19,23,29,31]；素数 p：2,3,5,7,13,17,19,31（8 个）；合数 p：11→2047=23·89、23→8388607、29→536870911；M11 mod256=255；M13=8191、M19=524287、M31=2147483647。
- **注意**：仅 p∈{2,3,5,7,11,13,17,19,23,29,31}；试除至 √x（M31 约 23k 步）；未测更大指数/Lucas–Lehmer/卡迈克尔伪素；不证明判定；输入写死；exit code 低 8 位（255→255）。
- **矩阵**：JSON `summary.r502` + MD `批 431`；行数 129 不变；`miscompile_probes` 447→**448/448**；tests 2373→**2374**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~01:40 里程碑查询）/ 门 / 锁
- **CI 查询（~01:40）**：B24 success 18；**failure 2**（R6 run2711、R7 run2712；windows-latest LLVM/QEMU 设置步；非测试断言；**保留、不 rerun**）；in_progress 15；queued 5；B25 R1–R27 run 待生成/排队。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/27（B24 clean 0/40）；不称 clean**。
- **下一步**：B25-R28（批 432）起直至 40/40；B25 40/40 后不停、自动开 B26 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
