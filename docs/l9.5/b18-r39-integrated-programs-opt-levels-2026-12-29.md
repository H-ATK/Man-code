# B18-R39（B18 第三十九轮；GAP-25 / GL-11j 批 166）——**综合大程序（库存/词频/矩阵乘/购物车/成绩单/图书/银行/字符频次/机器人）4 O 级**（9 形状：P1、P2、P3、P4、P5、P6、P7、P8、P9）；`miscompile_probes` 183/183；tests 2109；B18 39/40——2026-12-29

> **状态（B18-R39，2026-12-29）**：**B18 第三十九轮**（Lead D431 派 `b18-mainline` 接 B17 40/40；唯一 core writer）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI 37/37 runs 全绿（att1 R11/R12/R22 保留、att2 success）；B17 clean 仍 0/40（全量门未跑）**；**B18 CI：success 24 轮（R5–R26、R28、R29）；R1–R4 failure @ Format 保留；R24 att2→success、R27 windows audit flake att2 rerun in_progress（D438/task-177 授权）；R30–R38 in_progress；R39 queued**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 166：综合大程序（库存/词频/矩阵乘/购物车/成绩单/图书/银行/字符频次/机器人））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r39/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r39_integrated_programs_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | P1_inventory | Vec<Item> 库存：总价 qty*price 和、贵项计数 2 → 126 | **126** |
  | P2_word_stats | 词频统计：35 字母/8 空格/4 个 'o' → words*10+os=94 | **94** |
  | P3_matrix_product | 2×2 矩阵乘 → c00*10+c11=19*10+50 | **240** |
  | P4_shopping_cart | 购物车小计 115>100 → 9 折 104 | **104** |
  | P5_scoreboard | 成绩单 avg=74、pass=4 → 78 | **78** |
  | P6_library | 图书 total/10=76；maxid=2 | **76** |
  | P7_bank | Vec<Account> 字段写：存/取/余额不足；终值 120+70+30 | **220** |
  | P8_char_freq | HashMap 字符频次 banana（a=3）→ 3 | **3** |
  | P9_robot_walk | 5×5 机器人行走（越界跳过）→ 终位 (2,1) → 21 | **21** |
- **可用**：struct + Vec + for-in + 字段写（`ac[idx].balance = ...`）；String 逐字符统计（pop→letters/spaces/'o'）；二维矩阵乘（`[[i64;2];2]`）；折扣分支 `sub - sub/10`；avg/max/min/pass 成绩单；`Vec<Book>` max 追踪 id；`HashMap<char as i64, i64>` 频次（contains→get 递增）；方向数组 + 坐标模拟 + 越界检查
- **注意**：输入规模写死（4 项/43 字符/5 学生/5×5 网格）；未测多文件/模块；程序规模仍单文件；未测错误处理与 I/O
- **CI 观察（R39 回合）**：**R24 `ed2d59f7` att2 → completed success**（linux-full LLVM 下载基础设施失败 rerun 后过；att1 failure 保留）；**R27 `3be287a5` att2 仍 in_progress**（windows manc audit flake rerun）；success 24 轮。
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r39` → 1 passed（182 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2113/6/2107/2109。
- **矩阵**：JSON `summary.r237` + MD `批 166`；**行数 129 不变**；**`miscompile_probes` **183/183**（182→183）（新测试 1 passed；`--list` 计数 183）；tests 2108→**2109**；evidence OK（**131/2113/6/2107/2109**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 03:05–03:07`（Asia/Shanghai）。
- **B18 CI**：**success 24 轮（R5–R26、R28、R29；R24 att2 → success）**；R1–R4 failure @ Format 保留；**R27 att2 rerun in_progress**（windows manc audit flake）；R30–R38 in_progress；R39 queued。
- **B17 CI**：**37/37 runs success（全绿）**（att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success；Lead docs 提交 `8093565b` run 52339743922 success（非 B18）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/39；不称 clean。
- **并行 Lead**：唯一 core writer `b18-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17 终稿历史。

## 3. 未做 / 边界
- **B18 CI 记录**：success 24 轮（R5–R26、R28、R29；R24 att2 success）；R1–R4 failure @ Format 保留；R27 att2 in_progress（D438/task-177）；R30–R38 in_progress；R39 queued；R5 起 push 前 `cargo fmt --check` 0；**B18 0/39 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B18 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 166 边界：综合大程序（多算法整合）；未新增语言特性。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r39_integrated_programs_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r39/`（9 `.man` + README）、矩阵（r237/批 166）、B18 台账、报告、P-531、21 §766、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R40+）**：**R40 终稿（批 167；docs-only `[skip ci]`；B18 40/40 收口报告 + 全量 checkpoint + 停手报 Lead）**；跟踪 B18-R27 att2 与 R30–R39 CI；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
