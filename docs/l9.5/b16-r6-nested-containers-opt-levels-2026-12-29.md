# B16-R6（B16 第六轮；GAP-25 / GL-11j 批 89）——**容器嵌套组合 4 O 级**（9 形状：`Vec<Option<i64>>`、`Option<Vec<i64>>`、`Vec<(i64,i64)>`、`Option<(i64,i64)>`、`Result<Vec<i64>,i64>`、`Result<(i64,i64),i64>`、`Vec<Option<i64>>` pop、`Vec<Result<i64,i64>>`、`Option<Vec<(i64,i64)>>`；**限制：`Vec<Vec<i64>>`/`Vec<(String,i64)>`/`Vec<Box<i64>>` → E-UNSUPPORTED；`Option<Option<i64>>`/`Result<Option<i64>,i64>` → E-INFER-AMBIGUOUS**）；`miscompile_probes` 105/105；tests 2031；B16 6/40——2026-12-29

> **状态（B16-R6，2026-12-29）**：**B16 第六轮**（B15 40/40 收口后 D413 连续制）；**本轮结束后按用户指示（“本轮结束后先暂停”）暂停自动续轮（goal 保持 active，由用户恢复）**；**B15 40/40 收口（clean 0/40；CI 未 4/4 → M1 未达退出标准）**；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 89：容器嵌套组合 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b16r6/`**（9 `.man` + README）；新测试 `miscompile_probes::b16_r6_nested_containers_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | V1_vec_option | `Vec<Option<i64>>` Some(3)/None/Some(7) → 10 | **10** |
  | V2_option_vec | `Option<Vec<i64>>` len=2 → ×10 | **20** |
  | V3_vec_tuple | `Vec<(i64,i64)>` (1,2)+(3,4) → 10 | **10** |
  | V4_option_tuple | `Option<(i64,i64)>` (2,5) → 25 | **25** |
  | V7_result_vec | `Result<Vec<i64>,i64>` Ok(v) → len 1 | **1** |
  | W2_result_tuple | `Result<(i64,i64),i64>` (2,3) → 23 | **23** |
  | W3_vec_option_pop | `Vec<Option<i64>>` pop 6+4 | **10** |
  | W4_vec_result | `Vec<Result<i64,i64>>` Ok5+Err→100 | **105** |
  | W5_option_vec_tuple | `Option<Vec<(i64,i64)>>` w[0] (7,8) → 15 | **15** |
- **可用**：`Vec<Option<i64>>`、`Option<Vec<i64>>`、`Vec<(i64,i64)>`、`Option<(i64,i64)>`、`Result<Vec<i64>,i64>`、`Result<(i64,i64),i64>`、`Vec<Result<i64,i64>>`、`Option<Vec<(i64,i64)>>`；`vec_pop` 返回 `Option<i64>`。
- **不支持/限制（探针实测；未入 9 形）**：**`Vec<Vec<i64>>`** `for x in xs` → **E-UNSUPPORTED**（值遍历是元素复制；`Vec<i64>` 非 Copy）；**`Vec<(String,i64)>`** 与 **`Vec<Box<i64>>`** → **E-UNSUPPORTED**（`v[i]` 下标仅支持可复制的纯数据元素/非 Copy 元素）；**`Option<Option<i64>>`** 与 **`Result<Option<i64>,i64>`** → **E-INFER-AMBIGUOUS**（无法推断 `Option` 的实例：需要类型上下文）。
- **矩阵**：JSON `summary.r160` + MD `批 89`；**行数 129 不变**；**`miscompile_probes` 104→105/105**（新测试通过）；tests 2030→**2031**；evidence OK（**131/2035/6/2029/2031**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 21:44:56`（Asia/Shanghai）。**本轮无新 CI 变化**：B15 success 30 轮（R2–R5、R7–R9、R11–R21、R23–R27、R28–R34；R25/R26/R27 att2）；failure 保留 B15-R25/R26/R27 att1（Windows QEMU choco failure；非代码）、历史 R10–R14、R35 主 `1336f02f`。
- **仍 in_progress（正常等待）**：**B15-R35 `69cf325b`**（21:12 本地起 ~32min）、**B15-R37 `2ff46224`**、**B15-R38 `5206020b`**、**B16-R1 `663a30df`**、**B16-R2 `33dfffb0`**、**B16-R3 `64f34d1e`**、**B16-R4 `20785ea8`**、**B16-R5 `b362234d`**；另历史 run R27 `cd032b6d`、R29 `207cfcb8`；**B16-R6 提交后 queued**；R1/R6/R10/R22/R36/R39/R40 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 clean 0/40、B16 0/6；不称 clean。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 3. 暂停交接（用户 2026-12-28 21:43 指示：“本轮结束后先暂停”）
- **本轮（B16-R6）收口后暂停自动续轮**；**goal 保持 active（不 complete）**；**不新增 B16-R7 代码/探针**；不自行完成目标。
- **恢复时从 B16-R7（批 90+）开始**：①回填 CI（B15-R35、R37/R38、B16-R1–R6）；②锁窗口全量门（若锁可用按 D407 先例核后回收）；③GL-11j 批 90+；④SL-2 一般 borrow（P-384 待 Lead）；⑤交 Lead/task-147 独立 verify（§9-7）；⑥23 章/文档同步；⑦D398 等用户项。
- **待用户**：D398 glibc 边界；发布/编辑器/白帽/Pure 范围/waiver 等；无付费；不发布。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b16_r6_nested_containers_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b16r6/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r160/批89）、B16 台账、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- 不称 clean / M1 完成 / 安全 / 多核；不预判 v57；不发布。
