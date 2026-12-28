# B15-R24（B15 第二十四轮；GAP-25 / GL-11j 批 70）——**闭包返回复合类型 + `else if` 链 4 O 级**（9 形状：闭包捕获数组/Vec/两变量、返回 tuple/struct/bool、bool 参数、`else if` 语句链；**记录：闭包须显式 `-> T` + 块体；`if/else if/else` 分支 `return` 链 → E-MISSING-RETURN；match 元组模式/元组 scrutinee 不支持**）；`miscompile_probes` 86/86；tests 2012；B15 24/40——2026-12-29

> **状态（B15-R24，2026-12-29 20:xx 起）**：**B15 第二十四轮**（B14 40/40 收口后 D413 连续制接批；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；§9-2 QEMU 单核 4 O ✅ R7；§9-4 asm ✅ R8；R6 审计；R10/R22 盘点）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 70：闭包复合类型 + else-if 链 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b15r24/`**（9 `.man` + README）；新测试 `miscompile_probes::b15_r24_closure_elseif_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | G2_closure_array | 闭包捕获 `[1,2,3]` + i → 6+4 | **10** |
  | G3_closure_tuple | 闭包返回 `(x, x+1)` → 5*10+6 | **56** |
  | G4_closure_struct | 闭包返回 `P(6,12)` → 6+12 | **18** |
  | G7_closure_capture_var | base=10：f(1)=11 + g(2)=20 | **31** |
  | G8_closure_bool | `x > 5` 闭包 → true → 1 | **1** |
  | G5b_elseif_stmt | grade(80)=3 → 34 | **34** |
  | G9_closure_2capture | a=3,b=4：3*100+4*10+5 | **89** |
  | G10_closure_vec | 捕获 Vec(len 2) + 5 | **7** |
  | G11_closure_bool_param | `|b: bool| -> i64`：10+20 | **30** |
- **记录**：**闭包必须显式写返回类型 + 块体** `|x: i64| -> i64 { return … }`（省略 `-> T` → E-PARSE-TYPE「闭包必须写返回类型」）；`|| -> i64 { … }` 空参可用。可用：闭包捕获数组/Vec/两标量、返回 tuple/struct/bool、bool 参数；`else if` 语句链（赋值 + 末尾 return）。
- **不支持/限制（记录；未入套件）**：`if/else if/else` 各分支 `return` 写法 → **E-MISSING-RETURN**（改为赋值+末尾 return 可用，G5b/G12）；match 的元组模式 `(1i64, 2i64) =>` / `(x, y) =>` → E-PARSE-TOKEN；`match (a, b)` 元组 scrutinee 同样不支持。
- **矩阵**：JSON `summary.r141` + MD `批 70`；**行数 129 不变**；**`miscompile_probes` 85→86/86**（新测试通过）；tests 2011→**2012**；evidence OK（**131/2016/6/2010/2012**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. 未做 / 边界
- GL-04c M1：§9-2 QEMU 单核 4 O ✅（R7）；§9-4 asm ✅（R8）；**仅剩 §9-7 verify + independent + 全量门 + CI 4/4**（全量门未跑锁被占；CI 未全绿）；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 70 边界：tuple-pattern match 不支持；闭包返回类型必写；未新增语言特性。
- 全量门未跑（`ai-write.lock` 句柄被占）→ **B15 不称 clean（B14 终 clean 0/40；B15 0/24）**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **success**：R1–R4、R8、R9、**R15–R26**、**R28**、**R30–R34**、**R35 补 `19b3afc2`**、**R36 `c456ccc2`**、**R38 `9bd2a952`**、**R39 `bc359746`**、**B15-R2 `a80b29cb`**、**B15-R3 `19b0e8d7`**、**B15-R4 `a5f44d70`**、**B15-R5 `2c1159d0`**、**B15-R7 `460a9739`**、**B15-R8 `da1f1e91`**、**B15-R9 `a0869353`**、**B15-R11 `efd3546e`**、**B15-R12 `f903e633`**、**B15-R13 `abfec8cb`**、**B15-R14 `431efae0`**、**B15-R15 `d400ef64`**、**B15-R16 `3895aa95`**；**failure 保留**：**R10–R14**（BI 漂移，修复前）、**R35 主 `1336f02f`**（探针缺失；不追溯）；**仍 in_progress**：R27 `cd032b6d`、R29 `207cfcb8`、B15-R17 `9132215c`、R18 `5cd23bef`、R19 `2168326e`、R20 `d05d3c55`、R21 `db5084da`、**B15-R23 `4dbf1bf2`**；R37/R40/B15-R1/R6/R10/R22 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b15_r24_closure_elseif_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b15r24/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r141/批70）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B15-R25+）**：回填 CI；**锁窗口全量门**（若锁可用按 D407 核后回收）；GL-11j 批 71+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。
