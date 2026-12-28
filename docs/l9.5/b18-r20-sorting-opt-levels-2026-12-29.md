# B18-R20（B18 第二十轮；GAP-25 / GL-11j 批 147）——**手写排序算法（冒泡/选择/插入/计数/归并/划分/逆序对）4 O 级**（9 形状：S1、S2、S3、S4、S5、S6、S7、S8、S9）；`miscompile_probes` 164/164；tests 2090；B18 20/40——2026-12-29

> **状态（B18-R20，2026-12-29）**：**B18 第二十轮**（Lead D431 派 `b18-mainline` 接 B17 40/40；唯一 core writer）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI 37/37 runs 全绿（att1 R11/R12/R22 保留、att2 success）；B17 clean 仍 0/40（全量门未跑）**；**B18 CI：R5–R11 → success 4/4（7 轮 success）；R1–R4 failure @ Format 保留；R12–R19 in_progress；R20 queued**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；**R20 检查点：全量 `miscompile_probes` 164 passed/0 failed（485.22s）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 147：手写排序算法（冒泡/选择/插入/计数/归并/划分/逆序对））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r20/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r20_sorting_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | S1_bubble_sort | 冒泡 [5,1,4,2,3] → 升序；v0*10+v4 | **15** |
  | S2_selection_sort | 选择 [9,3,7,1,5] → v1*10+v3=3*10+7 | **37** |
  | S3_insertion_sort | 插入 [5,2,4,1,3]（usize 下标）→ v2*10+v3 | **34** |
  | S4_counting_sort | 计数排序 cnt[5] → out1*10+out4=1*10+3 | **13** |
  | S5_bubble_desc | 冒泡降序 → v0*10+v4=5*10+1 | **51** |
  | S6_merge_two | 归并两有序 Vec → len6*10+out3(4) | **64** |
  | S7_lomuto_partition | Lomuto pivot=4 → i*10+v0=3*10+3 | **33** |
  | S8_insert_sorted | 有序 Vec 插入 4 → v2*10+v3=4*10+5 | **45** |
  | S9_count_inversions | O(n²) 逆序对计数 [5..1] → 10 | **10** |
- **可用**：嵌套 `while` + `usize` 循环变量 + `vec_len`；`v[j as usize]` / `v[j - 1usize]` 下标与交换；冒泡/选择/插入（原地）/计数（`[i64;5]` 计数数组）/归并（两有序 Vec）/Lomuto 划分/有序插入/逆序对；`vec_insert(v, pos, x)` 保持有序；两有序 Vec 归并（`a[i] <= b[j]` 分支 + 尾巴循环）
- **注意**：**`-1i64 as usize + 1usize` → usize 溢出 trap（panic_handler loop；4 O 级一致）**；`-1i64 as usize` 单独 = usize::MAX（`as i64` 得 -1 → exit 255）——checked overflow = defined failure（非错编译）；插入排序/选择排序用 `usize` 下标避免负值转 usize；负 j 不可再 `+1usize`；越界下标 = trap（本批全部界内）
- **🏁 R20 检查点（全量）**：`cargo test -p lanc --test miscompile_probes` → **164 passed, 0 failed**（485.22s；含 B18 R1–R20 全部 135 新形 + B17 144 基线）。
- **⚠ R20 观测（非错编译，已记限制）**：插入排序首版 `j: i64` 到 `-1` 后 `v[j as usize + 1usize]` 造成 usize 溢出 → **runtime trap（panic_handler loop）**；4 O 级一致；最小复现 `-1i64 as usize + 1usize` 同 trap；`-1i64 as usize`=usize::MAX（单独 cast 后 `as i64` → exit 255）。属 checked-overflow **defined failure**，非静默错编译；改用 `usize` 下标后 4 O 级一致（34）。**不登记 IR/P0**。
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r20` → 1 passed（163 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2094/6/2088/2090。
- **矩阵**：JSON `summary.r218` + MD `批 147`；**行数 129 不变**；**`miscompile_probes` **164/164**（163→164）（新测试 1 passed；`--list` 计数 164）；tests 2089→**2090**；evidence OK（**131/2094/6/2088/2090**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 02:03–02:06`（Asia/Shanghai）。
- **B18 CI**：**R5–R11 → success 4/4（7 轮 success：R5/R6/R7/R8/R9/R10/R11）**；R1–R4 failure @ Format 步保留；**R12–R19 in_progress**；R20 提交后 queued。
- **B17 CI**：**37/37 runs success（全绿）**（att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success；Lead docs 提交 `8093565b` run 52339743922 success（非 B18）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/20；不称 clean。
- **并行 Lead**：唯一 core writer `b18-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17 终稿历史。

## 3. 未做 / 边界
- **R20 检查点**：全量 `cargo test -p lanc --test miscompile_probes` → **164 passed / 0 failed（485.22s）**；含 B18 R1–R20 全部 135 新形。
- **R20 观测**：`-1i64 as usize + 1usize` → usize 溢出 trap（4 O 级一致）；`-1i64 as usize`=MAX（exit 255）——checked-overflow defined failure，非错编译；**不登记 IR/P0**；插入排序改 usize 下标后正常。
- **B18 CI 记录**：R5–R11 success（7 轮）；R1–R4 failure @ Format 保留；R12–R19 in_progress；R20 queued；R5 起 push 前 `cargo fmt --check` 0；**B18 0/20 clean**（CI 未全绿 + 全量门未跑）。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B18 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r20_sorting_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r20/`（9 `.man` + README）、矩阵（r218/批 147）、B18 台账、报告、P-512、21 §747、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R21+）**：GL-11j 批 148+（搜索/二分算法手写）；跟踪 B18-R12–R20 CI（R12–R19 in_progress）；R30/R40 全量 checkpoint（R20 已过）；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
