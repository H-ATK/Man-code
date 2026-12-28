# B20-R3（B20 第三轮；GAP-25 / GL-11j 批 208）——**排队与离散事件模拟（银行窗口/打印机/电梯/医院分诊/收费站/咖啡店/流水线/餐厅翻台/停车场） 4 O 级**（9 形状：Q1、Q2、Q3、Q4、Q5、Q6、Q7、Q8、Q9）；`miscompile_probes` 225/225；tests 2151；B20 3/40——2026-12-29

> **状态（B20-R3，2026-12-29）**：**B20 第三轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：in_progress/queued R1–R3；**B19**：success 36 轮（R1–R36）；in_progress/queued R37–R39；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 208：排队与离散事件模拟（银行窗口/打印机/电梯/医院分诊/收费站/咖啡店/流水线/餐厅翻台/停车场））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r3/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r3_queue_event_simulation_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | Q1_bank_queue | 银行 2 窗口 5 客户：总等待 4、末完成时刻 7 → 47 | **47** |
  | Q2_printer | 打印机（2 页/分）作业 6/4/10 页到达 0/1/2：完成 3/5/10，和 18 → 190 | **190** |
  | Q3_elevator | 电梯从 0 层依次到 3→1→4→2→5：总行程 13、终层 5 → 135 | **135** |
  | Q4_hospital | 医院 3 医生 6 患者服务 5/3/4/2/6/1 → 负载 6/5/10，最大 10、总 21 → 121 | **121** |
  | Q5_toll | 收费站 2 车道 5 车：总等待 4、两车道末完成 7/7 → (4*100+7*10+7)%256=221 | **221** |
  | Q6_coffee | 咖啡店单窗口到达 0/1/2/4/6 服务 2/3/1/2/1：等待和 8、等待 4 人 → 84 | **84** |
  | Q7_factory | 两阶段流水线 A=[2,3,1,4,2] B=[3,2,4,1,2]：makespan 14、A 完工 12 → 152 | **152** |
  | Q8_restaurant | 餐厅 3 桌 6 批客人：入座 6、等待和 3、拒绝 0 → 63 | **63** |
  | Q9_parking | 停车场容量 3、12 条进出事件：峰值 3、拒绝 1 → 31（终占用 3） | **31** |
- **可用**：数组存储到达/服务时间；`free` 时间表 + 最早就绪窗口选择（`f0<=f1`/三窗口 min）；`if t < a { t = a }` 时间推进；单服务器等待统计；流水线两阶段 `t1+=a; t2=max(t2,t1); t2+=b`；餐厅入座/等待/拒绝分支 + 最早空桌；停车场容量占用/峰值/拒绝事件
- **注意**：客户/任务 5–6 个；时间单位为整数分钟；未测随机到达/概率分布；未测优先队列调度；未测多队列/抢占；未测浮点利用率；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r3` → 1 passed（224 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2155/6/2149/2151。
- **矩阵**：JSON `summary.r279` + MD `批 208`；**行数 129 不变**；**`miscompile_probes` **225/225**（224→225）**（新测试 1 passed；`--list` 计数 225）；tests 2150→**2151**；evidence OK（**131/2155/6/2149/2151**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 05:41–05:41`（Asia/Shanghai）。
- **B20 CI**：in_progress/queued R1–R3。
- **B19 CI**：success 36 轮（R1–R36）；in_progress/queued R37–R39；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/3；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：in_progress/queued R1–R3；R1 起 push 前 `cargo fmt --check` 0；**B20 0/3 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 208 边界：客户/任务 5–6 个；时间单位为整数分钟；未测随机到达/概率分布；未测优先队列调度；未测多队列/抢占；未测浮点利用率；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r3_queue_event_simulation_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r3/`（9 `.man` + README）、矩阵（r279/批 208）、B20 台账、报告、P-575、21 §810、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R4+）**：GL-11j/GAP-25 批 209+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
