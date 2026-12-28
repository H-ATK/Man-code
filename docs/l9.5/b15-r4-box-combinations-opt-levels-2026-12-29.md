# B15-R4（B15 第四轮；GAP-25 / GL-11j 批 55）——**`Box` 组合 4 O 级**（8 形状：`Box<Option<i64>>`、`Option<Box<i64>>`、`Box<Result<i64,i64>>`、`Vec<Box<i64>>`+`vec_pop`、`Box<Pt>`、`Box<[i64;3]>`、`Box<(i64,i64)>`、`Vec<i64>` for 对照）；`miscompile_probes` 71/71；B15 4/40——2026-12-29

> **状态（B15-R4，2026-12-29 12:2x）**：**B15 第四轮**（B14 40/40 收口后 D413 连续制接批；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；非竞争/单线程/x86_64 切片 SL/OC 全条已落；OC-5 探测 R1）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 55：`Box` 组合 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b15r4/`**（8 `.man` + README）；新测试 `miscompile_probes::b15_r4_box_combinations_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | H1_box_option | `Box<Option<i64>>` Some(3) → match `*b` | **3** |
  | H2_option_box | `Option<Box<i64>>` Some(box_new(4)) → `*b` | **4** |
  | H3_box_result | `Box<Result<i64,i64>>` Ok(5) → match `*b` | **5** |
  | H4_vec_box_pop | `Vec<Box<i64>>` [6,7] → `vec_pop` → `*b` | **7** |
  | H6_box_pt | `Box<Pt>` (2,3) → `(*b).x+(*b).y` | **5** |
  | H8_box_array | `Box<[i64;3]>` [1,2,3] → `*b` → a[0]+a[2] | **4** |
  | H9_box_tuple | `Box<(i64,i64)>` (2,3) → `*b` → t.0+t.1 | **5** |
  | H10_vec_i64_for | `Vec<i64>` for 对照 | **5** |
- **记录（不支持/语义）**：**`vec_pop(v)` 返回元素值**（`Vec<Box<i64>>` → `Box<i64>`，**非 `Option<…>`**）；`Vec<Box<i64>>` 的 `vec_get` 不支持（owned 元素非 Copy → E-UNSUPPORTED）；`Box<Box<Option<i64>>>` 的 `*b` 移出非 Copy 值不支持（E-UNSUPPORTED「不能把 … 里的非 Copy 值移出来」）；`Box<Vec<i64>>` 已由 B14-R13 B6 覆盖。
- **矩阵**：JSON `summary.r126` + MD `批 55`；**行数 129 不变**；**`miscompile_probes` 70→71/71**（新测试通过）；tests 1994→**1995**；evidence OK（**129/1999/6/1993/1995**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. 未做 / 边界
- GL-04c M1 未落：真竞争/多核/QEMU 实测（不称多核安全）；OC-5 自动测试（仅 R1 探测证据）；SL-2 一般 borrow（P-384）；`E-STATIC-NOT-SYNC` 专门负例；性能数字；CS 单独负例；Option 其它形态。
- 批 55 边界：`Vec<Box<T>>` 仅 `vec_pop` 可用（`vec_get` 不支持）；`Box<Box<…>>` 非 Copy 移出不支持；`Box<Vec<i64>>`/嵌套 Box 已在前批；未新增语言特性。
- 全量门未跑（`ai-write.lock` 句柄被占）→ **B15 不称 clean（B14 终 clean 0/40；B15 0/4）**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **CI**：**success**：R1–R4、R8、R9、**R15–R26**、**R28**、**R30–R32**、**R34**；**failure 保留**：**R10–R14**（BI 漂移，修复前；R15 起 4/4 success）；**仍 in_progress（Windows runner 严重排队）**：R27 `cd032b6d`、R29 `207cfcb8`、R33 `cc310a54`、R35 `1336f02f`/`19b3afc2`、R36 `c456ccc2`、R38 `9bd2a952`、R39 `bc359746`、B15-R2 `a80b29cb`、**B15-R3 `19b0e8d7`**；R37/R40/B15-R1 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**。
- **并行 Lead**：task-173 verify（R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b15_r4_box_combinations_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b15r4/`（8 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r126/批55）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 8 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）。
- **下一步（B15-R5+）**：回填 CI；**多核/QEMU 真竞争实测**（如可行）；**SL-2 一般 borrow**（P-384；待 Lead）；GL-11j 批 56+；锁窗口全量门；交 Lead/task-147 独立 verify；D398 等用户项。


## CI 更正/补记（B15-R4 轮内查询）——**B14-R35 主提交 CI failure（探针缺失）；已由补提交 `19b3afc2` 修复（CI 待回填）**
- 新确认 success：**R33 `cc310a54`、R34 `a4687450`**；**R35 主提交 `1336f02f` → failure（linux-full + windows；arm/ubuntu success）**：`b14_r35_bitwise_shift_opt_levels` panic「归档探针缺失 … b14r35/B1_and_or_xor.man」——因 R35 主提交漏 9 个探针 `.man`（P-401）；**非代码缺陷、非 BI**。
- R35 补提交 **`19b3afc2`**（9 个 `.man`，HEAD 已核 `b14r35/` 10 文件齐）CI **in_progress**（run 52279894954）；**failure 保留不追溯、不重跑**；待补提交 CI 回填（预期绿）。教训：`--only` 列表须含全部新文件（R36/R38/R39/B15-R2/R3/R4 已核 `git ls-tree`）。
