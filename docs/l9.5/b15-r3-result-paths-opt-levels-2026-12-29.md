# B15-R3（B15 第三轮；GAP-25 / GL-11j 批 54）——**`Result` 路径与嵌套组合 4 O 级**（9 形状：Ok/Err match、函数返回 Result 成功/错误路径、`Option<Result<…>>`、`Result<Option<…>, …>`、`Result<Result<…>, …>`、结构体字段 Result、match 后链式计算；嵌套泛型需内层注解）；`miscompile_probes` 70/70；B15 3/40——2026-12-29

> **状态（B15-R3，2026-12-29 10:2x）**：**B15 第三轮**（B14 40/40 收口后 D413 连续制接批；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；非竞争/单线程/x86_64 切片 SL/OC 全条已落；OC-5 探测 R1）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 54：`Result` 路径与嵌套组合 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b15r3/`**（9 `.man` + README）；新测试 `miscompile_probes::b15_r3_result_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | R1_ok | `Result::Ok(3)` → Ok(v) → v | **3** |
  | R2_err | `Result::Err(9)` → Err(e) → e | **9** |
  | R3_fn_ok | `f(4)` → Ok(5) → 5 | **5** |
  | R4_fn_err | `f(-1)` → Err(100) → 100 | **100** |
  | R5_option_result | `Option<Result<i64,i64>>` Some(Ok(7)) → 嵌套 match | **7** |
  | R6_result_option | `Result<Option<i64>, i64>` Ok(Some(6)) → 嵌套 match | **6** |
  | R7_result_result | `Result<Result<i64,i64>, i64>` Ok(Err(8)) → 嵌套 match | **8** |
  | R8_result_struct | `R(Result::Ok(5))` → match h.r | **5** |
  | R9_chain | `f(2)`→Ok(3) → *2 → 6 | **6** |
- **记录**：嵌套泛型需**内层类型注解**——`Option<Result<i64,i64>>` 内 `Result::Ok(7)`、`Result<Option<i64>,i64>` 内 `Option::Some(6)`、`Result<Result<i64,i64>,i64>` 内 `Result::Err(8)` 直接写会 E-INFER-AMBIGUOUS「无法推断 … 的实例：需要类型上下文」；先 `let inner: … = …` 再传入即可（同批 52 嵌套 Option 记录）。**未测**：`Result<String,i64>`/owned 载荷；`?` 传播（语言无）。
- **矩阵**：JSON `summary.r125` + MD `批 54`；**行数 129 不变**；**`miscompile_probes` 69→70/70**（新测试通过）；tests 1993→**1994**；evidence OK（**129/1998/6/1992/1994**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. 未做 / 边界
- GL-04c M1 未落：真竞争/多核/QEMU 实测（不称多核安全）；OC-5 自动测试（仅 R1 探测证据）；SL-2 一般 borrow（P-384）；`E-STATIC-NOT-SYNC` 专门负例；性能数字；CS 单独负例；Option 其它形态。
- 批 54 边界：嵌套 Result/Option 需内层注解（语言既有）；owned 载荷 `Result<String,i64>` 未测；未新增语言特性。
- 全量门未跑（`ai-write.lock` 句柄被占）→ **B15 不称 clean（B14 终 clean 0/40；B15 0/3）**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **CI**：**success**：R1–R4、R8、R9、**R15–R26**、**R28**、**R30–R32**；**failure 保留**：**R10–R14**（BI 漂移，修复前；R15 起 4/4 success）；**仍 in_progress（Windows runner 严重排队）**：R27 `cd032b6d`、R29 `207cfcb8`、R33 `cc310a54`、R34 `a4687450`、R35 `1336f02f`/`19b3afc2`、R36 `c456ccc2`、R38 `9bd2a952`、R39 `bc359746`、**B15-R2 `a80b29cb`**；R37/R40/B15-R1 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**。
- **并行 Lead**：task-173 verify（R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b15_r3_result_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b15r3/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r125/批54）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）。
- **下一步（B15-R4+）**：回填 CI；**多核/QEMU 真竞争实测**（如可行）；**SL-2 一般 borrow**（P-384；待 Lead）；GL-11j 批 55+；锁窗口全量门；交 Lead/task-147 独立 verify；D398 等用户项。
