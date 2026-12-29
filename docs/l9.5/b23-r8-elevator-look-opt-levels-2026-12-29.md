# B23-R8（B23 第八轮；GAP-25 / GL-11j 批 332）——**电梯调度 LOOK（上行/下行/换向/停靠/总行程）4 O 级**（9 形状）；`miscompile_probes` 349/349；tests 2275；**B23 8/40**——2026-12-29

> **状态（B23-R8，2026-12-29）**：**B23 第八轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~20:35）：B21 R1–R40 success（40）；B22 R1–R29 success（29）；B22 R30–R39 in_progress（10）；R40 新 run 待跑；未见 failure；不 rerun**；clean 0/8（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 332：电梯调度 LOOK）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r8/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r8_elevator_look_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；10 层、电梯在 5 上行；请求 {1,2,3,7,8,9,10}：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_total_distance | 总行程 14 | **14** |
  | T2_first_stop | 首停 7 | **7** |
  | T3_last_stop | 末停 1 | **1** |
  | T4_up_stops | 上停 4 | **4** |
  | T5_down_stops | 下停 3 | **3** |
  | T6_max_floor | 至 10 | **10** |
  | T7_turn_floor | 换向 10 | **10** |
  | T8_stops_total | 停靠 7 | **7** |
  | T9_served_all | 全部服务 1 | **1** |
- **可用**：`req[11]` 楼层请求位；起点 5；上行 `f=start..10` 遇 req → `dist += f−prev; prev=f; up++`；换向 `turn=prev`；下行 `f=start−1..1` 遇 req → `dist += prev−f; prev=f; down++`；`stops=up+down`。
- **注意**：固定 10 层/7 请求/起点 5/初始向上；无请求到达时序/容量/多人；LOOK 语义（到最远请求即换向）；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r403` + MD `批 332`；行数 129 不变；`miscompile_probes` 348→**349/349**；tests 2274→**2275**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 21:07`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~20:35）**：**B21 R1–R40 success（40）**；**B22 R1–R29 success（29）**；**B22 R30–R39 in_progress（10）**；R40 新 run 待跑；未见 failure；不 rerun。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/8（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R9（批 333）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
