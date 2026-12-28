# B17-R17（B17 第十七轮；GAP-25 / GL-11j 批 106）——**`const` / `static` 4 O 级**（9 形状：const 值、派生 const、const 循环上界、const bool、const 算术、static `*X`、`*X+7`、static bool `*ON`、两 static；**记录：static 读须解引用；`unsafe {}` 表达式块 / `if` 表达式 → E-PARSE-EXPR**）；`miscompile_probes` 122/122；tests 2048；**CI 回填：B17-R9 `ea1967db`、B17-R8 `337d461b` → success（B17 success 7 轮）**；B17 17/40——2026-12-29

> **状态（B17-R17，2026-12-29）**：**B17 第十七轮**（用户 21:45/21:51 新开 40 轮；goal `goal-eba768f9…` active）；**D423/D428：B17 40/40 收口后主线停手、不自动开 B18（Lead 派新 AI 接 B18；自动交接检查 00:00 起每 30 分钟）**；**B16 6/40（暂停时；CI 6/6 success）**；**B15 40/40 收口（clean 0/40）**；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。
> **⚠ 未决（待 Lead；见 B17-R9/P-462）**：`v[s.n]`/`v[tt.0]` 裸字段作 Vec 下标 → clang invalid IR（缺陷候选；未新开 IR/P0、未修复）；本轮未触碰相关路径。

## 1. 本轮增量（GAP-25/GL-11j 批 106：const / static 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b17r17/`**（9 `.man` + README）；新测试 `miscompile_probes::b17_r17_const_static_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | C1_const_val | `const MAX: i64 = 10i64` → MAX | **10** |
  | C2_const_derived | `const A=3`；`const B=A*2+1` → B | **7** |
  | C3_const_loop | `const N=4`；while i<N 求和 0+1+2+3 | **6** |
  | C4_const_bool | `const ON: bool = true` → if ON → 1 | **1** |
  | C5_const_add | `const A=5` → A+10 | **15** |
  | S1_static_star | `static X: i64 = 5i64` → `*X` | **5** |
  | S4_static_add | `*X + 7` | **12** |
  | S5_static_bool | `static ON: bool = true` → `if *ON` → 1 | **1** |
  | S6_static_two | `*A * *B`（2*3） | **6** |
- **可用**：`const NAME: i64/bool/char/f64/usize = …`；const 派生（`A*2+1`）；const 作 while 上界/实参/Vec 下标/比较；`static X: i64 = 5i64` **读须解引用 `*X`**（`static ON: bool` → `*ON`）。另验：C6 const char `CH == 'x'`→1；C7 `const F: f64 = 3.5` → `F as i64`→3；C8 `twice(MAX)`→20；C9 `const K: usize = 2usize` → `v[K]`→30。
- **限制记录**：`static X: i64` 直接当值（`return X`）→ **E-TYPE-MISMATCH**（返回需 i64 却得 `*const i64`；static 名字在表达式中是地址）；`unsafe { … }` 块语法在表达式中 → E-PARSE-EXPR（`static mut` 访问未测通）；`if` 作表达式（`let x = if c {1} else {2}`）→ **E-PARSE-EXPR**（if 仅语句）。
- **矩阵**：JSON `summary.r177` + MD `批 106`；**行数 129 不变**；**`miscompile_probes` 121→122/122**（新测试通过）；tests 2047→**2048**；evidence OK（**131/2052/6/2046/2048**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 23:01:47–23:03:56`（Asia/Shanghai）。
- **🎉 新确认 success：B17-R9 `ea1967db` → success**（run 52317008534）；**B17-R8 `337d461b` → success**（run 52316184075）→ **B17 success 7 轮（R1、R3、R5、R6、R7、R8、R9）**。
- **B17-R12 att2**（run 52318707964；att1 failure 保留：Windows QEMU choco `QEMU not found at C:\Program Files\qemu after choco install`；Linux 3 job success）→ **in_progress att=2**（等待中；att2 结果下轮回填）。
- **已确认**：**B16 6/6 success（R1–R6）**；**B15 success 33 轮**；failure 保留 B15-R25/R26/R27 att1（同因）、历史 R10–R14、R35 主 `1336f02f`。
- **in_progress**：**B17-R10 `403aecc5`**（52317532798；22:40 起 ~23min）、**B17-R11 `6b83718e`**（52318160968）、**B17-R12 att2**（52318707964）、**B17-R13 `cbe0db02`**（52319259316）、**B17-R14 `1d02b632`**（52319834104）、**B17-R15 `e514b464`**（52320580673）、**B17-R16 `15bc6cc7`**（52321195219）；**B17-R17 提交后 queued**；另历史 run R27 `cd032b6d`、R29 `207cfcb8`；R1/R6/R10/R22/R36/R39/R40 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **B17-R4 `7ba9dc54` 无独立 run**（push-head 为 `[skip ci]` 的 D427 `52b62b09`）→ 其测试改动随 R5 `1997e1fa` run 覆盖；**D427/D428 docs-only `[skip ci]`** 无 run。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 clean 0/40、B16 0/6、B17 0/17；不称 clean。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10；B18 接棒简报 `b18-handoff-brief-2026-12-29.md`；自动交接检查 00:00 起每 30 分钟（D428）。

## 3. 未做 / 边界
- GL-04c M1：**§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准**；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 106 边界：`const`/`static` 只读；`static mut`/`unsafe` 块未测通；未新增语言特性。
- 全量门未跑 → **B17 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b17_r17_const_static_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b17r17/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r177/批106）、B17 台账、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B17-R18+）**：**等 Lead 对 P-462 缺陷候选定级/归族**；回填 CI（B17-R10–R17；**B17-R12 att2 结果**）；**锁窗口全量门**；GL-11j 批 107+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。**B17 40/40 后停手交 Lead（D423）**。
