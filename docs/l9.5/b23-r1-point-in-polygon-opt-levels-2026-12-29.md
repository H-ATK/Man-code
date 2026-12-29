# B23-R1（B23 第一轮；GAP-25 / GL-11j 批 325）——**点在多边形内（鞋带面积/周长/射线法/边界判定）4 O 级**（9 形状）；`miscompile_probes` 342/342；tests 2268；**B23 1/40**——2026-12-29

> **状态（B23-R1，2026-12-29）**：**B23 第一轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d`、终稿 `b22-final-2026-12-29.md` 后不停自动开 B23）；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~20:35）：B21 R1–R40 success（40）；B22 R1–R29 success（29）；B22 R30–R39 in_progress（10）；R40 新 run 待跑；未见 failure；不 rerun**；clean 0/1（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 325：点在多边形内/面积/周长）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r1/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r1_point_in_polygon_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；方形 [(2,2),(12,2),(12,12),(2,12)]：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_area | 鞋带面积 100 | **100** |
  | T2_perimeter | 周长 40 | **40** |
  | T3_inside_5_5 | 内 1 | **1** |
  | T4_out_15_5 | 外 0 | **0** |
  | T5_out_1_5 | 外 0 | **0** |
  | T6_inside_11_11 | 内 1 | **1** |
  | T7_out_5_1 | 外 0 | **0** |
  | T8_boundary_vertex | 顶点边界 1 | **1** |
  | T9_boundary_edge | 边上边界 1 | **1** |
- **可用**：`inside(px,py,xs,ys,n)`：先边界（`cross==0` 且 x/y 在边 bbox 内 → 1），再射线法（`(y1-py)*(y2-py)<0`；`xint=x1+(x2-x1)*(py-y1)/(y2-y1)`；`px<xint` 计数；`cnt%2`）；鞋带 `area2 += x_i*y_j − x_j*y_i`；周长 `|dx|+|dy|`；`&[i64]` 切片形参；负值用 `0i64 - x`。
- **注意**：仅凸轴对齐方形 4 顶点；射线法整数除法（y 不过顶点时精确）；边界并入 1（未单列 2）；未测凹/自交多边形；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r396` + MD `批 325`；行数 129 不变；`miscompile_probes` 341→**342/342**；tests 2267→**2268**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. B23 起 / CI / 门 / 锁
- **B23 起**：新台账 `docs/l9.5/mainline-40-rounds-2026-12-29-b23.md`（+`.backup.md` +仓外 `b23-work\ledger-backup.md`）；R1 批 325；矩阵 r396；P-693；21 §929；探针 `b23r1/`；测试 `b23_r1_*`。
- **CI 查询（~20:35）**：**B21 R1–R40 success（40）**；**B22 R1–R29 success（29）**；**B22 R30–R39 in_progress（10）**；R40 新 run 待跑；未见 failure；不 rerun；未全绿 → 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/1；不称 clean**。
- **下一步**：B23-R2（批 326）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
