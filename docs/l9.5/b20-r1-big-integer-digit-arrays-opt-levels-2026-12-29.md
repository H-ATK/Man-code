# B20-R1（B20 第一轮；GAP-25 / GL-11j 批 206）——**高精度大数（十进制位数组：大数加/减/乘/阶乘/斐波那契/比较/回文/长除/幂） 4 O 级**（9 形状：H1、H2、H3、H4、H5、H6、H7、H8、H9）；`miscompile_probes` 223/223；tests 2149；B20 1/40——2026-12-29

> **状态（B20-R1，2026-12-29）**：**B20 第一轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：in_progress/queued R1；**B19**：success 34 轮（R1–R34）；in_progress/queued R35–R39；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 206：高精度大数（十进制位数组：大数加/减/乘/阶乘/斐波那契/比较/回文/长除/幂））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r1/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r1_big_integer_digit_arrays_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | H1_big_add | 大数加 123456789 + 987654321 → 1111111110；数位和 9、位数 10 → 100 | **100** |
  | H2_big_sub | 大数减 100000000000 − 987654321 → 99012345679；数位和 55、位数 11 → (55*10+11)%256=49 | **49** |
  | H3_big_mul | 竖式大数乘 1234 × 5678 → 7006652；数位和 26、位数 7 → (26*10+7)%256=11 | **11** |
  | H4_factorial | 大数阶乘 20! = 2432902008176640000；数位和 54、位数 19 → (54*10+19)%256=47 | **47** |
  | H5_big_fib | 大数斐波那契 F50 = 12586269025；数位和 46、位数 11 → (46*10+11)%256=215 | **215** |
  | H6_big_cmp | 大数比较：999<1000 → −1；1000>999 → 1；321==321 → 0 → (c+1) 编码 = 21 | **21** |
  | H7_big_pal | 大数回文：12321/1000000001 是、123456789 否 → 2 个；reverse(12345)=54321 数位和 15 → 35 | **35** |
  | H8_big_div | 长除 987654321 ÷ 12345 = 80004 余 4941；商数位和 12、余%256=77 → 197 | **197** |
  | H9_big_pow | 大数幂 2^100 = 1267650600228229401496703205376；数位和 115、位数 31 → (115*10+31)%256=157 | **157** |
- **可用**：`[i64; N]` 十进制位数组（低位在前）+ 长度；逐位进位/借位；卷积竖式乘法（`r[i+j] += a[i]*b[j]` + 进位传播）；大数比较（长度→高位逐位）；回文双指针；长除法 `cur = cur*10 + d` 逐位求商/余；循环乘小整数（20! / 2^100）；大数斐波那契（数组整体复制 + 逐位加）
- **注意**：固定数组容量（9–40 位）；不含负数/小数；除法仅除以小 i64（12345）；未测千万位大数/性能；未测通用 Knuth 除法；`i64` 单格存 0..9；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r1` → 1 passed（222 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2153/6/2147/2149。
- **矩阵**：JSON `summary.r277` + MD `批 206`；**行数 129 不变**；**`miscompile_probes` **223/223**（222→223）**（新测试 1 passed；`--list` 计数 223）；tests 2148→**2149**；evidence OK（**131/2153/6/2147/2149**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 05:36–05:36`（Asia/Shanghai）。
- **B20 CI**：in_progress/queued R1。
- **B19 CI**：success 34 轮（R1–R34）；in_progress/queued R35–R39；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/1；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：in_progress/queued R1；R1 起 push 前 `cargo fmt --check` 0；**B20 0/1 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 206 边界：固定数组容量（9–40 位）；不含负数/小数；除法仅除以小 i64（12345）；未测千万位大数/性能；未测通用 Knuth 除法；`i64` 单格存 0..9；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r1_big_integer_digit_arrays_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r1/`（9 `.man` + README）、矩阵（r277/批 206）、B20 台账、报告、P-573、21 §808、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R2+）**：GL-11j/GAP-25 批 207+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
