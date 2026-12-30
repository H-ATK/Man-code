# B27-R10（B27 第十轮；GAP-25 / GL-11j 批 494）——**科拉茨停时（Collatz：n→n/2 或 3n+1 至 1 的步数；cl27/97/871/837799/1/12、max≤1000 与 argmax、Σcl≤1000）4 O 级**（9 形状）；`miscompile_probes` 511/511；tests 2437；**B27 10/40**——2026-12-30

> **状态（B27-R10，2026-12-30）**：**B27 第十轮**（**b25-takeover 唯一 core writer，D462**；外部主线 03:32 后失联 >58 分钟，自 R36/批 440 起接管；旧主线不得再写）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B24 40/40 收口 `17a52a76`（终稿 `b24-final-2026-12-30.md`）；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~04:40）：B25 success 30（R1–R27、R29、R31、R32）；in_progress 5（R28、R30、R33–R35，windows-latest 挂起）；failure 0；B25 clean 0/10（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 494：科拉茨（Collatz）停时）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b27r10/`（9 `.man` + README）；新测试 `miscompile_probes::b27_r10_collatz_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_cl_27 | cl(27)=111 | **111** |
  | T2_cl_97 | cl(97)=118 | **118** |
  | T3_cl_871 | cl(871)=178 | **178** |
  | T4_cl_837799 | cl(837799)=524→12 mod256 | **12** |
  | T5_max_1000 | max cl(n), n≤1000（178） | **178** |
  | T6_argmax_1000 | argmax n=871 → 103 mod256 | **103** |
  | T7_sum_1000 | Σ cl(1..1000) mod 256 | **150** |
  | T8_cl_1 | cl(1)=0 | **0** |
  | T9_cl_12 | cl(12)=9 | **9** |
- **可用**：Collatz 总停时：27→111、97→118、871→178、837799→12、1→0、12→9；n≤1000 中 max=178（n=871）、Σ=150（mod256）；n≤100 中 max=118（97）。
- **注意**：仅 n≤837799 的步数统计（步数上限 1000）；不证明 Collatz 猜想；输入写死；exit code 低 8 位（≤255）。
- **矩阵**：JSON `summary.r565` + MD `批 494`；行数 129 不变；`miscompile_probes` 510→**511/511**；tests 2436→**2437**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~04:40 查询）/ 门 / 锁
- **CI 查询（~08:06）**：B25 success 40（R1–R40 全绿）；B26 success 29（R1–R29）；in_progress 11（R30–R40；windows-latest 多挂起）；failure 0；B26 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/10（B24 clean 0/40）；不称 clean**。
- **下一步**：B27-R11（批 495）起直至 40/40；B27 40/40 后不停、自动开 B28 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。

## 3. 全量 checkpoint（R10）
- `cargo test -p lanc --test miscompile_probes`（默认并行）→ **511 passed / 0 failed**（1696.55s）；R10 树（含 b27r1–b27r10 新测）；逐次 stderr 空。
- **clean 仍 0/10**（全量门未跑）→ 不称 clean。
