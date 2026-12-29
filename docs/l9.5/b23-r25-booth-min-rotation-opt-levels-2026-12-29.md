# B23-R25（B23 第二十五轮；GAP-25 / GL-11j 批 349）——**Booth 最小表示法（循环串最小字典序旋转/双指针/比较跳跃）4 O 级**（9 形状）；`miscompile_probes` 366/366；tests 2292；**B23 25/40**——2026-12-29

> **状态（B23-R25，2026-12-29）**：**B23 第二十五轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ R14 起恢复自动续轮**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~22:00，runs 2645–2684）：B23 R1–R8 success（8）；B23 R9–R13、R15–R19 in_progress（10）；R14 无独立 run（Lead D461 [skip ci]）；R20 待跑；B22 R19–R40 success（22，窗口）；B21 R1–R40 success（40，前次）；未见 failure；不 rerun**；clean 0/25（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 349：Booth 最小表示法）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r25/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r25_booth_min_rotation_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_idx_caba | 1 | **1** |
  | T2_idx_baca | 3 | **3** |
  | T3_idx_aaaa | 0 | **0** |
  | T4_first_caba | 97 | **97** |
  | T5_second_caba | 98 | **98** |
  | T6_third_caba | 97 | **97** |
  | T7_fourth_caba | 99 | **99** |
  | T8_sum_minrot_mod256 | 135 | **135** |
  | T9_check_abac | 1 | **1** |
- **可用**：`booth(s,n)`：i=0,j=1,k=0；比较 `s[(i+k)%n]` 与 `s[(j+k)%n]`；相等 k++；a>b → `i=i+k+1`（i==j 则再+1）、k=0；a<b 对称；返回 min(i,j)；字符数组 `s1=[99,97,98,97]`（"caba"）等；验证旋转字符与和。
- **注意**：仅 4 字符 3 组（caba/baca/aaaa）；无重复串最少前缀优化；输入写死；exit code 低 8 位。
- **事故（如实）**：一次定向测试 `-O2` 因旧被杀进程（R39 B 树超时，lanc PID 32256）stale temp 目录 `Temp\lanc-32256\a.out` 被占用 permission denied 失败；重跑通过（23.5s）；该目录长期占锁不可删，PID 复用时偶发；非产品失败。
- **矩阵**：JSON `summary.r420` + MD `批 349`；行数 129 不变；`miscompile_probes` 365→**366/366**；tests 2291→**2292**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **CI 查询（~22:00，runs 2645–2684）**：B23 R1–R8 success（8）；R9–R13、R15–R19 in_progress（10）；R14 无独立 run（Lead D461 `[skip ci]`）；R20 待跑；B22 R19–R40 success（22，窗口内）；B21 R1–R40 success（40，前次）；未见 failure；不 rerun。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/25（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R26（批 350）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
