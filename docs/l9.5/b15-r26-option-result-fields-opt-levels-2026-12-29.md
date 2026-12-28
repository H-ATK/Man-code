# B15-R26（B15 第二十六轮；GAP-25 / GL-11j 批 72）——**Option/Result 作为字段/数组/`Vec` 元素 4 O 级**（9 形状：`W{v:Option}` 方法、`R{r:Result}` 方法、`[Option<i64>;3]` for、`Vec<Option<i64>>` for、Option 字段循环赋值、`Vec<Result<i64,i64>>` for、Option 传参、返回 Option 的 fn、`Vec<W>` for 调方法）；`miscompile_probes` 88/88；tests 2014；B15 26/40——2026-12-29

> **状态（B15-R26，2026-12-29 20:xx 起）**：**B15 第二十六轮**（B14 40/40 收口后 D413 连续制接批；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；§9-2 QEMU 单核 4 O ✅ R7；§9-4 asm ✅ R8；R6 审计；R10/R22 盘点）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 72：Option/Result 容器/字段 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b15r26/`**（9 `.man` + README）；新测试 `miscompile_probes::b15_r26_option_result_fields_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | P1_option_struct | W(Some(7)).get()+W(None).get() | **7** |
  | P2_result_struct | R(Ok(5)).val()+R(Err(2)).val()+10 → 5-2+10 | **13** |
  | P3_array_option | [Some(1),None,Some(4)] sum +10 | **15** |
  | P4_vec_option | Vec<Option> for match sum 2+6 | **8** |
  | P5_option_field_set | w.v 循环改 3 次 → 3 | **3** |
  | P6_vec_result | Ok3+Err1+Ok4 sum=6 +10 | **16** |
  | P7_option_arg | unwrap_or(Some(9))+unwrap_or(None,2) | **11** |
  | P8_option_return_fn | maybe(5)=10 + maybe(1)=None→7 | **17** |
  | P9_vec_w | Vec<W> for w.get() 4 + 10 | **14** |
- **可用**：`Option<i64>`/`Result<i64,i64>` 作 struct 字段 + `&self` 方法 `match self.v`（Copy）；`[Option<i64>;3]`/`Vec<Option<i64>>`/`Vec<Result<…>>` for 按值 match；Option 字段循环赋值；Option 传参/返回；`Vec<W>` 元素调方法；`Option<W>` match（P10 额外 6；`[R;2]` P11 额外 16，未入 9 形）。
- **记录**：match 必须用 **`Option::Some`/`Option::None`**、**`Result::Ok`/`Result::Err`** 限定（直接 `Some`/`Ok` → E-VARIANT-UNKNOWN；见 R23）。
- **矩阵**：JSON `summary.r143` + MD `批 72`；**行数 129 不变**；**`miscompile_probes` 87→88/88**（新测试通过）；tests 2013→**2014**；evidence OK（**131/2018/6/2012/2014**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. 未做 / 边界
- GL-04c M1：§9-2 QEMU 单核 4 O ✅（R7）；§9-4 asm ✅（R8）；**仅剩 §9-7 verify + independent + 全量门 + CI 4/4**（全量门未跑锁被占；CI 未全绿）；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 72 边界：Option/Result match 需限定变体；未新增语言特性。
- 全量门未跑（`ai-write.lock` 句柄被占）→ **B15 不称 clean（B14 终 clean 0/40；B15 0/26）**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **新确认 success：B15-R19 `2168326e`**；**success**：R1–R4、R8、R9、**R15–R26**、**R28**、**R30–R34**、**R35 补 `19b3afc2`**、**R36 `c456ccc2`**、**R38 `9bd2a952`**、**R39 `bc359746`**、**B15-R2–R5/R7–R9/R11–R19**；**failure 保留**：**R10–R14**（BI 漂移，修复前）、**R35 主 `1336f02f`**（探针缺失；不追溯）；**仍 in_progress**：R27 `cd032b6d`、R29 `207cfcb8`、B15-R20 `d05d3c55`、R21 `db5084da`、R23 `4dbf1bf2`、R24 `fa0605b9`、**B15-R25 `1b384509`**；R37/R40/B15-R1/R6/R10/R22 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b15_r26_option_result_fields_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b15r26/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r143/批72）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B15-R27+）**：回填 CI；**锁窗口全量门**（若锁可用按 D407 核后回收）；GL-11j 批 73+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。
