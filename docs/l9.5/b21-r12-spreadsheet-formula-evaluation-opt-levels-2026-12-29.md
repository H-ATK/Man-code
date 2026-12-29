# B21-R12（B21 第十二轮；GAP-25 / GL-11j 批 256）——**电子表格公式求值 4 O 级**（9 形状：T1、T2、T3、T4、T5、T6、T7、T8、T9）；`miscompile_probes` 273/273；tests 2199；B21 12/40——2026-12-29

> **状态（B21-R12，2026-12-29）**：**B21 第十二轮**（Lead D453 派 DSH subagent `b21-mainline` 接 B20 40/40；唯一 core writer）；**B20 40/40 收口 `c933bed3`（D452；clean 0/40；tests 2187；miscompile 261/261）**；**CI：B21 success 5 轮（R1–R4、R6）；in_progress/queued R5、R7–R10；B20 success 39 轮（R1–R39）；R40 skip（终稿）；**clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 256：电子表格公式求值）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b21r12/`**（9 `.man` + README）；新测试 `miscompile_probes::b21_r12_spreadsheet_formula_evaluation_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_literal_add | 字面与加法：A1=10、A2=20、A3=A1+A2 → 30 | **30** |
  | T2_sum_range | SUM 范围：A1..A4=1,2,3,4、A5=SUM(A1:A4) → 10 | **10** |
  | T3_average_range | AVERAGE 范围：10,20,30 → 60/3=20 | **20** |
  | T4_dependency_chain | 依赖链：A1=2、A2=3、A3=A1*A2=6、A4=A3+A1=8、A5=A4*A3=48 → 48 | **48** |
  | T5_cycle_detection | 循环引用：A1=A2+1、A2=A1+1 → 未解析 2 格、eval(A1)=−1 → 2*10+(−1+1)=20 | **20** |
  | T6_max_min_range | MAX/MIN 范围：4,9,2,7,5 → MAX=9、MIN=2 → 9*10+2=92 | **92** |
  | T7_subtract_negative | 减法为负：A1=5、A2=9、A3=A1−A2=−4 → (−4+256)%256=252 | **252** |
  | T8_formula_string_sum | 公式字符串 A1+A2+A3：cells=[10,20,30] → 60 | **60** |
  | T9_formula_precedence | 公式字符串 A1+A2*3：cells=[10,20,30] → 10+60=70（先乘后加） | **70** |
- **可用**：单元格操作码表（0 字面、1 加、2 乘、3 减、4 SUM、5 AVG、6 MAX、7 MIN）、`aa`/`bb` 操作数/范围端点；多轮迭代求值（未就绪跳过，changed 收敛）；依赖链拓扑推进；循环引用→未解析计数；范围聚合；`A1+A2`/`A1+A2*3` 字符扫描解析（先乘后加）
- **注意**：≤8 格、整数；循环检测靠迭代收敛；未测字符串公式完整语法/括号/函数调用/绝对引用/跨表；未测浮点/错误传播/重算增量；未测真实表格规模；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b21_r12` → 1 passed（272 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2203/6/2197/2199。
- **矩阵**：JSON `summary.r327` + MD `批 256`；**行数 129 不变**；**`miscompile_probes` **273/273**（272→273）**（新测试 1 passed；`--list` 计数 273）；tests 2198→**2199**；evidence OK（**131/2203/6/2197/2199**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 08:44`（Asia/Shanghai）。
- **CI**：B21 success 5 轮（R1–R4、R6）；in_progress/queued R5、R7–R10。
- **B20 CI**：B20 success 39 轮（R1–R39）；R40 skip（终稿）。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip；**B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17 CI**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/40、B21 0/{r}；不称 clean。
- **并行 Lead**：唯一 core writer `b21-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19/B20 终稿历史。

## 3. 未做 / 边界
- **CI 记录**：B21 success 5 轮（R1–R4、R6）；in_progress/queued R5、R7–R10；R1 起 push 前 `cargo fmt --check` 0；**B21 0/12 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B21 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 256 边界：≤8 格、整数；循环检测靠迭代收敛；未测字符串公式完整语法/括号/函数调用/绝对引用/跨表；未测浮点/错误传播/重算增量；未测真实表格规模；输入写死
- 全量门未跑 → **B21 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b21_r12_spreadsheet_formula_evaluation_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b21r12/`（9 `.man` + README）、矩阵（r327/批 256）、B21 台账、报告、P-624、21 §859、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B21-R13+）**：GL-11j/GAP-25 批 257+；跟踪 B21 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B21 40/40 后停手报 Lead（不自行开 B22）**。
