# B15-R2（B15 第二轮；GAP-25 / GL-11j 批 53）——**嵌套容器 4 O 级**（9 形状：`Vec<Option<i64>>` for/match、`Vec<Pt>` for / vec_get、`[Vec<i64>;2]`、`Vec<(i64,i64)>`、`Vec<Option<Pt>>`、`Option<Vec<i64>>`、`[Option<i64>;3]` for、`Vec<Option<i64>>` while+vec_get）；`miscompile_probes` 69/69；含**一次未定性 -Os 异常观察**；B15 2/40——2026-12-29

> **状态（B15-R2，2026-12-29 08:1x）**：**B15 第二轮**（B14 40/40 收口后 D413 连续制接批；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；非竞争/单线程/x86_64 切片 SL/OC 全条已落；OC-5 探测证据 R1）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 53：嵌套容器 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b15r2/`**（9 `.man` + README）；新测试 `miscompile_probes::b15_r2_nested_container_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | N2_vec_option_for | `Vec<Option<i64>>` [Some(3),None,Some(4)] for+match 求和 | **7** |
  | N3_vec_struct_for | `Vec<Pt>` [(2,3),(4,5)] for 求和 | **14** |
  | N4_array_of_vec | `[Vec<i64>;2]` a[0]=[1,2], a[1]=[3] → vec_get 求和 | **5** |
  | N5_vec_tuple_for | `Vec<(i64,i64)>` [(2,3),(4,5)] for 求和 | **14** |
  | N8_vec_option_struct | `Vec<Option<Pt>>` [Some(2,3),None,Some(4,5)] for+match | **14** |
  | N9_option_vec | `Option<Vec<i64>>` Some([2,3]) → match 求和 | **5** |
  | N11_vec_struct_index | `Vec<Pt>` vec_get 索引字段和 | **7** |
  | N12_array_option_for | `[Option<i64>;3]` for+match | **7** |
  | N13_vec_option_while_idx | `Vec<Option<i64>>` while+vec_get 索引 match | **7** |
- **不支持（记录）**：`Vec<Vec<i64>>` 的 `vec_get`（owned 元素非 Copy → E-UNSUPPORTED「`vec_get` 会复制 owned 元素（双 free）」）；`for x in xs` 遇 `Vec<Vec<i64>>`/`Vec<Vec<Option<i64>>>`（for-each 是元素复制，非 Copy → E-UNSUPPORTED）；`HashMap<i64, Vec<i64>>`（HashMap 第一刀仅 i64/i64 → E-UNSUPPORTED）。
- **异常观察（未定性；诚实记录）**：首次批跑 `N2_vec_option_for` 在 **`-Os` 返回 1（仅一次；当时未捕获 stderr）**；随后复跑 **24× `-Os` + 8× `-O0/-O2/-O3` + 2 轮全批（每形 4 O）**均 **7**、stderr 空。**不能定性为 miscompile**（疑 `--run` 临时构建/执行失败）；**不登记 FN；不新开 IR/P0**；记录待观察（后续 probe 统一捕获 stderr；本测试即 `assert_eq!(run_exit, 7)` 会捕获任何复现）。
- **矩阵**：JSON `summary.r124` + MD `批 53`；**行数 129 不变**；**`miscompile_probes` 68→69/69**（新测试通过）；tests 1992→**1993**；evidence OK（**129/1997/6/1991/1993**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. 未做 / 边界
- GL-04c M1 未落：真竞争/多核/QEMU 实测（不称多核安全）；OC-5 自动测试（仅 R1 探测证据）；SL-2 一般 borrow（P-384）；`E-STATIC-NOT-SYNC` 专门负例；性能数字；CS 单独负例；Option 其它形态。
- 批 53 边界：`Vec<Vec<T>>` 的 vec_get/for-each 不支持（owned 元素）；`HashMap<i64,Vec<i64>>` 不支持；嵌套 `Vec<Vec<…>>` 仅能构造/转移未测；`-Os` 一次异常未定性（见上）。
- 全量门未跑（`ai-write.lock` 句柄被占）→ **B15 不称 clean（B14 终 clean 0/40；B15 0/2）**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **新确认 success**：**R30 `7508f62e`、R32 `92b7e41c`**（另 R31 `9801f676` 上轮确认）；R1–R4/R8/R9、**R15–R26/R28 → success**；**R10–R14 → failure 保留（BI 漂移；修复前）**；**仍 in_progress（Windows runner 严重排队）**：R27 `cd032b6d`、R29 `207cfcb8`、R33 `cc310a54`、R34 `a4687450`、R35 `1336f02f`/`19b3afc2`、R36 `c456ccc2`、R38 `9bd2a952`、R39 `bc359746`；R37/R40/B15-R1 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b15_r2_nested_container_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b15r2/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r124/批53）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）。
- **下一步（B15-R3+）**：回填 CI；**多核/QEMU 真竞争实测**（如可行）；**SL-2 一般 borrow**（P-384，待 Lead）；GL-11j 批 54+；锁窗口全量门；交 Lead/task-147 独立 verify；D398 等用户项。
