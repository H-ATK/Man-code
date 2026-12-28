# B19-R29（B19 第二十九轮；GAP-25 / GL-11j 批 195）——**位运算进阶（子集枚举/格雷码/汉明距离/最高位/位掩码标志/移位链/相邻位交换/固定 popcount 计数/位打包解包） 4 O 级**（9 形状：Z1、Z2、Z3、Z4、Z5、Z6、Z7、Z8、Z9）；`miscompile_probes` 212/212；tests 2138；B19 29/40——2026-12-29

> **状态（B19-R29，2026-12-29）**：**B19 第二十九轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：success 18 轮（R1–R18）；in_progress/queued R19–R29；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 195：位运算进阶（子集枚举/格雷码/汉明距离/最高位/位掩码标志/移位链/相邻位交换/固定 popcount 计数/位打包解包））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r29/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r29_bitwise_advanced_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | Z1_subset_enumeration | 子集枚举 [1,2,3] 8 个子集，奇数和 4 个 → 48 | **48** |
  | Z2_gray_code | 格雷码 i^(i>>1)，i=0..4 → 0,1,3,2,6 和 12、末 6 → 126 | **126** |
  | Z3_hamming_distance | 汉明距离 3 对：2、4、0 → 和 6、3 对 → 63 | **63** |
  | Z4_highest_bit | 最高位下标 [5,8,15,16] → 2,3,3,4 和 12、4 个 → 124 | **124** |
  | Z5_bitmask_flags | 位掩码标志（read=1/write=2/exec=4）：5&1 有、5&2 无、7&4 有 → 21 | **21** |
  | Z6_shift_chain | 移位链：1<<5=32、32>>2=8、8<<3=64 → 64+64=128 | **128** |
  | Z7_swap_adjacent_bits | 相邻位交换 0b1011→0b0111=7、0b1100→0b1100=12 → 82 | **82** |
  | Z8_fixed_popcount | 0..15 中恰有 2 个 1 的数：C(4,2)=6 个、范围 0..15 → 75 | **75** |
  | Z9_bit_pack_unpack | 位打包 (9<<4)|5=149 → 解包高 9、低 5 → 95 | **95** |
- **可用**：子集枚举 `for mask in 0..(1<<n)` 风格（`while mask < 1i64 << n` + `if (mask >> i) & 1 == 1`）；格雷码 `i ^ (i >> 1)`；汉明距离 popcount(x ^ y)；最高位右移扫描；位掩码 `&`/`|` 测试；移位链 `<<`/`>>`；相邻位交换 `((x & 0xAA)>>1) | ((x & 0x55)<<1)`；固定 popcount 计数；位打包 `(hi<<4)|lo` + 解包 `>>4`/`&15`
- **注意**：整数 i64（位宽 64 内）；未测 u64 高位/有符号溢出；掩码仅低位；未测位域 struct/位反转（B18 已测）；未测大数/负值移位
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r29` → 1 passed（211 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2142/6/2136/2138。
- **矩阵**：JSON `summary.r266` + MD `批 195`；**行数 129 不变**；**`miscompile_probes` **212/212**（211→212）**（新测试 1 passed；`--list` 计数 212）；tests 2137→**2138**；evidence OK（**131/2142/6/2136/2138**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 04:45–04:45`（Asia/Shanghai）。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B19 CI**：success 18 轮（R1–R18）；in_progress/queued R19–R29。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/29；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：success 18 轮（R1–R18）；in_progress/queued R19–R29；R1 起 push 前 `cargo fmt --check` 0；**B19 0/29 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 195 边界：整数 i64（位宽 64 内）；未测 u64 高位/有符号溢出；掩码仅低位；未测位域 struct/位反转（B18 已测）；未测大数/负值移位
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r29_bitwise_advanced_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r29/`（9 `.man` + README）、矩阵（r266/批 195）、B19 台账、报告、P-561、21 §796、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R30+）**：GL-11j/GAP-25 批 196+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
