# B17-R7（B17 第七轮；GAP-25 / GL-11j 批 96）——**`Box` 包装组合 4 O 级**（9 形状：`Box<Option<i64>>`、`Box<Result<i64,i64>>`、`Box<(i64,i64)>`、`Box<Option<Vec<i64>>>`、`Box<Vec<i64>>`+box_take、`Box<String>`+box_take+push、`Box<Box<i64>>`、`Box<Vec<Option<i64>>>`、`Box<Option<String>>`；记录：`*b` 非可变位置 → 用 `box_take`；**`match` 元组模式 E-PARSE-TOKEN**）；`miscompile_probes` 112/112；tests 2038；B17 7/40——2026-12-29

> **状态（B17-R7，2026-12-29）**：**B17 第七轮**（用户 21:45/21:51 新开 40 轮；goal `goal-eba768f9…` active）；**D423/D428：B17 40/40 收口后主线停手、不自动开 B18（Lead 派新 AI 接 B18；自动交接检查 00:00 起每 30 分钟）**；**B16 6/40（暂停时；CI 6/6 success）**；**B15 40/40 收口（clean 0/40）**；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 96：Box 包装组合 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b17r7/`**（9 `.man` + README）；新测试 `miscompile_probes::b17_r7_box_wrappers_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | X1_box_option | `Box<Option<i64>>` Some(5) → match `*b` | **5** |
  | X2_box_result | `Box<Result<i64,i64>>` Ok(7) → match `*b` | **7** |
  | X3_box_tuple | `Box<(i64,i64)>` (3,4) → `b.0*10+b.1` | **34** |
  | X4_box_option_vec | `Box<Option<Vec<i64>>>` Some(len 2) | **2** |
  | X5b_box_vec_take | `Box<Vec<i64>>` → `box_take` → len*10+get(1) | **26** |
  | X6b_box_string_take | `Box<String>` → `box_take` → push "de" → len | **5** |
  | X8_box_box | `Box<Box<i64>>` → take 两层 → 4+3 | **7** |
  | X9_box_vec_option | `Box<Vec<Option<i64>>>` → take → for+match 求和 | **2** |
  | X11_box_option_string | `Box<Option<String>>` → take → match → len | **3** |
- **可用**：`Box<Option<T>>`/`Box<Result<T,E>>`（match `*b`）；`Box<(i64,i64)>` 字段访问（`b.0`）；`Box<Vec<T>>`/`Box<String>` → **`box_take(b)`** 取出后再变；`Box<Box<i64>>` 两层 `box_take`；`Box<Vec<Option<i64>>>`；`Box<Option<String>>`；X12（`Box<(i64,i64,i64)>` → b.0+b.1*10+b.2*100 → **65**）另验。
- **限制（探针实测；未入 9 形）**：**`string_push_str(*b, ...)` / `vec_push(*b, ...)` → E-TYPE-MISMATCH**（首参须为可变 `let mut` 位置；`*b` 不是可变位置）→ 改 `let mut s: String = box_take(b)` 再 push；**`match` 不支持元组模式**（`(a,b) => ...` → E-PARSE-TOKEN：这里需要模式，却看到 `(`）——元组解构用 `let (a,b) = t`（B16-R2）。
- **矩阵**：JSON `summary.r167` + MD `批 96`；**行数 129 不变**；**`miscompile_probes` 111→112/112**（新测试通过）；tests 2037→**2038**；evidence OK（**131/2042/6/2036/2038**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 22:26:41–22:28:48`（Asia/Shanghai）。**本轮无新 CI 结果**。
- **已确认**：**B16 6/6 success（R1–R6）**；**B17 success 1 轮（R1 `b6ad95f6`）**；**B15 success 33 轮**；failure 保留 B15-R25/R26/R27 att1（Windows QEMU choco；非代码）、历史 R10–R14、R35 主 `1336f02f`。
- **仍 in_progress**：**B17-R3 `b5e744fa`**（run 52310594206；22:02 本地起 ~26min）、**B17-R5 `1997e1fa`**（52314405268；22:23 起）、**B17-R6 `e4b3b2bb`**（52315010638；22:26 起）；**B17-R7 提交后 queued**；另历史 run R27 `cd032b6d`、R29 `207cfcb8`；R1/R6/R10/R22/R36/R39/R40 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **B17-R4 `7ba9dc54` 无独立 run**（push-head 为 `[skip ci]` 的 D427 `52b62b09`）→ 其测试改动随 R5 `1997e1fa` run 覆盖；**D427/D428 docs-only `[skip ci]`** 无 run。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 clean 0/40、B16 0/6、B17 0/7；不称 clean。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10；B18 接棒简报 `b18-handoff-brief-2026-12-29.md`；自动交接检查 00:00 起每 30 分钟（D428）。

## 3. 未做 / 边界
- GL-04c M1：**§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准**；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 96 边界：`Box<...>` 单/双层包装；`Box<Box<Vec>>`、`Box<HashMap>` 未测；未新增语言特性。
- 全量门未跑 → **B17 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b17_r7_box_wrappers_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b17r7/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r167/批96）、B17 台账、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B17-R8+）**：回填 CI（B17-R3/R5/R6/R7）；**锁窗口全量门**；GL-11j 批 97+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。**B17 40/40 后停手交 Lead（D423）**。
