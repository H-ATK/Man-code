# B17-R12（B17 第十二轮；GAP-25 / GL-11j 批 101）——**布尔/循环中止条件状态机 4 O 级**（9 形状：`while … && !done`、`while … || flag`、`while !done`、复杂 bool 表达式、`continue`、偶数累加、嵌套 while + `found`/`hit` 标志、`while i != 7`、`&&`/`||` 混合）；`miscompile_probes` 117/117；tests 2043；**CI 回填：B17-R3 `b5e744fa` → success（~44min）**；B17 12/40——2026-12-29

> **状态（B17-R12，2026-12-29）**：**B17 第十二轮**（用户 21:45/21:51 新开 40 轮；goal `goal-eba768f9…` active）；**D423/D428：B17 40/40 收口后主线停手、不自动开 B18（Lead 派新 AI 接 B18；自动交接检查 00:00 起每 30 分钟）**；**B16 6/40（暂停时；CI 6/6 success）**；**B15 40/40 收口（clean 0/40）**；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。
> **⚠ 未决（待 Lead；见 B17-R9/P-462）**：`v[s.n]`/`v[tt.0]` 裸字段作 Vec 下标 → clang invalid IR（缺陷候选；未新开 IR/P0、未修复）；本轮未触碰相关路径。

## 1. 本轮增量（GAP-25/GL-11j 批 101：布尔/循环中止条件状态机 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b17r12/`**（9 `.man` + README）；新测试 `miscompile_probes::b17_r12_loop_flag_boolean_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | L1_while_and | `while i<5 && !done` | **5** |
  | L2_while_or | `while i<5 \|\| flag`；i==3 置 flag=false | **5** |
  | L3_flag_break | `while !done`；i==4 置 done | **4** |
  | L4_bool_expr | `(a>0)&&(b>0)&&(a+b==5) \|\| c` | **1** |
  | L5_continue | while 0..5；i==2/4 continue；余数求和 | **15** |
  | L6_even_sum | while i<10；i%2==0 累加 | **20** |
  | L7_nested_flag_break | 嵌套 while；i*j==6 → found/hit=23；break 两层 | **23** |
  | L8_not_equal | `while i != 7`；`if i != 3` 计数 | **6** |
  | L9_and_or_mix | `x>0 && (y>0 \|\| x==5)` | **1** |
- **可用**：`while` 条件含 `&&`/`||`/`!`/`!=`/`==`；`while !done` 布尔标志；循环内修改 `bool` 标志（**须 `let mut flag: bool`**，否则 E-ASSIGN-IMMUTABLE）；`break`/`continue`；嵌套 while 用 `found`/`hit` 标志跳出两层（`break` 内层后 `if found { break }`）；复杂布尔表达式优先级 `&&` > `||`。
- **矩阵**：JSON `summary.r172` + MD `批 101`；**行数 129 不变**；**`miscompile_probes` 116→117/117**（新测试通过）；tests 2042→**2043**；evidence OK（**131/2047/6/2041/2043**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 22:44:35–22:46:26`（Asia/Shanghai）。
- **🎉 新确认 success：B17-R3 `b5e744fa` → success**（run 52310594206；~44min；Windows 23min LLVM/QEMU + 10min Tests + 4min Conformance + Manual QEMU 等；Linux 3 job 快）→ **B17 success 2 轮（R1、R3）**。
- **已确认**：**B16 6/6 success（R1–R6）**；**B15 success 33 轮**；failure 保留 B15-R25/R26/R27 att1（Windows QEMU choco；非代码）、历史 R10–R14、R35 主 `1336f02f`。
- **in_progress**：**B17-R5 `1997e1fa`**（52314405268；22:23 起 ~23min）、**B17-R6 `e4b3b2bb`**（52315010638；22:26 起）、**B17-R7 `2e5f5107`**（52315570561；22:29 起）、**B17-R8 `337d461b`**（52316184075；22:33 起）、**B17-R9 `ea1967db`**（52317008534；22:37 起）、**B17-R10 `403aecc5`**（52317532798；22:40 起）、**B17-R11 `6b83718e`**（52318160968；22:44 起）；**B17-R12 提交后 queued**；另历史 run R27 `cd032b6d`、R29 `207cfcb8`；R1/R6/R10/R22/R36/R39/R40 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **B17-R4 `7ba9dc54` 无独立 run**（push-head 为 `[skip ci]` 的 D427 `52b62b09`）→ 其测试改动随 R5 `1997e1fa` run 覆盖；**D427/D428 docs-only `[skip ci]`** 无 run。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 clean 0/40、B16 0/6、B17 0/12；不称 clean。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10；B18 接棒简报 `b18-handoff-brief-2026-12-29.md`；自动交接检查 00:00 起每 30 分钟（D428）。

## 3. 未做 / 边界
- GL-04c M1：**§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准**；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 101 边界：bool 标志/while 条件组合；`&&`/`||` 短路副作用未测（无副作用函数）；未新增语言特性。
- 全量门未跑 → **B17 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b17_r12_loop_flag_boolean_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b17r12/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r172/批101）、B17 台账、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B17-R13+）**：**等 Lead 对 P-462 缺陷候选定级/归族**；回填 CI（B17-R5–R12）；**锁窗口全量门**；GL-11j 批 102+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。**B17 40/40 后停手交 Lead（D423）**。
