# B15-R9（B15 第九轮；GAP-25 / GL-11j 批 57）——**trait 进阶 4 O 级**（9 形状：两 trait 同类型 static/dyn、多参数+元组返回 trait、`&mut self` trait 方法、`Pair for B`、trait 返回 struct、`Holder { op: &dyn Base }`；**记录：trait 默认方法/关联函数不支持**）；`miscompile_probes` 73/73；B15 9/40——2026-12-29

> **状态（B15-R9，2026-12-29 19:3x 起）**：**B15 第九轮**（B14 40/40 收口后 D413 连续制接批；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；非竞争/单线程/x86_64 切片 SL/OC 全条已落；OC-5 探测 R1；QEMU 单核 4 O R7；asm 断言 R8；审计 R6）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 57：trait 进阶 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b15r9/`**（9 `.man` + README）；新测试 `miscompile_probes::b15_r9_trait_advanced_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | D5_two_traits | A(10): base 10 + dbl 20 | **30** |
  | D6_two_traits_dyn | A 经 `&dyn Base` + `&dyn Double` → 10 + 20 | **30** |
  | D7_pair_multiarg | A(10).pair(1,2) = (11,12) → 23 | **23** |
  | D8_b_double | B(3).dbl=103 + A(10).dbl=20 | **123** |
  | D9_dyn_pair | A 经 `&dyn Pair.pair(1,2)` → 23 | **23** |
  | D10_mut_self | A(10).bump(5) → a=15 | **15** |
  | D12_holder | `Holder(B(3)).op.base()` = 3*2 | **6** |
  | D13_pair_b | B(3).pair(1,2)=(4,6) → 10 | **10** |
  | D14_trait_returns_struct | A(10).mk(2)=Pt(12,20) → 32 | **32** |
- **记录（不支持）**：**trait 默认方法**（`trait T { fn f(&self) i64 { … } }` → E-PARSE-ITEM「trait 里目前只支持 fn 方法签名，却看到 `{`」）；**trait 关联函数**（`A::make()` → E-METHOD-NOT-FOUND「类型 `A` 没有关联函数 make」）；`impl` 固有方法/关联函数见 B14-R36。
- **矩阵**：JSON `summary.r128` + MD `批 57`；**行数 129 不变**；**`miscompile_probes` 72→73/73**（新测试通过）；tests 1998→**1999**；evidence OK（**131/2003/6/1997/1999**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. 未做 / 边界
- GL-04c M1：§9-2 QEMU 单核 4 O ✅（R7）；§9-4 asm ✅（R8）；**仅剩 §9-7 verify + independent + 全量门 + CI 4/4**（全量门未跑锁被占；CI 未全绿）；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 57 边界：trait 默认方法/关联函数不支持（语言既有）；`&&dyn`/`Vec<&dyn>` 未测；未新增语言特性。
- 全量门未跑（`ai-write.lock` 句柄被占）→ **B15 不称 clean（B14 终 clean 0/40；B15 0/9）**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **CI**：**success**：R1–R4、R8、R9、**R15–R26**、**R28**、**R30–R34**、**R35 补 `19b3afc2`**、**R36 `c456ccc2`**、**R39 `bc359746`**；**failure 保留**：**R10–R14**（BI 漂移，修复前）、**R35 主 `1336f02f`**（探针缺失；不追溯）；**仍 in_progress**：R27 `cd032b6d`、R29 `207cfcb8`、R38 `9bd2a952`、B15-R2 `a80b29cb`、B15-R3 `19b0e8d7`、B15-R4 `a5f44d70`、B15-R5 `2c1159d0`、B15-R7 `460a9739`、B15-R8 `da1f1e91`；R37/R40/B15-R1/R6 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b15_r9_trait_advanced_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b15r9/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r128/批57）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B15-R10+）**：回填 CI；**锁窗口全量门**（若锁可用按 D407 核后回收）；GL-11j 批 58+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。
