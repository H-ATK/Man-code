# B20-R33（B20 第三十三轮；GAP-25 / GL-11j 批 238）——**布隆过滤器与位集（位集测试/位集并交差/布隆过滤误报/计数布隆删除/popcount 总和/掩码子集/64 位布隆误报/位图去重/Jaccard） 4 O 级**（9 形状：B1、B2、B3、B4、B5、B6、B7、B8、B9）；`miscompile_probes` 255/255；tests 2181；B20 33/40——2026-12-29

> **状态（B20-R33，2026-12-29）**：**B20 第三十三轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：success 21 轮（R1–R19、R21–R22）；in_progress/queued R20、R23–R33；**B19**：success 39 轮（R1–R39）；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 238：布隆过滤器与位集（位集测试/位集并交差/布隆过滤误报/计数布隆删除/popcount 总和/掩码子集/64 位布隆误报/位图去重/Jaccard））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r33/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r33_bloom_filters_bitsets_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | B1_bitset_basic | 位集 {0,2,4,6,8,10,12,14}：计数 8、test4=1、test5=0 → 810%256=42 | **42** |
  | B2_bitset_ops | 位集 A={0,1,3,5,7}、B={1,2,3,4,8}：交 2、并 8、异或 6、差 3 → 2863%256=47 | **47** |
  | B3_bloom_fp | 布隆（m=32,k=3）插 10/20/30/40/50；查 7 个：命中 4（含 1、8 误报 2）→ 42 | **42** |
  | B4_counting_bloom | 计数布隆：加 10/20/30、删 10 → has(10)=0、has(20)=1、has(30)=1 → 11 | **11** |
  | B5_popcount_total | 0..127 的 popcount 总和 → 448 → %256=192 | **192** |
  | B6_mask_bits | 掩码 45(101101) 置位 0/2/3/5：4 位、下标和 10 → 50 | **50** |
  | B7_bloom64 | 64 位布隆（k=2）插 1..8；查 1..20 命中 9（含误报 12）→ 91 | **91** |
  | B8_bitset_dedupe | 位图去重 [3,1,4,1,5,9,2,6,5,3] → 7 个不同、10 输入 → 80 | **80** |
  | B9_jaccard | Jaccard：|A∩B|=2、|A∪B|=8 → 2*100/8=25 | **25** |
- **可用**：`bits | (1<<i)` 位集、`(bits>>i)&1` 测试；并/交/异或/差 `a^(a&b)` + popcount；布隆 3 哈希 `x%m`、`(x*7+3)%m`、`(x*13+5)%m` 置位；含误报查询（真值表比对计 FP）；计数布隆 `[i64;m]` 增删 + 全计数>0 判存在；popcount 求和；掩码取位（`(m>>i)&1`）；64 位布隆 2 哈希；位图去重计数；Jaccard `|∩|*100/|∪|`
- **注意**：位宽 ≤64（i64）；m=32/64；未测多字位集/动态扩容；未测多重集计数溢出；布隆误报为确定性样例（非概率统计）；未测实际误报率估计公式；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r33` → 1 passed（254 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2185/6/2179/2181。
- **矩阵**：JSON `summary.r309` + MD `批 238`；**行数 129 不变**；**`miscompile_probes` **255/255**（254→255）**（新测试 1 passed；`--list` 计数 255）；tests 2180→**2181**；evidence OK（**131/2185/6/2179/2181**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 07:25–07:25`（Asia/Shanghai）。
- **B20 CI**：success 21 轮（R1–R19、R21–R22）；in_progress/queued R20、R23–R33。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/33；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：success 21 轮（R1–R19、R21–R22）；in_progress/queued R20、R23–R33；R1 起 push 前 `cargo fmt --check` 0；**B20 0/33 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 238 边界：位宽 ≤64（i64）；m=32/64；未测多字位集/动态扩容；未测多重集计数溢出；布隆误报为确定性样例（非概率统计）；未测实际误报率估计公式；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r33_bloom_filters_bitsets_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r33/`（9 `.man` + README）、矩阵（r309/批 238）、B20 台账、报告、P-605、21 §840、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R34+）**：GL-11j/GAP-25 批 239+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
