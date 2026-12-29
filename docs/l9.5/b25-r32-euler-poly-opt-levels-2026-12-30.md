# B25-R32（B25 第三十二轮；GAP-25 / GL-11j 批 436）——**欧拉素数生成多项式 n²+n+41（n=0..39 素；n=40=1681=41²；n=41=1763=41·43；试除判素；计数/mod256）4 O 级**（9 形状）；`miscompile_probes` 453/453；tests 2379；**B25 32/40**——2026-12-30

> **状态（B25-R32，2026-12-30）**：**B25 第三十二轮**（外部主线 AI 唯一 core writer，D459/D460；B24 40/40 收口 `17a52a76`/终稿 `b24-final-2026-12-30.md` 后不停自动开 B25）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 里程碑查询（~01:40）：B24 success 18；failure 2（R6/R7 windows 设置步，保留不 rerun）；in_progress 15；queued 5；B24 clean 0/40；B25 clean 0/32（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。**本轮第 3 次遇「单 O 级偶发 1」+ 定向测试首跑 lld-link permission denied（重试通过）；有更正：前两次“stderr 空”系脚本只保留最后一次 stderr 的误记 → 见 §3 / P-804。**

## 1. 本轮增量（GAP-25/GL-11j 批 436：欧拉多项式 n²+n+41）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b25r32/`（9 `.man` + README）；新测试 `miscompile_probes::b25_r32_euler_poly_opt_levels`（9 形×4 O 级；461→205、971→203、1681→145）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_p_0 | 41 | **41**（见瞬态） |
  | T2_p_1 | 43 | **43** |
  | T3_p_10 | 151 | **151** |
  | T4_p_20_mod256 | 205 | **205** |
  | T5_p_30_mod256 | 203 | **203** |
  | T6_p_40_mod256 | 145 | **145** |
  | T7_count_primes_0_39 | 40 | **40** |
  | T8_isprime_40 | 0 | **0** |
  | T9_isprime_41 | 0 | **0** |
- **可用**：`poly(n)=n·n+n+41`；`is_prime(x)` 试除（x<2→0；偶→x==2；i=3 至 i²≤x）；计数 n=0..39 全素 = 40；p(40)=1681=41² 合（0）；p(41)=1763=41·43 合（0）；p(42)=1847 素；p(0)=41、p(1)=43、p(2)=47、p(10)=151、p(20)=461→205、p(30)=971→203、p(39)=1601→65。
- **注意**：仅 n≤41 计数与所列 n；试除至 √x；不证明素数生成定理；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r507` + MD `批 436`；行数 129 不变；`miscompile_probes` 452→**453/453**；tests 2378→**2379**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~01:40 里程碑查询）/ 门 / 锁
- **CI 查询（~01:40）**：B24 success 18；**failure 2**（R6 run2711、R7 run2712；windows-latest LLVM/QEMU 设置步；非测试断言；**保留、不 rerun**）；in_progress 15；queued 5；B25 R1–R32 run 待生成/排队。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/32（B24 clean 0/40）；不称 clean**。
- **下一步**：B25-R33（批 437）起直至 40/40；B25 40/40 后不停、自动开 B26 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。

## 3. 瞬态与更正（第 3 次「单 O 级偶发 1」；**不新开 IR/P0；不称 clean**）
- 首次批量跑 **T1_p_0 的 -O0 一次返回 1**（其余 41）；随后该探针 `-O0/-O2/-O3/-Os` 各重跑 12 次 = **48/48 = 41**；定向 cargo 测试通过。
- **同轮**定向测试**首跑**：`lld-link: error: failed to write output 'C:\Users\...\Temp\lanc-32256\a.out': permission denied`（`conformance.rs` 已记「已知环境 flake：杀软/并发会锁住刚生成的 exe，lld-link 报 permission denied」）；重试第 2 次通过（1 passed，28.1s）。
- **更正**：前两次偶发 1（B25-R12 T8_pell_x_12 -O0；B25-R23 T2_seg_2024 -O2）当时探针脚本仅打印**最后一个 O 级**的 stderr（变量被覆盖），故“stderr 空”是误记，无法确认该次 stderr 内容；结合本轮 lld-link permission denied 与 conformance.rs 记载，**推断三次「1」同属环境瞬态（杀软/并发锁刚生成的 exe；lanc 在 `--run` 失败路径以 ExitCode::FAILURE=1 返回）**，非确定性代码生成差异；**后续探针脚本改为逐次记录每次运行的 stderr**；记 P-804；第 3 次出现，建议 Lead 关注是否需排查 `--run` 瞬态（不新开 IR/P0）。
