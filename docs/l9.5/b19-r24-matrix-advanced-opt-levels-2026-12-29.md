# B19-R24（B19 第二十四轮；GAP-25 / GL-11j 批 190）——**矩阵进阶（转置/对称判断/单位阵判断/主副对角和/旋转 90°/矩阵加法缩放/2×2 行列式/稀疏非零计数/行最大值） 4 O 级**（9 形状：M1、M2、M3、M4、M5、M6、M7、M8、M9）；`miscompile_probes` 207/207；tests 2133；B19 24/40——2026-12-29

> **状态（B19-R24，2026-12-29）**：**B19 第二十四轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：success 13 轮（R1–R13）；in_progress/queued R14–R24；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 190：矩阵进阶（转置/对称判断/单位阵判断/主副对角和/旋转 90°/矩阵加法缩放/2×2 行列式/稀疏非零计数/行最大值））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r24/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r24_matrix_advanced_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | M1_transpose | 转置 2×3 → 3×2，加权校验和 → 86 | **86** |
  | M2_symmetric | 对称判断：[[1,2],[2,3]] 真、[[1,2],[3,4]] 假、[[5,0],[0,5]] 真 → 21 | **21** |
  | M3_identity | 单位阵判断：I3 真、换位阵假 → 11 | **11** |
  | M4_diagonal_sums | 主对角和 16、副对角和 13（[[2,3,1],[4,5,6],[7,8,9]]）→ 173 | **173** |
  | M5_rotate90 | 顺时针旋转 90°（1..9 矩阵）→ 加权校验和 225 | **225** |
  | M6_add_scale | 矩阵加法缩放 A+2B：[[1,2],[3,4]]+2[[5,6],[7,8]] → 和 62 | **62** |
  | M7_determinant2x2 | 2×2 行列式：[[3,2],[1,4]]=10、[[5,3],[2,1]]=−1 → 10*10+|−1|=101 | **101** |
  | M8_sparse_row_sums | 稀疏矩阵 [[0,1,0],[2,0,3],[0,0,4]] → 非零 4、行和合计 10 → 50 | **50** |
  | M9_row_maxima | 行最大值 [[1,5,3],[9,2,8],[4,7,6]] → 5+9+7=21、3 行 → 213 | **213** |
- **可用**：二维数组 `[[i64; 3]; 3]`/`[[i64; 2]; 2]`；转置 `b[j][i]=a[i][j]`；对称/单位阵逐元素判定；主/副对角和；旋转 90° `b[j][n-1-i]=a[i][j]`；矩阵加缩放 `a[i][j]+2*b[i][j]`；2×2 行列式 `ad-bc`；稀疏非零计数 + 行和；行最大值扫描；`Vec` 校验和
- **注意**：矩阵 2×2/2×3/3×3 写死；未测 4×4 以上/大数溢出；行列式仅 2×2；未测矩阵乘法（B18 已测）；未测稀疏压缩存储；未测浮点矩阵
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r24` → 1 passed（206 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2137/6/2131/2133。
- **矩阵**：JSON `summary.r261` + MD `批 190`；**行数 129 不变**；**`miscompile_probes` **207/207**（206→207）**（新测试 1 passed；`--list` 计数 207）；tests 2132→**2133**；evidence OK（**131/2137/6/2131/2133**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 04:33–04:33`（Asia/Shanghai）。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B19 CI**：success 13 轮（R1–R13）；in_progress/queued R14–R24。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/24；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：success 13 轮（R1–R13）；in_progress/queued R14–R24；R1 起 push 前 `cargo fmt --check` 0；**B19 0/24 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 190 边界：矩阵 2×2/2×3/3×3 写死；未测 4×4 以上/大数溢出；行列式仅 2×2；未测矩阵乘法（B18 已测）；未测稀疏压缩存储；未测浮点矩阵
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r24_matrix_advanced_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r24/`（9 `.man` + README）、矩阵（r261/批 190）、B19 台账、报告、P-556、21 §791、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R25+）**：GL-11j/GAP-25 批 191+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
