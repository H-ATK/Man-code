# B17-R27（B17 第二十七轮；GAP-25 / GL-11j 批 116）——**嵌套循环 + 二维数组/矩阵 4 O 级**（9 形状：双 Vec 嵌套 for-in、嵌套范围、`[[i64;2];2]` 索引、2×2 矩阵乘、三重 while、嵌套 for+break、Vec 点积、内层上界依赖外层、嵌套 for 解构）；`miscompile_probes` 132/132；tests 2058；B17 27/40——2026-12-29

> **状态（B17-R27，2026-12-29）**：**B17 第二十七轮**（用户 21:45/21:51 新开 40 轮；goal `goal-eba768f9…` active）；**D423/D428：B17 40/40 收口后主线停手、不自动开 B18（Lead 派新 AI 接 B18；自动交接检查 00:00 起每 30 分钟）**；**B16 6/40（暂停时；CI 6/6 success）**；**B15 40/40 收口（clean 0/40）**；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。
> **⚠ 未决（待 Lead；见 B17-R9/P-462）**：`v[s.n]`/`v[tt.0]` 裸字段作 Vec 下标 → clang invalid IR（缺陷候选；未新开 IR/P0、未修复）；本轮未触碰相关路径。

## 1. 本轮增量（GAP-25/GL-11j 批 116：嵌套循环 + 二维数组/矩阵 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b17r27/`**（9 `.man` + README）；新测试 `miscompile_probes::b17_r27_nested_loops_matrix_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | N1_nested_for_vec | 双 Vec for-in 嵌套交叉积（1,2)×(3,4) | **21** |
  | N2_nested_range | `for i in 0..2 { for j in 0..2 }` i*10+j | **22** |
  | N3_matrix_index | `[[i64;2];2]` `m[1][0]` | **3** |
  | N4_matrix_mul | 2×2 矩阵乘 c00=19,c01=22 → 1922 低 8 位 | **130** |
  | N5_triple | 三重 while 计数 2×3×2 | **12** |
  | N6_nested_break | 嵌套 for；`j==i` 时内层 break；总内层迭代 | **3** |
  | N7_dot | Vec 点积 1*4+2*5+3*6 | **32** |
  | N8_nested_cond | 内层 `while j < i` 计数 0+1+2+3 | **6** |
  | N9_nested_tuple | 嵌套 for 解构 `for (k,x) in Vec<(i64,i64)>` → 1*2+3*4 | **14** |
- **可用**：双 Vec 嵌套 `for-in`（各自独立遍历）；嵌套范围 `for i in 0..2`；**二维数组 `[[i64; 2]; 2]`**（索引 `m[1][0]`、矩阵乘循环）；三重 while；嵌套 for + 内层 `break`；Vec 点积（`while i < vec_len` + `vec_get`）；内层上界依赖外层循环变量；嵌套 for 解构元组（`for (k,x) in ...`）。
- **注意**：**exit code=返回值低 8 位**（N4 1922 → 130）；嵌套范围 `for i in 0..2` 的变量是 usize（`i as i64` 用于算术）。
- **矩阵**：JSON `summary.r187` + MD `批 116`；**行数 129 不变**；**`miscompile_probes` 131→132/132**（新测试通过）；tests 2057→**2058**；evidence OK（**131/2062/6/2056/2058**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 23:34:21–23:36:05`（Asia/Shanghai）。**本轮无新完成结果**。
- **已确认**：**B17 success 14 轮（R1、R3、R5、R6、R7、R8、R9、R10、R11-att2、R12-att2、R13、R14、R15、R16）**；**B16 6/6 success（R1–R6）**；**B15 success 33 轮**；failure 保留 B15-R25/R26/R27 att1（QEMU choco）、历史 R10–R14、R35 主 `1336f02f`。
- **in_progress**：**B17-R17 `f8984819`**（52321794196；22:57 起 ~39min）、**B17-R18 `c5c1e2d8`**（52322346513）、**B17-R19 `d1602875`**（52323101149）、**B17-R20 `cbfaa564`**（52323677104）、**B17-R21 `d6a08211`**（52324377129）、**B17-R22 `da05e6cc`**（52324908979）、**B17-R23 `d5ec377d`**（52325476313）、**B17-R24 `682a6e10`**（52326074866）、**B17-R25 `edfb58e3`**（52326657846）、**B17-R26 `514b6639`**（52327167362）；**B17-R27 提交后 queued**；另历史 run R27 `cd032b6d`、R29 `207cfcb8`；R1/R6/R10/R22/R36/R39/R40 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **B17-R4 `7ba9dc54` 无独立 run**（push-head 为 `[skip ci]` 的 D427 `52b62b09`）→ 其测试改动随 R5 `1997e1fa` run 覆盖；**D427/D428 docs-only `[skip ci]`** 无 run。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 clean 0/40、B16 0/6、B17 0/27；不称 clean。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10；B18 接棒简报 `b18-handoff-brief-2026-12-29.md`；自动交接检查 00:00 起每 30 分钟（D428）。

## 3. 未做 / 边界
- GL-04c M1：**§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准**；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 116 边界：嵌套循环 + 二维数组/矩阵；3D+ 数组未测；未新增语言特性。
- 全量门未跑 → **B17 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b17_r27_nested_loops_matrix_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b17r27/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r187/批116）、B17 台账、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B17-R28+）**：**等 Lead 对 P-462 缺陷候选定级/归族**；回填 CI（R17–R27）；**锁窗口全量门**；GL-11j 批 117+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。**B17 40/40 后停手交 Lead（D423）**。
