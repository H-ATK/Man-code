# B19-R9（B19 第九轮；GAP-25 / GL-11j 批 175）——**贪心进阶（跳跃游戏/加油站/分发饼干/区间调度/柠檬水找零/股票买卖/严格递增/分发糖果/盛水容器） 4 O 级**（9 形状：Y1、Y2、Y3、Y4、Y5、Y6、Y7、Y8、Y9）；`miscompile_probes` 192/192；tests 2118；B19 9/40——2026-12-29

> **状态（B19-R9，2026-12-29）**：**B19 第九轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：in_progress/queued R1–R9；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 175：贪心进阶（跳跃游戏/加油站/分发饼干/区间调度/柠檬水找零/股票买卖/严格递增/分发糖果/盛水容器））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r9/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r9_greedy_algorithms_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | Y1_jump_game | 最少跳跃次数（[2,3,1,1,4]）→ 2 跳、到末尾 4 → 24 | **24** |
  | Y2_gas_station | 加油站（gas [1,2,3,4,5]、cost [3,4,5,1,2]）→ 起点 3、总油 15 → 45 | **45** |
  | Y3_assign_cookies | 分发饼干（g [1,2,3]、s [1,1,2,3]）→ 满足 3 个、饼干和 6 → 36 | **36** |
  | Y4_interval_schedule | 活动选择（6 个区间按结束排序贪心）→ 选 3 个、终时 8 → 38 | **38** |
  | Y5_lemonade_change | 柠檬水找零 3 组：真、假、真 → 2*10+1=21 | **21** |
  | Y6_stock_profit | 股票（[7,1,5,3,6,4]）：单次最大 5、多次合计 7 → 57 | **57** |
  | Y7_strict_increasing | 严格递增最少操作（[1,1,1]→3；[1,2,2]→1）→ 31 | **31** |
  | Y8_candy | 分发糖果（[1,0,2]→5；[1,2,2]→4）→ 5*10+4=54 | **54** |
  | Y9_container_water | 盛水容器（[1,8,6,2,5,4,8,3,7]）→ 最大面积 7*7=49 | **49** |
- **可用**：贪心跳跃（当前层可达 `end` + 下一层 `far`）；加油站（累计油量 <0 重置起点）；排序 + 双指针分发；`Vec<(i64,i64)>` 按 `.1` 结束时间冒泡排序 + 贪心选；`[i64;2]/[i64;3]` 找零计数；单次扫描股票最低价；严格递增补齐；左右两遍糖果；双指针盛水（`min(h[l],h[r])*(r-l)`）
- **注意**：输入规模写死；区间调度仅 6 个活动（按 end 排序）；股票未测多次交易费用；跳跃假设总能到达末尾；未测贪心反例/大数
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r9` → 1 passed（191 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2122/6/2116/2118。
- **矩阵**：JSON `summary.r246` + MD `批 175`；**行数 129 不变**；**`miscompile_probes` **192/192**（191→192）**（新测试 1 passed；`--list` 计数 192）；tests 2117→**2118**；evidence OK（**131/2122/6/2116/2118**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 03:43–03:43`（Asia/Shanghai）。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B19 CI**：in_progress/queued R1–R9。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/9；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：in_progress/queued R1–R9；R1 起 push 前 `cargo fmt --check` 0；**B19 0/9 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 175 边界：输入规模写死；区间调度仅 6 个活动（按 end 排序）；股票未测多次交易费用；跳跃假设总能到达末尾；未测贪心反例/大数
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r9_greedy_algorithms_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r9/`（9 `.man` + README）、矩阵（r246/批 175）、B19 台账、报告、P-541、21 §776、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R10+）**：GL-11j/GAP-25 批 176+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
