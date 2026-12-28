# B20-R15（B20 第十五轮；GAP-25 / GL-11j 批 220）——**伪随机与模拟（LCG/xorshift32/Fisher-Yates 洗牌/蒙特卡洛/CRC-8/随机游走/抽奖去重/生日碰撞/骰子统计） 4 O 级**（9 形状：R1、R2、R3、R4、R5、R6、R7、R8、R9）；`miscompile_probes` 237/237；tests 2163；B20 15/40——2026-12-29

> **状态（B20-R15，2026-12-29）**：**B20 第十五轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：success 5 轮（R1–R3、R5–R6）；in_progress/queued R4、R7–R15；**B19**：success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 220：伪随机与模拟（LCG/xorshift32/Fisher-Yates 洗牌/蒙特卡洛/CRC-8/随机游走/抽奖去重/生日碰撞/骰子统计））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r15/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r15_prng_simulation_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | R1_lcg | LCG seed 42 前 5 个输出之和 %256=81 | **81** |
  | R2_xorshift32 | xorshift32 seed 2463534242 前 5 个输出之和 %256=220 | **220** |
  | R3_fisher_yates | Fisher-Yates 洗牌 [1,2,3,4,5]（LCG 高位）→ [1,4,3,5,2]，14352%256=16 | **16** |
  | R4_monte_carlo | 蒙特卡洛 π（100 个 LCG 点，[0,1000)²）：圆内 81 点 → 81 | **81** |
  | R5_crc8 | CRC-8（poly 0x07）"123456789"→244、"Man"→250，和 %256=238 | **238** |
  | R6_random_walk | 随机游走 50 步（LCG 高位奇偶）：终位 −2（+10 编码 8）、最高 +2 → 82 | **82** |
  | R7_draw_distinct | 抽奖 3 个不同号码（LCG 高位 %10+1）→ [3,4,7]，和 14、3 个 → 143 | **143** |
  | R8_birthday | 生日碰撞：20 次 LCG 高位 %50 → 碰撞 4、不同 16 → 56 | **56** |
  | R9_dice | 骰子 100 次（LCG 高位 %6+1）：6 出现 19 次、非六 81（个位 1）→ 191 | **191** |
- **可用**：LCG `x=(1103515245*x+12345)%2147483648`（`i64` 不溢出）；取高位 `(x/65536)%k` 避免 LCG 低位周期（原始低位 `%2` 恒交替！）；xorshift32 `x^=(x<<13)&0xFFFFFFFF; x^=x>>17; x^=(x<<5)&0xFFFFFFFF`；Fisher-Yates `j=hi%(i+1)` 交换；蒙特卡洛 `p*p+q*q<1000000`；CRC-8 逐位（poly 0x07，`c&128` 判断）；随机游走 ±1 峰值；线性探测抽奖去重；`[i64;50]` 频次数组生日碰撞；骰子 100 次 `hi%6+1`
- **注意**：确定性种子写死；样本 5–100 次；未测加密安全随机/统计检验；CRC 仅 CRC-8 两个短串；未测浮点 π 估计；LCG 低位已规避（显式取高位）；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r15` → 1 passed（236 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2167/6/2161/2163。
- **矩阵**：JSON `summary.r291` + MD `批 220`；**行数 129 不变**；**`miscompile_probes` **237/237**（236→237）**（新测试 1 passed；`--list` 计数 237）；tests 2162→**2163**；evidence OK（**131/2167/6/2161/2163**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 06:33–06:33`（Asia/Shanghai）。
- **B20 CI**：success 5 轮（R1–R3、R5–R6）；in_progress/queued R4、R7–R15。
- **B19 CI**：success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/15；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：success 5 轮（R1–R3、R5–R6）；in_progress/queued R4、R7–R15；R1 起 push 前 `cargo fmt --check` 0；**B20 0/15 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 220 边界：确定性种子写死；样本 5–100 次；未测加密安全随机/统计检验；CRC 仅 CRC-8 两个短串；未测浮点 π 估计；LCG 低位已规避（显式取高位）；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r15_prng_simulation_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r15/`（9 `.man` + README）、矩阵（r291/批 220）、B20 台账、报告、P-587、21 §822、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R16+）**：GL-11j/GAP-25 批 221+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
