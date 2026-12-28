# B20-R24（B20 第二十四轮；GAP-25 / GL-11j 批 229）——**位运算应用 II（位集并交差/格雷码/汉明距离/位反转/2 的幂/子集异或和/popcount 总和/单一数字/子集枚举） 4 O 级**（9 形状：B1、B2、B3、B4、B5、B6、B7、B8、B9）；`miscompile_probes` 246/246；tests 2172；B20 24/40——2026-12-29

> **状态（B20-R24，2026-12-29）**：**B20 第二十四轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：success 14 轮（R1–R14）；in_progress/queued R15–R24；**B19**：success 39 轮（R1–R39）；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 229：位运算应用 II（位集并交差/格雷码/汉明距离/位反转/2 的幂/子集异或和/popcount 总和/单一数字/子集枚举））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r24/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r24_bitwise_applications_ii_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | B1_bitset_ops | 位集 A=11(1011)、B=13(1101)：交 2 位、并 4 位、差 2 位 → 242 | **242** |
  | B2_gray_code | 格雷码 Gray(n)=n^(n>>1)，n=0..7 → 0,1,3,2,6,7,5,4 和 28 → 28 | **28** |
  | B3_hamming_distance | 汉明距离：pop(10^7)=3、pop(255^15)=4、pop(0^1023)=10 → 17、3 对 → 173 | **173** |
  | B4_bit_reverse | 8 位位反转：177→141、1→128 → 和 269%256=13 | **13** |
  | B5_power_of_two | 2 的幂判定 [1,2,3,4,8,15,16]：5 个、7 元素 → 57 | **57** |
  | B6_subset_xor_sum | 所有子集异或和 [1,2,3]：8 个子集 XOR 为 0,1,2,3,3,2,1,0 → 和 12 | **12** |
  | B7_popcount_total | 0..15 的 popcount 总和 → 32 | **32** |
  | B8_single_number | XOR 找单一数字：[4,1,2,1,2]→4、[9,3,9]→3 → 43 | **43** |
  | B9_submask_enum | 子集枚举 mask=13(1101)：8 个子集、和 52 → 132 | **132** |
- **可用**：位集 `A&B`/`A|B`/`A^B` + `popcount(x)=Σ(x>>i)&1`；格雷码 `n^(n>>1)`；汉明距离 `popcount(a^b)`；8 位反转 `r=r*2+((x>>i)&1)`；2 的幂 `x>0 && (x&(x-1))==0`；位掩码子集异或和；0..15 popcount 总和；XOR 找单一数字（成对抵消）；子集枚举 `sub=(sub-1)&s` 直到 0
- **注意**：8–10 位小整数；未测 >63 位/大位集；未测有符号右移边界；未测位域结构体；未测 SIMD/long 位集；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r24` → 1 passed（245 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2176/6/2170/2172。
- **矩阵**：JSON `summary.r300` + MD `批 229`；**行数 129 不变**；**`miscompile_probes` **246/246**（245→246）**（新测试 1 passed；`--list` 计数 246）；tests 2171→**2172**；evidence OK（**131/2176/6/2170/2172**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 06:58–06:58`（Asia/Shanghai）。
- **B20 CI**：success 14 轮（R1–R14）；in_progress/queued R15–R24。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/24；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：success 14 轮（R1–R14）；in_progress/queued R15–R24；R1 起 push 前 `cargo fmt --check` 0；**B20 0/24 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 229 边界：8–10 位小整数；未测 >63 位/大位集；未测有符号右移边界；未测位域结构体；未测 SIMD/long 位集；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r24_bitwise_applications_ii_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r24/`（9 `.man` + README）、矩阵（r300/批 229）、B20 台账、报告、P-596、21 §831、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R25+）**：GL-11j/GAP-25 批 230+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
