# B20-R11（B20 第十一轮；GAP-25 / GL-11j 批 216）——**计算几何进阶（凸包/鞋带面积/点在线段/线段相交/点在多边形内/最近点对/圆相交/矩形重叠/凸多边形判定） 4 O 级**（9 形状：G1、G2、G3、G4、G5、G6、G7、G8、G9）；`miscompile_probes` 233/233；tests 2159；B20 11/40——2026-12-29

> **状态（B20-R11，2026-12-29）**：**B20 第十一轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：success 4 轮（R1–R3、R5）；failure R4（保留）；in_progress/queued R6–R11；**B19**：success 38 轮（R1–R36、R38–R39）；failure R37（保留）；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 216：计算几何进阶（凸包/鞋带面积/点在线段/线段相交/点在多边形内/最近点对/圆相交/矩形重叠/凸多边形判定））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r11/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r11_computational_geometry_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | G1_convex_hull | Andrew 凸包 7 点 → 4 点、鞋带面积 3 → 43 | **43** |
  | G2_shoelace | 鞋带公式：4×3 矩形面积 12、直角三角形面积 6 → 126 | **126** |
  | G3_point_on_segment | 点在线段：线段 (1,1)–(3,3) 上 (2,2)/(1,1) 是、(2,3)/(4,4) 否 → 2/4 → 24 | **24** |
  | G4_segment_intersect | 线段相交 3 对：X 形交、共线不交、T 形交 → 2/3 → 23 | **23** |
  | G5_point_in_polygon | 射线法点在正方形内：(2,2)/(1,1)/(3,3) 内、(5,2)/(2,−1) 外 → 3/5 → 35 | **35** |
  | G6_closest_pair | 最近点对（5 点暴力）：最小距离平方 10 → 105 | **105** |
  | G7_circle_intersections | 圆相交计数：(0,0,5)/(6,0,5) → 2；(0,0,3)/(10,0,2) → 0；(0,0,5)/(3,0,2) 内切 → 1 → 201 | **201** |
  | G8_rect_overlap | 矩形重叠：(0,0,4,3)∩(2,1,6,5)=4、(0,0,2,2)∩(3,3,5,5)=0、(2,1,6,5)∩(5,4,7,7)=1 → 401%256=145 | **145** |
  | G9_convex_polygon | 凸多边形判定 [是,否,是] → 101 | **101** |
- **可用**：叉积 `(b-a)×(c-a)` 作为基础；Andrew 单调链凸包（排序 + 下/上链 `cross<=0` 弹栈 + 索引栈 `h[k-2],h[k-1]`）；鞋带公式 `Σ xi*yj - xj*yi`；点在线段=叉积 0 且包围盒；线段严格相交=四次叉积符号；射线法点在多边形内（整数叉积比较免浮点）；最近点对暴力 `d2=dx*dx+dy*dy`；圆相交 `d² 与 (r1±r2)²` 比较；矩形重叠 `min(x2)-max(x1)`；凸多边形=相邻叉积同号
- **注意**：点 3–7、坐标小整数；未测共线/重合退化边界；未测浮点坐标/精度；未测旋转卡壳/最近点分治；圆只测整数距离判定；未测自交多边形；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r11` → 1 passed（232 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2163/6/2157/2159。
- **矩阵**：JSON `summary.r287` + MD `批 216`；**行数 129 不变**；**`miscompile_probes` **233/233**（232→233）**（新测试 1 passed；`--list` 计数 233）；tests 2158→**2159**；evidence OK（**131/2163/6/2157/2159**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 06:24–06:24`（Asia/Shanghai）。
- **B20 CI**：success 4 轮（R1–R3、R5）；failure R4（保留）；in_progress/queued R6–R11。
- **B19 CI**：success 38 轮（R1–R36、R38–R39）；failure R37（保留）；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/11；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：success 4 轮（R1–R3、R5）；failure R4（保留）；in_progress/queued R6–R11；R1 起 push 前 `cargo fmt --check` 0；**B20 0/11 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 216 边界：点 3–7、坐标小整数；未测共线/重合退化边界；未测浮点坐标/精度；未测旋转卡壳/最近点分治；圆只测整数距离判定；未测自交多边形；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r11_computational_geometry_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r11/`（9 `.man` + README）、矩阵（r287/批 216）、B20 台账、报告、P-583、21 §818、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R12+）**：GL-11j/GAP-25 批 217+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
