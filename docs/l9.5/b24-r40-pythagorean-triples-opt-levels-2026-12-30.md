# B24-R40（B24 第四十轮 / **B24 收口轮**；GAP-25 / GL-11j 批 404）——**勾股数计数（a<b<c、a²+b²=c²、isqrt(Newton) 判平方、gcd 判本原；c≤N）4 O 级**（9 形状）；`miscompile_probes` 421/421；tests 2347；**B24 40/40**——2026-12-30

> **状态（B24-R40，2026-12-30）**：**B24 第四十轮 / 收口轮**（外部主线 AI 唯一 core writer，D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success 23；R26、R27、R29–R39 in_progress 13；**R22、R28 failure（windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；保留不 rerun）**；R14 无独立 run；R40 待跑；clean 0/40（B24；锁 busy 全量门未跑）；B23 clean 0/40；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 404：勾股数计数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b24r40/`（9 `.man` + README）；新测试 `miscompile_probes::b24_r40_pythagorean_triples_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_triples_10 | 2 | **2** |
  | T2_triples_20 | 6 | **6** |
  | T3_triples_50 | 20 | **20** |
  | T4_triples_100 | 52 | **52** |
  | T5_primitive_100 | 16 | **16** |
  | T6_triples_200 | 127 | **127** |
  | T7_sum_c_100_mod256 | 184 | **184** |
  | T8_max_perimeter_100 | 240 | **240** |
  | T9_max_c_100 | 100 | **100** |
- **可用**：`isqrt(n)` 整数牛顿（x=n；y=(x+1)/2；while y<x：x=y、y=(x+n/x)/2）；`gcd` 欧几里得；a=1..200、b=a+1..200：s=a²+b²、c=isqrt(s)；`c*c==s && c<=200` → cnt200++；并分 c≤10/20/50/100 计数、prim100（gcd(a,b)==1）、sumc、maxper、maxc；数字：c≤10=2、c≤20=6、c≤50=20、c≤100=52、prim100=16、c≤200=127、Σc=3000→184、maxper=240、maxc=100。
- **注意**：仅 c≤200 的枚举计数（a<b<c）；未测更大范围/非整数斜边/参数化公式；输入写死；exit code 低 8 位（≤255）。
- **矩阵**：JSON `summary.r475` + MD `批 404`；行数 129 不变；`miscompile_probes` 420→**421/421**；tests 2346→**2347**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。
- **B24 收口**：40/40（R1–R40）；终稿 `docs/l9.5/b24-final-2026-12-30.md`；之后**不停、自动开 B25 R1（批 405；矩阵 r476）**。

## 2. CI（~23:10 查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；**R22、R28 failure**（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；**failure 保留、不 rerun**）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B24 clean 0/40（B23 clean 0/40）；不称 clean**。
- **下一步**：B24 收口后不停、自动开 B25 R1（批 405；矩阵 r476）；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
