# B17-R9（B17 第九轮；GAP-25 / GL-11j 批 98）——**struct 持 usize/bool/char/f64 字段 + 方法 4 O 级**；**⚠ 缺陷候选：Vec 下标用裸字段表达式 `v[s.n]` / `v[tt.0]` → invalid LLVM IR（clang 失败；待 Lead 定级/归族）**；`miscompile_probes` 114/114；tests 2040；B17 9/40——2026-12-29

> **状态（B17-R9，2026-12-29）**：**B17 第九轮**（用户 21:45/21:51 新开 40 轮；goal `goal-eba768f9…` active）；**D423/D428：B17 40/40 收口后主线停手、不自动开 B18（Lead 派新 AI 接 B18；自动交接检查 00:00 起每 30 分钟）**；**B16 6/40（暂停时；CI 6/6 success）**；**B15 40/40 收口（clean 0/40）**；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 0. ⚠ 缺陷候选（**待 Lead 定级/归族；本轮不修复、不新开 IR/P0**）
- **现象**：`Vec<i64>` 下标使用**裸字段访问表达式** → `lanc --check` 通过，但 `--run` 时 clang 报 invalid LLVM IR（编译失败；**非静默错编译、非安全绕过**）：
  - **V1**（`b17r9-defect/V1_simple_struct_index.man`）：`struct S { n: usize }`；`let s = S(1usize)`；`v[s.n]` → `out.ll:47: icmp ult %struct.0 %t5, %t6` → `error: '%t6' defined with type 'i64' but expected '%struct.0 = type { i64 }'`。
  - **V4**（`b17r9-defect/V4_tuple_field_index.man`）：`let tt: (usize, usize) = (1usize, 0usize)`；`v[tt.0]` → `icmp ult { i64, i64 } %t6, %t7` → `error: '%t7' defined with type 'i64' but expected '{ i64, i64 }'`。
  - 解读：索引值 lowering 成**整个 struct / tuple 值**，而非字段值（`icmp ult <struct> <len>, <idx>`）。
- **对照（均正常；排除其他路径）**：`ar[s.n]`（数组字段下标，V2→7）；`v[s.n + 0usize]`（V6→20）；`ar[s.n + 1usize]`（V7→7）；`let k: usize = s.n; v[k]`（V3→20）；`v[m.idx()]`（**方法调用**作下标，U4→30）；直接 `let k: usize = 1usize; v[k]`（V5→20）；`t.xs[t.i]`（数组字段+字段下标，U8→6）。
- **当前动作**：**未新开 IR/P0 族、未关 IR-83、未 WAIVER、未修复**；缺陷归档 `docs/l9.5/p36-rust-diff-probes/b17r9-defect/`（2 `.man` + README）；写入 KNOWN_PITFALLS **P-462**、B17 台账 R9、21 §696、HANDOFF「待 Lead」、AGENTS；**待 Lead 判定：新 IR/P0 族 / IR-83 同族 / 严重级（候选 P0/P1）**；判后主线可下一轮处理（预计修 l-mir/l-hir 下标 lowering 的字段表达式求值）。
- **未入套件**（避免使 `miscompile_probes` 测试失败）；如 Lead 定级为需修，再开专门修轮 + 回归探针（含 V1–V7 对照）。

## 1. 本轮增量（GAP-25/GL-11j 批 98：struct 持 usize/bool/char/f64 字段 + 方法 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b17r9/`**（9 `.man` + README）；新测试 `miscompile_probes::b17_r9_primitive_field_methods_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | U2_bool_field | `m.flag` → if → 1 | **1** |
  | U3_char_field | `m.ch == 'x'` → 1 | **1** |
  | U4_method_idx | `v[m.idx()]`（方法返回 usize 作 Vec 下标） | **30** |
  | U5_f64_field | `f64` 字段 `as i64` → 7 | **7** |
  | U6_pick_method | `pick()`：flag 真→n as i64；假→0；5+0 | **5** |
  | U7_is_x | `is_x()` → 3 | **3** |
  | U8_tab_index | `struct Tab { xs: [i64;3], i: usize }` → `t.xs[t.i]` | **6** |
  | U9_usize_arith | `m.n + 2usize` → as i64 | **5** |
  | V3_let_workaround | `let k: usize = s.n; v[k]`（字段赋给局部后再下标） | **20** |
- **可用**：`struct Meta { n: usize, flag: bool, ch: char, f: f64 }` 字段读；`bool`/`char` 字段比较与 if；`f64` 字段 `as i64`；`usize` 字段算术；`v[m.idx()]`（方法调用返回 usize 作 Vec 下标）；`t.xs[t.i]`（数组字段 + usize 字段下标）；`let k: usize = s.n; v[k]`。
- **矩阵**：JSON `summary.r169` + MD `批 98`；**行数 129 不变**；**`miscompile_probes` 113→114/114**（新测试通过）；tests 2039→**2040**；evidence OK（**131/2044/6/2038/2040**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 22:33:17–22:36:35`（Asia/Shanghai）。**本轮无新 CI 结果**。
- **已确认**：**B16 6/6 success（R1–R6）**；**B17 success 1 轮（R1 `b6ad95f6`）**；**B15 success 33 轮**；failure 保留 B15-R25/R26/R27 att1（Windows QEMU choco；非代码）、历史 R10–R14、R35 主 `1336f02f`。
- **in_progress（逐步检查：非挂起，runner 较慢；正常等待）**：**B17-R3 `b5e744fa`**（52310594206；22:02 起；Linux 3 job success；Windows job 「LLVM/QEMU」step **23min**（早前 11–13min）+ 「Tests」7min 进行中 → 已 ~34min）；**B17-R5 `1997e1fa`**（52314405268；Linux 3 job success；Windows QEMU step）；**B17-R6 `e4b3b2bb`**（52315010638；linux-full + windows in_progress）；**B17-R7 `2e5f5107`**（52315570561；linux-full + windows）；**B17-R8 `337d461b`**（52316184075；4 job in_progress）；**B17-R9 提交后 queued**；另历史 run R27 `cd032b6d`、R29 `207cfcb8`；R1/R6/R10/R22/R36/R39/R40 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **B17-R4 `7ba9dc54` 无独立 run**（push-head 为 `[skip ci]` 的 D427 `52b62b09`）→ 其测试改动随 R5 `1997e1fa` run 覆盖；**D427/D428 docs-only `[skip ci]`** 无 run。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 clean 0/40、B16 0/6、B17 0/9；不称 clean。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10；B18 接棒简报 `b18-handoff-brief-2026-12-29.md`；自动交接检查 00:00 起每 30 分钟（D428）。

## 3. 未做 / 边界
- GL-04c M1：**§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准**；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 98 边界：`Vec`/数组/结构体字段组合；缺陷候选未入套件；未新增语言特性。
- 全量门未跑 → **B17 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**（+缺陷发现归档）；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b17_r9_primitive_field_methods_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b17r9/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-probes/b17r9-defect/`（2 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r169/批98）、B17 台账、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README + 缺陷 2 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B17-R10+）**：**等 Lead 对缺陷候选的定级/归族**；回填 CI（B17-R3/R5/R6/R7/R8/R9）；**锁窗口全量门**；GL-11j 批 99+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。**B17 40/40 后停手交 Lead（D423）**。
