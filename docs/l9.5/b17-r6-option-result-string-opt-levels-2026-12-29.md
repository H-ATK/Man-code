# B17-R6（B17 第六轮；GAP-25 / GL-11j 批 95）——**`Option` / `Result` 包装 `String` 4 O 级**（9 形状：`Option<String>` Some/None、`Result<String,i64>` Ok/Err、Some 后 string_eq、match 提取后 push、`Holder { o: Option<String> }` 字段、Result 提取后 push）；`miscompile_probes` 111/111；tests 2037；B17 6/40——2026-12-29

> **状态（B17-R6，2026-12-29）**：**B17 第六轮**（用户 21:45/21:51 新开 40 轮；goal `goal-eba768f9…` active）；**D423/D428：B17 40/40 收口后主线停手、不自动开 B18（Lead 派新 AI 接 B18；自动交接检查 00:00 起每 30 分钟）**；**B16 6/40（暂停时；CI 6/6 success）**；**B15 40/40 收口（clean 0/40）**；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 95：Option / Result 包装 String 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b17r6/`**（9 `.man` + README）；新测试 `miscompile_probes::b17_r6_option_result_string_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | P1_option_some | `Option::Some("abc")` → match → string_len | **3** |
  | P2_result_ok | `Result::Ok("ab")` → match → len | **2** |
  | P3_result_err | `Result::Err(5)` → 5 | **5** |
  | P4_option_none | `Option::None` → 7 | **7** |
  | P5_option_eq | Some("ab") → match 内 string_eq → bool → 1 | **1** |
  | P7_option_push | Some("xy") → `let mut w: String` → push "z" → len 3 | **3** |
  | P8_holder_field | `Holder { o: Option<String> }` Some("hello") → 5 | **5** |
  | P9_result_push | Ok("abc") → `let mut w` → push "de" → len 5 | **5** |
  | P10_holder_none | Holder(Option::None) → 9 | **9** |
- **可用**：`Option<String>` 与 `Result<String, i64>` 的构造/match；match 分支体为简单表达式（`string_len(s) as i64`、`string_eq(...)`、变量）；`let mut w: String = match o { Some(s) => s, None => string_from("") }` 后 `string_push_str(w, ...)`；struct 字段 `o: Option<String>` 的 match（移动字段）。
- **限制/类型记录（探针实测；未入 9 形）**：**`impl` `&self` 方法返回 `Option<String>` 字段（`return self.o`）→ E-MOVE-OUT-OF-REF**（引用解引用不能移出 owned 值；需 `&T`/Copy 读）；**`match` 分支体不能是 `if` 表达式**（`Some(s) => if ...` → E-PARSE-EXPR；改用 `let ok: bool = match ...` 再 `if`）；`string_push_str` 首参须 `let mut`（否则 E-TYPE-MISMATCH）；`Vec<Option<String>>` for-in → **E-UNSUPPORTED**（非 Copy 元素）。
- **矩阵**：JSON `summary.r166` + MD `批 95`；**行数 129 不变**；**`miscompile_probes` 110→111/111**（新测试通过）；tests 2036→**2037**；evidence OK（**131/2041/6/2035/2037**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 22:23:33–22:25:36`（Asia/Shanghai）。**本轮无新 CI 结果**。
- **已确认**：**B16 6/6 success（R1–R6）**；**B17 success 1 轮（R1 `b6ad95f6`）**；**B15 success 33 轮**；failure 保留 B15-R25/R26/R27 att1（Windows QEMU choco；非代码）、历史 R10–R14、R35 主 `1336f02f`。
- **仍 in_progress**：**B17-R3 `b5e744fa`**（run 52310594206；21:02? local 14:02Z 起 ~23min）、**B17-R5 `1997e1fa`**（run 52314405268；22:23 本地起）；**B17-R6 提交后 queued**；另历史 run R27 `cd032b6d`、R29 `207cfcb8`；R1/R6/R10/R22/R36/R39/R40 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **B17-R4 `7ba9dc54` 无独立 run**（push-head 为 `[skip ci]` 的 D427 `52b62b09`）→ 其测试改动随 R5 `1997e1fa` run 覆盖；**D427/D428 docs-only `[skip ci]`** 无 run。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 clean 0/40、B16 0/6、B17 0/6；不称 clean。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10；B18 接棒简报 `b18-handoff-brief-2026-12-29.md`；自动交接检查 00:00 起每 30 分钟（D428）。

## 3. 未做 / 边界
- GL-04c M1：**§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准**；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 95 边界：`Option<String>`/`Result<String,i64>`；`Option<Option<String>>`、`Result<Vec<String>,i64>` 未测；未新增语言特性。
- 全量门未跑 → **B17 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b17_r6_option_result_string_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b17r6/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r166/批95）、B17 台账、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B17-R7+）**：回填 CI（B17-R3/R5/R6）；**锁窗口全量门**；GL-11j 批 96+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。**B17 40/40 后停手交 Lead（D423）**。
