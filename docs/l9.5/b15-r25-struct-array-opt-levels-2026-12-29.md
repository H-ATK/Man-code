# B15-R25（B15 第二十五轮；GAP-25 / GL-11j 批 71）——**结构体数组算法 4 O 级**（9 形状：按字段 max、按字段筛选求和、struct 交换、循环内字段更新、`Vec<Item>` for、数组元素调方法、struct 数组传参、线性查找 id、按 val 冒泡排序 struct；**记录：HashMap 仅 `<i64,i64>`（HashMap<Item> E-UNSUPPORTED）；`vec_get(v,i)` 按值取 Vec 返回 T（非 Option）**）；`miscompile_probes` 87/87；tests 2013；B15 25/40——2026-12-29

> **状态（B15-R25，2026-12-29 20:xx 起）**：**B15 第二十五轮**（B14 40/40 收口后 D413 连续制接批；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；§9-2 QEMU 单核 4 O ✅ R7；§9-4 asm ✅ R8；R6 审计；R10/R22 盘点）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 71：结构体数组算法 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b15r25/`**（9 `.man` + README）；新测试 `miscompile_probes::b15_r25_struct_array_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | H1_max_by_field | 4 个 Item 中 val 最大 40 | **40** |
  | H2_sum_ids_where | val>=20 的 id 之和 2+3+4 | **9** |
  | H3_swap_structs | 交换 a[0]/a[3] → 4*10+1 | **41** |
  | H4_update_in_loop | 每项 val+1 → 11+31+21+41 | **104** |
  | H5_vec_struct | Vec<Item> for sum val | **60** |
  | H6_method_elem | a[2].score() = 3*10+20 | **50** |
  | H7_top_fn | top(a) → best.id | **4** |
  | H10_find_id | find_id(3)=2*10 + (-1) + 2 | **21** |
  | H11b_bubble_structs | 按 val 冒泡后 a[0].id*100+a[3].id | **201** |
- **可用**：`[Item; 4]` 数组 for 按值遍历/下标访问字段/字段赋值/struct 互换（按值拷贝）；`Vec<Item>` push/for；数组元素调 `&self` 方法；struct 数组传参；线性查找；冒泡排序 struct。
- **不支持/限制（记录；未入套件）**：**`HashMap<Item>` 等非 `HashMap<i64, i64>` → E-UNSUPPORTED**（「HashMap 第一版只支持 `HashMap<i64, i64>`；其他键/值类型、迭代与 Entry API 后续轮」）；`vec_get(&v, i)`（&Vec 参数）→ E-TYPE-MISMATCH（`vec_get` 第一参数须 `Vec<T>` **按值**；返回 `T` 而非 `Option<T>`，例：`let it: Item = vec_get(v, 1usize)` → 40）。
- **矩阵**：JSON `summary.r142` + MD `批 71`；**行数 129 不变**；**`miscompile_probes` 86→87/87**（新测试通过）；tests 2012→**2013**；evidence OK（**131/2017/6/2011/2013**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. 未做 / 边界
- GL-04c M1：§9-2 QEMU 单核 4 O ✅（R7）；§9-4 asm ✅（R8）；**仅剩 §9-7 verify + independent + 全量门 + CI 4/4**（全量门未跑锁被占；CI 未全绿）；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 71 边界：HashMap 仅 i64→i64；vec_get 按值消费 Vec；未新增语言特性。
- 全量门未跑（`ai-write.lock` 句柄被占）→ **B15 不称 clean（B14 终 clean 0/40；B15 0/25）**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **success**：R1–R4、R8、R9、**R15–R26**、**R28**、**R30–R34**、**R35 补 `19b3afc2`**、**R36 `c456ccc2`**、**R38 `9bd2a952`**、**R39 `bc359746`**、**B15-R2 `a80b29cb`**、**B15-R3 `19b0e8d7`**、**B15-R4 `a5f44d70`**、**B15-R5 `2c1159d0`**、**B15-R7 `460a9739`**、**B15-R8 `da1f1e91`**、**B15-R9 `a0869353`**、**B15-R11 `efd3546e`**、**B15-R12 `f903e633`**、**B15-R13 `abfec8cb`**、**B15-R14 `431efae0`**、**B15-R15 `d400ef64`**、**B15-R16 `3895aa95`**；**failure 保留**：**R10–R14**（BI 漂移，修复前）、**R35 主 `1336f02f`**（探针缺失；不追溯）；**仍 in_progress**：R27 `cd032b6d`、R29 `207cfcb8`、B15-R17 `9132215c`、R18 `5cd23bef`、R19 `2168326e`、R20 `d05d3c55`、R21 `db5084da`、R23 `4dbf1bf2`、**B15-R24 `fa0605b9`**；R37/R40/B15-R1/R6/R10/R22 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b15_r25_struct_array_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b15r25/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r142/批71）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B15-R26+）**：回填 CI；**锁窗口全量门**（若锁可用按 D407 核后回收）；GL-11j 批 72+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。

## 5. CI 补记（B15-R28 轮期间，2026-12-29）
- **B15-R25 `1b384509` att1 → failure（保留；非代码）**：run `52295739609`；linux-full、test(ubuntu-latest)、test(ubuntu-24.04-arm) 三 job success；**test(windows-latest) failure 于 step「LLVM 23.1.7 + QEMU (Windows test oracle)」**，annotations：`QEMU not found at C:\Program Files\qemu after choco install`（同 B13 R35 att1 的 choco/QEMU 安装失败）；**与代码/探针无关**（本地 `cargo test -p lanc --test miscompile_probes b15_r25` 通过 44.70s）。
- **已按 B13 R35 先例发起 `rerun-failed-jobs`（免费；标准 runner）：run 52295739609 → att=2 queued**；att2 结果待回填。**att1 failure 保留、不追溯、不称成功**；不将 infra failure 当 miscompile。
- 同轮 **B15-R20 `d05d3c55` → success**（B15 成功轮：R2–R5、R7–R9、R11–R20）。
