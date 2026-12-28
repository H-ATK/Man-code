# B17-R21（B17 第二十一轮；GAP-25 / GL-11j 批 110）——**元组解构 `let (a, b)` 4 O 级**（9 形状：带标注解构、交换新名、嵌套带标注、函数返回解构、while 内解构、三元组、嵌套 `(a,(b,c))` 带标注、`_` 通配、无标注+带标注）；**记录：嵌套元组模式需显式类型标注（无标注 → E-TYPE-MISMATCH）；同域重名 → E-RESOLVE-DUPLICATE；块表达式 `let b = { … }` → E-PARSE-EXPR**；`miscompile_probes` 126/126；tests 2052；**CI 回填：B17-R14 `1d02b632` → success（B17 success 9 轮）**；B17 21/40——2026-12-29

> **状态（B17-R21，2026-12-29）**：**B17 第二十一轮**（用户 21:45/21:51 新开 40 轮；goal `goal-eba768f9…` active）；**D423/D428：B17 40/40 收口后主线停手、不自动开 B18（Lead 派新 AI 接 B18；自动交接检查 00:00 起每 30 分钟）**；**B16 6/40（暂停时；CI 6/6 success）**；**B15 40/40 收口（clean 0/40）**；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。
> **⚠ 未决（待 Lead；见 B17-R9/P-462）**：`v[s.n]`/`v[tt.0]` 裸字段作 Vec 下标 → clang invalid IR（缺陷候选；未新开 IR/P0、未修复）；本轮未触碰相关路径。

## 1. 本轮增量（GAP-25/GL-11j 批 110：元组解构 `let (a, b)` 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b17r21/`**（9 `.man` + README）；新测试 `miscompile_probes::b17_r21_tuple_destructure_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | D1_let_tuple | `let (a, b): (i64, i64) = (3, 4)` → a*10+b | **34** |
  | D2_swap_blk | `(a,b)=(1,2)`；`(c,d)=(b,a)` → c*10+d | **21** |
  | D3_nested | `((a,b),c) = ((1,2),3)`（带类型标注） | **123** |
  | D4_fn_ret | `let (a,b) = pair()` → 5*10+6 | **56** |
  | D5_loop | while 内 `let (a,b)=(i,i+1)` i=0..2 求和 | **9** |
  | D6_triple | `let (a,b,c) = triple()`（1,2,3） | **123** |
  | D7_nested_typed | `let (a,(b,c)): (i64,(i64,i64)) = (4,(5,6))` → 15 | **15** |
  | D8_wildcard | `let (a, _) = (7,9)` → 7 | **7** |
  | D9_typed_after | 无标注 `(8,1)` 后带标注 `(a+b, a-b)` → 97 | **97** |
- **可用**：`let (a, b): (i64, i64) = expr`；函数返回元组解构；三元组；嵌套元组模式**带显式类型标注**；`_` 通配；循环内解构；交换用新名；D11（`for (k,v) in Vec<(i64,i64)>` = 46）另验。
- **限制记录**：**嵌套元组模式无类型标注**（`let (a, (b, c)) = ((4,5),6)`）→ **E-TYPE-MISMATCH**（「元组模式（2 项）需要元组…却得到 i64」；带标注 `(i64,(i64,i64))` 可用）；**同作用域同名重复 `let (a,b)`** → **E-RESOLVE-DUPLICATE**；**块表达式 `let b = { … }`** → **E-PARSE-EXPR**（不支持）。
- **矩阵**：JSON `summary.r181` + MD `批 110`；**行数 129 不变**；**`miscompile_probes` 125→126/126**（新测试通过）；tests 2051→**2052**；evidence OK（**131/2056/6/2050/2052**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 23:15:08–23:17:41`（Asia/Shanghai）。
- **🎉 新确认 success：B17-R14 `1d02b632` → success**（run 52319834104）→ **B17 success 9 轮（R1、R3、R5、R6、R7、R8、R9、R10、R14）**。
- **B17-R11 att2**（52318160968；att1 failure 保留：linux-full 旧 `manc` audit `struct_pointer_reads_and_writes_the_same_memory`；P-18 同族；本地复跑通过）→ **in_progress att=2**；**B17-R12 att2**（52318707964；att1 failure 保留：Windows QEMU choco）→ **in_progress att=2**。
- **已确认**：**B16 6/6 success（R1–R6）**；**B15 success 33 轮**；failure 保留 B15-R25/R26/R27 att1（QEMU choco）、历史 R10–R14、R35 主 `1336f02f`。
- **in_progress**：**B17-R11 att2**（52318160968）、**B17-R12 att2**（52318707964）、**B17-R13 `cbe0db02`**（52319259316；22:47 起 ~30min）、**B17-R15 `e514b464`**（52320580673）、**B17-R16 `15bc6cc7`**（52321195219）、**B17-R17 `f8984819`**（52321794196）、**B17-R18 `c5c1e2d8`**（52322346513）、**B17-R19 `d1602875`**（52323101149）、**B17-R20 `cbfaa564`**（52323677104）；**B17-R21 提交后 queued**；另历史 run R27 `cd032b6d`、R29 `207cfcb8`；R1/R6/R10/R22/R36/R39/R40 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **B17-R4 `7ba9dc54` 无独立 run**（push-head 为 `[skip ci]` 的 D427 `52b62b09`）→ 其测试改动随 R5 `1997e1fa` run 覆盖；**D427/D428 docs-only `[skip ci]`** 无 run。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 clean 0/40、B16 0/6、B17 0/21；不称 clean。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10；B18 接棒简报 `b18-handoff-brief-2026-12-29.md`；自动交接检查 00:00 起每 30 分钟（D428）。

## 3. 未做 / 边界
- GL-04c M1：**§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准**；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 110 边界：元组解构（let/函数返回/循环/嵌套/通配）；`let` 解构 struct 模式、`match` 嵌套模式未测；未新增语言特性。
- 全量门未跑 → **B17 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b17_r21_tuple_destructure_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b17r21/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r181/批110）、B17 台账、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B17-R22+）**：**等 Lead 对 P-462 缺陷候选定级/归族**；回填 CI（**R11 att2、R12 att2**、R13、R15–R21）；**锁窗口全量门**；GL-11j 批 111+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。**B17 40/40 后停手交 Lead（D423）**。
