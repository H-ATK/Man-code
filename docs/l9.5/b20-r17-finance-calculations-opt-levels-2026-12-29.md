# B20-R17（B20 第十七轮；GAP-25 / GL-11j 批 222）——**财务计算（复利/等额本金/直线折旧/折扣税费/汇率手续费/分期余额/AA 分摊/贷款余额/单复利差） 4 O 级**（9 形状：F1、F2、F3、F4、F5、F6、F7、F8、F9）；`miscompile_probes` 239/239；tests 2165；B20 17/40——2026-12-29

> **状态（B20-R17，2026-12-29）**：**B20 第十七轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：success 7 轮（R1–R3、R5–R8）；in_progress/queued R4、R9–R17；**B19**：success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 222：财务计算（复利/等额本金/直线折旧/折扣税费/汇率手续费/分期余额/AA 分摊/贷款余额/单复利差））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r17/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r17_finance_calculations_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | F1_compound | 复利：本金 10000、年 5%、3 年 → 11576 → %256=56 | **56** |
  | F2_equal_principal | 等额本金：12000/12 月/月息 1% → 总利息 780、总还 12780 → %256=236 | **236** |
  | F3_depreciation | 直线折旧：成本 10000、残值 1000、5 年 → 年 1800、3 年后 4600 → %256=248 | **248** |
  | F4_discount_tax | 折扣+税：200 打 9 折 → 180；6% 税 → 190（截断）→ 190 | **190** |
  | F5_exchange | 汇率：100 USD × 7.2 = 720 CNY；1% 手续费 7 → 713 → %256=201 | **201** |
  | F6_installment | 分期：1200 分 12 期 → 月 100；3 期后余 900 → %256=132 | **132** |
  | F7_split_bill | AA 分摊：1000/3 → 333 余 1；最大份额 334 → %256=78 | **78** |
  | F8_loan_balance | 贷款余额：借 10000、月息 1%、月还 1000 → 两期后 8191 → %256=255 | **255** |
  | F9_simple_vs_compound | 单利 1000×10%×3=300；复利 3 年 1331；差 31 → 31 | **31** |
- **可用**：整数分/百分比逐期递推 `x=x*105/100`（截断）；等额本金循环余额 `bal=12000→…→0`、利息 `bal*1/100`；直线折旧 `(cost-salvage)/life`；折扣+税两步取整；汇率 `usd*72/10` 与手续费；分期余额；除法余数 `1000/3` 3、余 1 → 最大份额 334；贷款余额 `bal=bal+bal/100-1000`；单利 vs 复利差
- **注意**：金额/利率整数（分/百分点）；截断取整非四舍五入；未测 f64 利率/等额本息公式；未测负利率/逾期罚息；未测多期摊销表；样本 1–3 期；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r17` → 1 passed（238 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2169/6/2163/2165。
- **矩阵**：JSON `summary.r293` + MD `批 222`；**行数 129 不变**；**`miscompile_probes` **239/239**（238→239）**（新测试 1 passed；`--list` 计数 239）；tests 2164→**2165**；evidence OK（**131/2169/6/2163/2165**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 06:36–06:36`（Asia/Shanghai）。
- **B20 CI**：success 7 轮（R1–R3、R5–R8）；in_progress/queued R4、R9–R17。
- **B19 CI**：success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/17；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：success 7 轮（R1–R3、R5–R8）；in_progress/queued R4、R9–R17；R1 起 push 前 `cargo fmt --check` 0；**B20 0/17 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 222 边界：金额/利率整数（分/百分点）；截断取整非四舍五入；未测 f64 利率/等额本息公式；未测负利率/逾期罚息；未测多期摊销表；样本 1–3 期；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r17_finance_calculations_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r17/`（9 `.man` + README）、矩阵（r293/批 222）、B20 台账、报告、P-589、21 §824、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R18+）**：GL-11j/GAP-25 批 223+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
