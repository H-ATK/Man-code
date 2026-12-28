# B17-R11（B17 第十一轮；GAP-25 / GL-11j 批 100）——**Vec 变更组合 4 O 级**（9 形状：`vec_insert`、`vec_remove`、`vec_binary_search` 命中/未命中、`vec_position`、`vec_reverse`、`vec_truncate`、`vec_drain`、`vec_extend(a, &b)`）；`miscompile_probes` 116/116；tests 2042；B17 11/40——2026-12-29

> **状态（B17-R11，2026-12-29）**：**B17 第十一轮**（用户 21:45/21:51 新开 40 轮；goal `goal-eba768f9…` active）；**D423/D428：B17 40/40 收口后主线停手、不自动开 B18（Lead 派新 AI 接 B18；自动交接检查 00:00 起每 30 分钟）**；**B16 6/40（暂停时；CI 6/6 success）**；**B15 40/40 收口（clean 0/40）**；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。
> **⚠ 未决（待 Lead；见 B17-R9/P-462）**：`v[s.n]`/`v[tt.0]` 裸字段作 Vec 下标 → clang invalid IR（缺陷候选；未新开 IR/P0、未修复）；本轮未触碰相关路径。

## 1. 本轮增量（GAP-25/GL-11j 批 100：Vec 变更组合 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b17r11/`**（9 `.man` + README）；新测试 `miscompile_probes::b17_r11_vec_mutation_combos_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | W1_insert | [10,20,30]；insert(1,99)；get(1)+len | **103** |
  | W2_remove | 删 index0 → x=10；len 2；10+200 | **210** |
  | W3_binsearch | [1,3,5]；search 5 → 2；+10 | **12** |
  | W4_binsearch_missing | search 4 → -1 → return 1 | **1** |
  | W5_position | [3,1,4]；position(4) → 2；2*10+1 | **21** |
  | W6_reverse | [1,2,3,4] → reverse → get(0)=4；+10 | **14** |
  | W7_truncate | truncate(2) → len 2；+10 | **12** |
  | W8_drain | drain(0,2) → len 1；1*10+get(0)=10+3 | **13** |
  | W9a_extend_amp | a=[1,2]；b=[3,4]；`vec_extend(a, &b)` → len 4*10+get(3)=40+4 | **44** |
- **返回值/类型记录**：`vec_position(v, x)` 与 `vec_binary_search(v, x)` 返回 **i64**（找到=下标；未找到=**-1**）；`vec_remove(v, usize)` 返回被删 **i64**；`vec_drain(v, start, end)` 返回 **unit**（bare 调用即可；其返回值不能 `@{...}` 格式化 → E-FORMAT-TYPE）；`vec_insert(v, usize, i64)`；`vec_truncate(v, usize)`；`vec_reverse(v)`。
- **`vec_extend`**：`Vec<i64>` 需源切片：`vec_extend(a, &b)`（b: Vec<i64>）或 `vec_extend(a, &[3i64,4i64])` → 可用（44）；直接 `vec_extend(a, b)` → **E-TYPE-MISMATCH**（源切片需 `&[i64]`，却得到 `Vec<i64>`）。**对照 B6 旧探针 `vec_extend(v1, v2)` 用 `Vec<P>`（struct 元素）直接传可用**——元素类型差异（i64 需切片，struct 直传）；记录不判 bug。
- **矩阵**：JSON `summary.r171` + MD `批 100`；**行数 129 不变**；**`miscompile_probes` 115→116/116**（新测试通过）；tests 2041→**2042**；evidence OK（**131/2046/6/2040/2042**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 22:40:55–22:43:22`（Asia/Shanghai）。**本轮无新完成结果**。
- **已确认**：**B16 6/6 success（R1–R6）**；**B17 success 1 轮（R1 `b6ad95f6`）**；**B15 success 33 轮**；failure 保留 B15-R25/R26/R27 att1（Windows QEMU choco；非代码）、历史 R10–R14、R35 主 `1336f02f`。
- **in_progress（逐步核查；慢 runner 非挂起）**：**B17-R3 `b5e744fa`**（52310594206；~41min；Linux 3 job success；Windows **Tests 已过** → Conformance report → 其后 Docs/Manual QEMU/Smoke 步骤）；**B17-R5 `1997e1fa`**（52314405268；Tests）；**B17-R6 `e4b3b2bb`**（52315010638；Tests）；**B17-R7 `2e5f5107`**（52315570561；LLVM/QEMU）；**B17-R8 `337d461b`**（52316184075；LLVM/QEMU）；**B17-R9 `ea1967db`**（52317008534）；**B17-R10 `403aecc5`**（52317532798）；**B17-R11 提交后 queued**；另历史 run R27 `cd032b6d`、R29 `207cfcb8`；R1/R6/R10/R22/R36/R39/R40 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **B17-R4 `7ba9dc54` 无独立 run**（push-head 为 `[skip ci]` 的 D427 `52b62b09`）→ 其测试改动随 R5 `1997e1fa` run 覆盖；**D427/D428 docs-only `[skip ci]`** 无 run。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 clean 0/40、B16 0/6、B17 0/11；不称 clean。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10；B18 接棒简报 `b18-handoff-brief-2026-12-29.md`；自动交接检查 00:00 起每 30 分钟（D428）。

## 3. 未做 / 边界
- GL-04c M1：**§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准**；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 100 边界：`Vec<i64>` 变更 API 组合；`Vec<String>`/`Vec<(i64,i64)>` 的 insert/remove 等未测；未新增语言特性。
- 全量门未跑 → **B17 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b17_r11_vec_mutation_combos_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b17r11/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r171/批100）、B17 台账、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B17-R12+）**：**等 Lead 对 P-462 缺陷候选定级/归族**；回填 CI（B17-R3/R5–R11）；**锁窗口全量门**；GL-11j 批 101+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。**B17 40/40 后停手交 Lead（D423）**。
