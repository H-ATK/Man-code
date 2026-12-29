# B25-R29（B25 第二十九轮；GAP-25 / GL-11j 批 433）——**欧几里得数（E_n = 前 n 个素数乘积 + 1；试除判素；E1..E10；mod256 与素性）4 O 级**（9 形状）；`miscompile_probes` 450/450；tests 2376；**B25 29/40**——2026-12-30

> **状态（B25-R29，2026-12-30）**：**B25 第二十九轮**（外部主线 AI 唯一 core writer，D459/D460；B24 40/40 收口 `17a52a76`/终稿 `b24-final-2026-12-30.md` 后不停自动开 B25）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 里程碑查询（~01:40）：B24 success 18；failure 2（R6/R7 windows 设置步，保留不 rerun）；in_progress 15；queued 5；B24 clean 0/40；B25 clean 0/29（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 433：欧几里得数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b25r29/`（9 `.man` + README）；新测试 `miscompile_probes::b25_r29_euclid_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位；E6..E10 取 mod256）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_E1 | 3 | **3** |
  | T2_E2 | 7 | **7** |
  | T3_E4 | 211 | **211** |
  | T4_E6_mod256 | 79 | **79** |
  | T5_E8_mod256 | 107 | **107** |
  | T6_E9_mod256 | 135 | **135** |
  | T7_E10_mod256 | 47 | **47** |
  | T8_E6_prime | 0 | **0** |
  | T9_E5_prime | 1 | **1** |
- **可用**：is_prime 试除（x<2→0；偶→x==2；i=3 至 √x）；euclid(n)：prod=1、cnt=0、x=2；while cnt<n：若 is_prime(x) → prod*=x、cnt++；x++；返回 prod+1；数据：E1=3、E2=7、E3=31、E4=211、E5=2311、E6=30031(=59·509)、E7=510511、E8=9699691、E9=223092871、E10=6469693231；mod256：E6→79、E8→107、E9→135、E10→47；素性：E1–E5 素（1）、E6–E10 合（0）。
- **注意**：仅 E1..E10；E10=6469693231 在 i64 内；未测大 n/欧几里得-梅森关系/素性证明；不证明定理；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r504` + MD `批 433`；行数 129 不变；`miscompile_probes` 449→**450/450**；tests 2375→**2376**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~01:40 里程碑查询）/ 门 / 锁
- **CI 查询（~01:40）**：B24 success 18；**failure 2**（R6 run2711、R7 run2712；windows-latest LLVM/QEMU 设置步；非测试断言；**保留、不 rerun**）；in_progress 15；queued 5；B25 R1–R29 run 待生成/排队。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/29（B24 clean 0/40）；不称 clean**。
- **下一步**：B25-R30（批 434）起直至 40/40；B25 40/40 后不停、自动开 B26 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
