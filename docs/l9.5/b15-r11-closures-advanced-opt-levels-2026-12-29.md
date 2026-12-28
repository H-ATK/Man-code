# B15-R11（B15 第十一轮；GAP-25 / GL-11j 批 58）——**闭包进阶 4 O 级**（9 形状：两捕获、两参数、闭包调用闭包、可变捕获、无参闭包、条件闭包、String 捕获、struct 捕获、循环中调用闭包；**记录：`move |…|` 闭包不支持**）；`miscompile_probes` 74/74；tests **2000**；B15 11/40——2026-12-29

> **状态（B15-R11，2026-12-29 19:4x 起）**：**B15 第十一轮**（B14 40/40 收口后 D413 连续制接批；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；非竞争/单线程/x86_64 切片 SL/OC 全条已落；OC-5 探测 R1；QEMU 单核 4 O R7；asm R8；审计 R6；中期盘点 R10）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 58：闭包进阶 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b15r11/`**（9 `.man` + README）；新测试 `miscompile_probes::b15_r11_closures_advanced_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | C1_two_captures | a=3,b=4: f(5)=5+3+4 | **12** |
  | C2_two_params | a=3: f(2,3)=2*3+3 | **9** |
  | C3_closure_calls_closure | g(x)=x+1; f(x)=g(x)*2 → f(3)=8 | **8** |
  | C4_mut_capture | n 可变捕获：inc()=1、inc()=2 → 1+2 | **3** |
  | C5_no_params | `\|\| -> i64 { 7 }` 两次 → 14 | **14** |
  | C6_cond_closure | f(-3) → 3（abs） | **3** |
  | C7_string_capture | s="abc" 捕获（string_len=3）+2 | **5** |
  | C8_struct_capture | p=P(10) → p.x+5 | **15** |
  | C10_closure_in_loop | k=2 闭包循环 i=0..3 求和 → 0+2+4+6 | **12** |
- **记录（不支持）**：**`move |x: i64| -> i64 { … }` 闭包** → E-PARSE-EXPR（move 闭包语法不支持）；闭包作为参数/结构体字段类型未测（无闭包类型名）；`||` 无参闭包/可变捕获/闭包调用闭包均可用。
- **矩阵**：JSON `summary.r129` + MD `批 58`；**行数 129 不变**；**`miscompile_probes` 73→74/74**（新测试通过）；tests 1999→**2000**；evidence OK（**131/2004/6/1998/2000**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. 未做 / 边界
- GL-04c M1：§9-2 QEMU 单核 4 O ✅（R7）；§9-4 asm ✅（R8）；**仅剩 §9-7 verify + independent + 全量门 + CI 4/4**（全量门未跑锁被占；CI 未全绿）；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 58 边界：`move` 闭包不支持；闭包作为参数/字段未测；未新增语言特性。
- 全量门未跑（`ai-write.lock` 句柄被占）→ **B15 不称 clean（B14 终 clean 0/40；B15 0/11）**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **CI**：**success**：R1–R4、R8、R9、**R15–R26**、**R28**、**R30–R34**、**R35 补 `19b3afc2`**、**R36 `c456ccc2`**、**R38 `9bd2a952`**、**R39 `bc359746`**；**failure 保留**：**R10–R14**（BI 漂移，修复前）、**R35 主 `1336f02f`**（探针缺失；不追溯）；**仍 in_progress**：R27 `cd032b6d`、R29 `207cfcb8`、B15-R2 `a80b29cb`、B15-R3 `19b0e8d7`、B15-R4 `a5f44d70`、B15-R5 `2c1159d0`、B15-R7 `460a9739`、B15-R8 `da1f1e91`、B15-R9 `a0869353`；R37/R40/B15-R1/R6/R10 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b15_r11_closures_advanced_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b15r11/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r129/批58）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B15-R12+）**：回填 CI；**锁窗口全量门**（若锁可用按 D407 核后回收）；GL-11j 批 59+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。
