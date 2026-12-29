# B25-R6（B25 第六轮；GAP-25 / GL-11j 批 410）——**Tonelli–Shanks 模平方根（p 奇素数、a 二次剩余；q、s 分解；找非剩余 z；迭代求一个 r 使 r²≡a mod p）4 O 级**（9 形状）；`miscompile_probes` 427/427；tests 2353；**B25 6/40**——2026-12-30

> **状态（B25-R6，2026-12-30）**：**B25 第六轮**（外部主线 AI 唯一 core writer，D459/D460；B24 40/40 收口 `17a52a76`/终稿 `b24-final-2026-12-30.md` 后不停自动开 B25）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 里程碑查询（~01:40）：B24 success 18；failure 2（R6/R7 windows 设置步，保留不 rerun）；in_progress 15；queued 5；B24 clean 0/40；B25 clean 0/6（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 410：Tonelli–Shanks 模平方根）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b25r6/`（9 `.man` + README）；新测试 `miscompile_probes::b25_r6_tonelli_shanks_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_sqrt_2_17 | 6 | **6** |
  | T2_sqrt_13_17 | 8 | **8** |
  | T3_sqrt_5_29 | 18 | **18** |
  | T4_sqrt_7_29 | 23 | **23** |
  | T5_sqrt_13_29 | 10 | **10** |
  | T6_sqrt_3_37 | 22 | **22** |
  | T7_sqrt_7_37 | 9 | **9** |
  | T8_sqrt_2_41 | 17 | **17** |
  | T9_sqrt_5_41 | 28 | **28** |
- **可用**：powmod；`tonelli(a,p)`：a%=p；a==0→0；p%4==3 → powmod(a,(p+1)/4,p)；否则 p−1=q·2^s；z=2 起找 powmod(z,(p−1)/2,p)==p−1；m=s、c=z^q、t=a^q、r=a^((q+1)/2)；while t≠1：找最小 i 使 t^(2^i)=1、b=c^(2^(m−i−1))、r=r·b、c=b²、t=t·c、m=i；返回 r（一个根，未必最小；上表为实测输出）。
- **注意**：仅所列 (a,p)（p∈{17,29,37,41} 全为 1 mod 4）；未测非剩余/复合模/最小根；不证明算法；输入写死；exit code 低 8 位（值 ≤28）。
- **矩阵**：JSON `summary.r481` + MD `批 410`；行数 129 不变；`miscompile_probes` 426→**427/427**；tests 2352→**2353**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~01:40 里程碑查询）/ 门 / 锁
- **CI 查询（~01:40）**：B24 success 18；**failure 2**（R6 run2711、R7 run2712；windows-latest LLVM/QEMU 设置步；非测试断言；**保留、不 rerun**）；in_progress 15；queued 5；B25 R1–R6 run 待生成/排队。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/6（B24 clean 0/40）；不称 clean**。
- **下一步**：B25-R7（批 411）起直至 40/40；B25 40/40 后不停、自动开 B26 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
