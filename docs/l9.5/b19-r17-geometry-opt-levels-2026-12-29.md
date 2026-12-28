# B19-R17（B19 第十七轮；GAP-25 / GL-11j 批 183）——**计算几何（曼哈顿/欧氏平方距离/圆内判断/矩形相交/鞋带面积/凸包单调链/点积叉积/直线侧/最近点对/点在三角形） 4 O 级**（9 形状：J1、J2、J3、J4、J5、J6、J7、J8、J9）；`miscompile_probes` 200/200；tests 2126；B19 17/40——2026-12-29

> **状态（B19-R17，2026-12-29）**：**B19 第十七轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：success 7 轮（R1–R6、R9）；in_progress/queued R7–R8、R10–R17；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 183：计算几何（曼哈顿/欧氏平方距离/圆内判断/矩形相交/鞋带面积/凸包单调链/点积叉积/直线侧/最近点对/点在三角形））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r17/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r17_geometry_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | J1_distances | P(1,2) Q(4,6)：曼哈顿 7、欧氏平方 25 → 7*10+25=95 | **95** |
  | J2_point_in_circle | 圆内判断（圆心 0,0 r=3）：(2,2) 内、(1,1) 内、(3,3) 外 → 21 | **21** |
  | J3_rect_overlap | 矩形相交 4 例：重叠真、包含真、分离假、相切假 → 22 | **22** |
  | J4_shoelace_area | 鞋带面积：矩形 (0,0)(4,0)(4,3)(0,3) → 12；三角形 → 6 → 126 | **126** |
  | J5_convex_hull | 单调链凸包（(0,0),(2,0),(2,2),(0,2),(1,1)）→ 4 顶点、周长 8 → 48 | **48** |
  | J6_dot_cross | 向量 u(3,4)·v(1,2)：点积 11、叉积 2 → 112 | **112** |
  | J7_line_side | 有向直线 (0,0)→(4,0)：(2,1) 左、(2,-1) 右、(3,0) 线上 → 123 | **123** |
  | J8_closest_pair | 最近点对（5 点）→ 最小距离平方 5、n=5 → 55 | **55** |
  | J9_point_in_triangle | 点在三角形 (0,0)(4,0)(0,4)：(1,1) 内→1、(2,2) 边上→2、(3,3) 外→3 → 123 | **123** |
- **可用**：struct Point `{ x: i64, y: i64 }` + `Vec<Point>`；`dx*dx+dy*dy` 欧氏平方；圆内 `<= r*r`；矩形重叠/包含/相切判定（严格 `<`）；鞋带公式 `x_i*y_{i+1}-x_{i+1}*y_i`（`abs/2`）；单调链凸包（按 x,y 排序 + `cross<=0` 弹栈，`Vec<Point>` 栈）；点积/叉积；`tri2` 有向面积判点在内/边上/外
- **注意**：坐标小整数（≤9）；未测大坐标溢出/浮点；凸包仅 5 点/单调链；未测共线重复点去重；矩形边与边平行坐标轴；未测线段相交一般式
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r17` → 1 passed（199 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2130/6/2124/2126。
- **矩阵**：JSON `summary.r254` + MD `批 183`；**行数 129 不变**；**`miscompile_probes` **200/200**（199→200）**（新测试 1 passed；`--list` 计数 200）；tests 2125→**2126**；evidence OK（**131/2130/6/2124/2126**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 04:10–04:10`（Asia/Shanghai）。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B19 CI**：success 7 轮（R1–R6、R9）；in_progress/queued R7–R8、R10–R17。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/17；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：success 7 轮（R1–R6、R9）；in_progress/queued R7–R8、R10–R17；R1 起 push 前 `cargo fmt --check` 0；**B19 0/17 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 183 边界：坐标小整数（≤9）；未测大坐标溢出/浮点；凸包仅 5 点/单调链；未测共线重复点去重；矩形边与边平行坐标轴；未测线段相交一般式
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r17_geometry_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r17/`（9 `.man` + README）、矩阵（r254/批 183）、B19 台账、报告、P-549、21 §784、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R18+）**：GL-11j/GAP-25 批 184+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
