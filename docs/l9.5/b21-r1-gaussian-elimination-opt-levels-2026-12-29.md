# B21-R1（B21 第一轮；GAP-25 / GL-11j 批 245）——**高斯消元与线性方程组 4 O 级**（9 形状：T1、T2、T3、T4、T5、T6、T7、T8、T9）；`miscompile_probes` 262/262；tests 2188；B21 1/40——2026-12-29

> **状态（B21-R1，2026-12-29）**：**B21 第一轮**（Lead D453 派 DSH subagent `b21-mainline` 接 B20 40/40；唯一 core writer）；**B20 40/40 收口 `c933bed3`（D452；clean 0/40；tests 2187；miscompile 261/261）**；**CI：B21 尚无 run（本轮 push 后触发）；B20 success 34 轮（R1–R31、R33–R34、R36）；in_progress/queued R32、R35、R37–R39；R40 skip（终稿）；**clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 245：高斯消元与线性方程组）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b21r1/`**（9 `.man` + README）；新测试 `miscompile_probes::b21_r1_gaussian_elimination_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_two_by_two | 2×2 消元 2x+y=8、x+2y=7 → x=3,y=2 → 32 | **32** |
  | T2_three_by_three | 3×3 消元 [2,1,1|7;1,3,2|13;1,1,1|6] → x=1,y=2,z=3 → 123 | **123** |
  | T3_pivot_swap | 零主元换行 3×3 [0,1,2|7;1,0,3|11;4,2,0|10] → x=2,y=1,z=3 → 213 | **213** |
  | T4_determinant_trace | 3×3 [[3,2,1],[1,2,3],[2,1,3]]：行列式 12、迹 8 → 12*10+8=128 | **128** |
  | T5_matrix_rank | 3×4 秩 [[1,2,3,4],[2,4,6,8],[1,0,1,2]]：row2=2*row1 → 秩 2 → 2*10+4=24 | **24** |
  | T6_inconsistent_system | 无解判定：x+y=3,x−y=1 → x=2,y=1；x+y=2,2x+2y=5 → 无解 → 21*10+1=211 | **211** |
  | T7_back_substitution | 上三角 [2,1,3|17;0,4,1|14;0,0,2|4] 回代 → x=4,y=3,z=2 → 432%256=176 | **176** |
  | T8_matrix_vector | 矩阵乘向量 [[2,1,3],[1,0,2],[4,1,0]]×[1,2,3] → [13,7,6] → 1376%256=96 | **96** |
  | T9_gauss_jordan_inverse | 2×2 [[2,1],[7,4]] 高斯-约当求逆 → [[4,−1],[−7,2]]（A·A⁻¹=I）→ 4*10+2=42 | **42** |
- **可用**：2×2/3×3 整数高斯消元（行缩放消元 + 回代）；主元交换（零主元换行）；3×3 行列式余子式展开 + 迹；秩（列主元扫描 + 行缩放）；无解判定（消元后 0=非零）；上三角回代；3×3 矩阵乘向量；2×2 高斯-约当求逆 + 乘法校验
- **注意**：整数；规模 ≤3×3 / 3×4；行缩放可能放大中间量（仍远小于 i64）；未测浮点/部分主元数值稳定/大矩阵；未测无解以外的奇异情形；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b21_r1` → 1 passed（261 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2192/6/2186/2188。
- **矩阵**：JSON `summary.r316` + MD `批 245`；**行数 129 不变**；**`miscompile_probes` **262/262**（261→262）**（新测试 1 passed；`--list` 计数 262）；tests 2187→**2188**；evidence OK（**131/2192/6/2186/2188**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 07:59`（Asia/Shanghai）。
- **CI**：B21 尚无 run（本轮 push 后触发）。
- **B20 CI**：B20 success 34 轮（R1–R31、R33–R34、R36）；in_progress/queued R32、R35、R37–R39；R40 skip（终稿）。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip；**B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17 CI**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/40、B21 0/{r}；不称 clean。
- **并行 Lead**：唯一 core writer `b21-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19/B20 终稿历史。

## 3. 未做 / 边界
- **CI 记录**：B21 尚无 run（本轮 push 后触发）；R1 起 push 前 `cargo fmt --check` 0；**B21 0/1 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B21 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 245 边界：整数；规模 ≤3×3 / 3×4；行缩放可能放大中间量（仍远小于 i64）；未测浮点/部分主元数值稳定/大矩阵；未测无解以外的奇异情形；输入写死
- 全量门未跑 → **B21 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b21_r1_gaussian_elimination_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b21r1/`（9 `.man` + README）、矩阵（r316/批 245）、B21 台账、报告、P-613、21 §848、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B21-R2+）**：GL-11j/GAP-25 批 246+；跟踪 B21 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B21 40/40 后停手报 Lead（不自行开 B22）**。
