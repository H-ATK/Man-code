# B15-R27（B15 第二十七轮；GAP-25 / GL-11j 批 73）——**`&mut self` 方法 4 O 级**（9 形状：Counter `inc`/`add`/`reset`/循环 `add`/`inc_and_get` 返回、`Bag` Vec 字段 `put`、`[Counter;2]` 元素调用、`&mut Counter` 参数内调方法、`Buf` String 字段 `push`；**记录：match 分支体不能是块 `{...}`、arm 不能是 `return` → E-PARSE-EXPR；`s = match n {...}` 可用**）；`miscompile_probes` 89/89；tests 2015；B15 27/40——2026-12-29

> **状态（B15-R27，2026-12-29 20:xx 起）**：**B15 第二十七轮**（B14 40/40 收口后 D413 连续制接批；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；§9-2 QEMU 单核 4 O ✅ R7；§9-4 asm ✅ R8；R6 审计；R10/R22 盘点）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 73：`&mut self` 方法 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b15r27/`**（9 `.man` + README）；新测试 `miscompile_probes::b15_r27_mut_self_methods_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | M1_inc_twice | Counter(0).inc ×2 | **2** |
  | M2_add | Counter(10).add(5).add(7) | **22** |
  | M3_reset | inc→reset→add(3) | **3** |
  | M4_loop_mut | 循环 add(0..4) 和 | **10** |
  | M5_bag_put | `&mut self` 内 vec_push ×3 → 3*10+1 | **31** |
  | M6_array_counters | `[Counter;2]` 元素 `&mut self` → 2*10+5 | **25** |
  | M7_param_mut | `bump(&mut c)`: inc+add(2) | **3** |
  | M8_mutself_return | inc_and_get 两次：5*10+6 | **56** |
  | M10_buf_mutself | `Buf{s:String}` `&mut self` push "cd","e" → 5 | **5** |
- **`&mut self` 方法可用**：字段赋值、带参、`&self` 读取、`reset`、`&mut self` 返回 i64、Vec 字段 `vec_push`、数组元素调用、`&mut Counter` 参数内调方法、String 字段 `string_push_str`；嵌套 struct `&mut self`（Outer→inner.inc）额外验证（M11=35，未入 9 形）。
- **不支持/限制（记录；未入套件）**：**match 分支体不能是块 `{ ... }`**（`0i64 => { ... }` → E-PARSE-EXPR）；**arm 不能是 `return`**（`=> return 10i64` → E-PARSE-EXPR）；match arm 须为**单表达式**；`s = match n { ... }` 可用（M15=20）；因此 enum `&mut self` 状态改写（需块 arm）未测通（M9；`=> {` 处 E-PARSE-EXPR）。
- **矩阵**：JSON `summary.r144` + MD `批 73`；**行数 129 不变**；**`miscompile_probes` 88→89/89**（新测试通过）；tests 2014→**2015**；evidence OK（**131/2019/6/2013/2015**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. 未做 / 边界
- GL-04c M1：§9-2 QEMU 单核 4 O ✅（R7）；§9-4 asm ✅（R8）；**仅剩 §9-7 verify + independent + 全量门 + CI 4/4**（全量门未跑锁被占；CI 未全绿）；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 73 边界：match arm 仅单表达式（无块/return）；enum `&mut self` 改写未测通；未新增语言特性。
- 全量门未跑（`ai-write.lock` 句柄被占）→ **B15 不称 clean（B14 终 clean 0/40；B15 0/27）**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **success**：R1–R4、R8、R9、**R15–R26**、**R28**、**R30–R34**、**R35 补 `19b3afc2`**、**R36 `c456ccc2`**、**R38 `9bd2a952`**、**R39 `bc359746`**、**B15-R2–R5/R7–R9/R11–R19**；**failure 保留**：**R10–R14**（BI 漂移，修复前）、**R35 主 `1336f02f`**（探针缺失；不追溯）；**仍 in_progress**：R27 `cd032b6d`、R29 `207cfcb8`、B15-R20 `d05d3c55`、R21 `db5084da`、R23 `4dbf1bf2`、R24 `fa0605b9`、R25 `1b384509`、**B15-R26 `31711dcc`**；R37/R40/B15-R1/R6/R10/R22 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b15_r27_mut_self_methods_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b15r27/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r144/批73）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B15-R28+）**：回填 CI；**锁窗口全量门**（若锁可用按 D407 核后回收）；GL-11j 批 74+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。
