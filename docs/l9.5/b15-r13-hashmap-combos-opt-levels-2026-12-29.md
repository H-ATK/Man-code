# B15-R13（B15 第十三轮；GAP-25 / GL-11j 批 60）——**HashMap 算法组合 4 O 级**（9 形状：Vec→map 频次统计、map→Vec keys、平方Σ、两 map 合并、`Vec<(i64,i64)>`→map、奇数键过滤、闭包作用于 entries、移除偶数键+len、负/零键频次+len）；`miscompile_probes` 76/76；tests 2002；B15 13/40——2026-12-29

> **状态（B15-R13，2026-12-29 19:4x 起）**：**B15 第十三轮**（B14 40/40 收口后 D413 连续制接批；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；非竞争/单线程/x86_64 切片 SL/OC 全条已落；OC-5 探测 R1；QEMU 单核 4 O R7；asm R8；审计 R6；中期盘点 R10）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 60：HashMap 算法组合 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b15r13/`**（9 `.man` + README）；新测试 `miscompile_probes::b15_r13_hashmap_combos_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位；返回均 <256）：
  | 用例 | 说明 | run |
  |---|---|---|
  | H1_freq | Vec [1,2,2,3,3,3] → 频次 map → Σk*c=1+4+9 | **14** |
  | H2_map_to_vec_keys | map 1..5 → keys→Vec → 求和 | **15** |
  | H3_squares_sum | map i→i² (1..5) → Σv | **55** |
  | H4_merge_maps | A{1:2,2:3}+B{2:5,3:7} → 合并 2+8+7 | **17** |
  | H5_vec_pairs_to_map | `Vec<(2,5),(3,7)>` → map → Σ(k+v) | **17** |
  | H6_odd_keys | i→i³ (1..5)，奇数键 1+27+125 | **153** |
  | H7_closure_entries | 闭包 `x+1` 作用于 entries 值 → 11+21+31 | **63** |
  | H8_remove_even | 移除 2,4 → 剩余 1+9+25=35 + len 3 | **38** |
  | H9_negative_zero_keys | 键 -2,-1,0,1,2 频次各 1 → Σc=5 + len*10 | **55** |
- **记录**：`hashmap_remove(m, k)` 返回 **`bool`**（非被删值）；`hashmap_get_or_insert` 返回既有值或插入值（B14 R41 M4 已覆盖）；**exit code 低 8 位截断**——H8 初版返回 335 观测为 79（335 & 255）**系截断非错编译**，改 38；`for (k, _)`/`let _r` 用 `_` 前缀避免 `W-UNUSED-VARIABLE`（测试要求 stderr 空）。
- **矩阵**：JSON `summary.r131` + MD `批 60`；**行数 129 不变**；**`miscompile_probes` 75→76/76**（新测试通过）；tests 2001→**2002**；evidence OK（**131/2006/6/2000/2002**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. 未做 / 边界
- GL-04c M1：§9-2 QEMU 单核 4 O ✅（R7）；§9-4 asm ✅（R8）；**仅剩 §9-7 verify + independent + 全量门 + CI 4/4**（全量门未跑锁被占；CI 未全绿）；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 60 边界：HashMap K/V 仅 i64(i64)（第一刀）；`HashMap<i64, Vec<i64>>` 不支持（B15-R2 记录）；未新增语言特性。
- 全量门未跑（`ai-write.lock` 句柄被占）→ **B15 不称 clean（B14 终 clean 0/40；B15 0/13）**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **success**：R1–R4、R8、R9、**R15–R26**、**R28**、**R30–R34**、**R35 补 `19b3afc2`**、**R36 `c456ccc2`**、**R38 `9bd2a952`**、**R39 `bc359746`**、**B15-R2 `a80b29cb`**、**B15-R3 `19b0e8d7`**；**failure 保留**：**R10–R14**（BI 漂移，修复前）、**R35 主 `1336f02f`**（探针缺失；不追溯）；**仍 in_progress**：R27 `cd032b6d`、R29 `207cfcb8`、B15-R4 `a5f44d70`、B15-R5 `2c1159d0`、B15-R7 `460a9739`、B15-R8 `da1f1e91`、B15-R9 `a0869353`、B15-R11 `efd3546e`、**B15-R12 `f903e633`**；R37/R40/B15-R1/R6/R10 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b15_r13_hashmap_combos_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b15r13/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r131/批60）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B15-R14+）**：回填 CI；**锁窗口全量门**（若锁可用按 D407 核后回收）；GL-11j 批 61+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。
