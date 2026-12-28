# B15-R21（B15 第二十一轮；GAP-25 / GL-11j 批 68）——**`const fn` + `static` 初始化 4 O 级**（9 形状：运行时 const fn `add`/`sq`/`add(sq,sq)`/`mk`；`static` 经 const fn 初始化 `*N`/`*S`/`*SQ`/`*Q`/`*U`；runtime `mk` + `*S`）；`miscompile_probes` 84/84；tests 2010；B15 21/40——2026-12-29

> **状态（B15-R21，2026-12-29 19:5x 起）**：**B15 第二十一轮**（B14 40/40 收口后 D413 连续制接批；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；非竞争/单线程/x86_64 切片 SL/OC 全条已落；OC-5 探测 R1；QEMU 单核 4 O R7；asm R8；审计 R6；中期盘点 R10）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 68：`const fn` + `static` 初始化 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b15r21/`**（9 `.man` + README）；新测试 `miscompile_probes::b15_r21_const_fn_static_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | K1_runtime_add | add(2,3) | **5** |
  | K5_runtime_sq | sq(6)+add(1,2) = 36+3 | **39** |
  | K15_runtime_add_sq | add(sq(3),sq(4)) = 9+16 | **25** |
  | K0_plain_static | `*N`（N=7） | **7** |
  | K2e_static_add | `*S`（S=add(10,20)） | **30** |
  | K3e_static_sq | `*SQ`（sq(7)） | **49** |
  | K4e_static_struct | `*Q`（Q=mk(7,9)）→ 7+9 | **16** |
  | K13_static_sum3 | `*U`（sum3(1,2,3)） | **6** |
  | K6f_runtime_mk | mk(3,4).x*.y + *S = 12+30 | **42** |
- **记录**：`const fn` 可用于运行时调用与 `static` 初始化（无载荷/struct 返回）；读取 `static` 用 `*NAME`。
- **不支持/限制（记录；未入套件）**：**static 初始化器不能读取另一 static**（`static T: i64 = add(S, SQ)` → E-TYPE-MISMATCH：static 引用类型是 `*const i64`）；`let r: &i64 = &N` → `&*const i64`（E-TYPE-MISMATCH）；`unsafe { *S }` 作为表达式 → E-PARSE-EXPR（unsafe 块非表达式位置）；`if` 表达式不支持（R19）。
- **矩阵**：JSON `summary.r139` + MD `批 68`；**行数 129 不变**；**`miscompile_probes` 83→84/84**（新测试通过）；tests 2009→**2010**；evidence OK（**131/2014/6/2008/2010**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. 未做 / 边界
- GL-04c M1：§9-2 QEMU 单核 4 O ✅（R7）；§9-4 asm ✅（R8）；**仅剩 §9-7 verify + independent + 全量门 + CI 4/4**（全量门未跑锁被占；CI 未全绿）；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 68 边界：static-init 互引/`&static`/unsafe 表达式不做；未新增语言特性。
- 全量门未跑（`ai-write.lock` 句柄被占）→ **B15 不称 clean（B14 终 clean 0/40；B15 0/21）**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **新确认 success：B15-R13 `abfec8cb`**；**success**：R1–R4、R8、R9、**R15–R26**、**R28**、**R30–R34**、**R35 补 `19b3afc2`**、**R36 `c456ccc2`**、**R38 `9bd2a952`**、**R39 `bc359746`**、**B15-R2 `a80b29cb`**、**B15-R3 `19b0e8d7`**、**B15-R4 `a5f44d70`**、**B15-R5 `2c1159d0`**、**B15-R7 `460a9739`**、**B15-R8 `da1f1e91`**、**B15-R9 `a0869353`**、**B15-R11 `efd3546e`**、**B15-R13 `abfec8cb`**；**failure 保留**：**R10–R14**（BI 漂移，修复前）、**R35 主 `1336f02f`**（探针缺失；不追溯）；**仍 in_progress**：R27 `cd032b6d`、R29 `207cfcb8`、B15-R12 `f903e633`、B15-R14 `431efae0`、B15-R15 `d400ef64`、B15-R16 `3895aa95`、B15-R17 `9132215c`、B15-R18 `5cd23bef`、B15-R19 `2168326e`、**B15-R20 `d05d3c55`**；R37/R40/B15-R1/R6/R10 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b15_r21_const_fn_static_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b15r21/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r139/批68）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B15-R22+）**：回填 CI；**锁窗口全量门**（若锁可用按 D407 核后回收）；GL-11j 批 69+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。
