# B15-R5（B15 第五轮；GAP-25 / GL-11j 批 56）——**trait 对象多实现/字段/传递 4 O 级**（8 形状：`&dyn Op` A 加/B 乘两实现、`Holder { op: &dyn Op }` 字段、`fn apply(&dyn Op)` 传参、trait 两方法 run/tag、`&mut` 修改后取 dyn、两对象分别动态分派、`&mut` 字段写入）；`miscompile_probes` 72/72；tests 总数 **2000**；B15 5/40——2026-12-29

> **状态（B15-R5，2026-12-29 15:2x）**：**B15 第五轮**（B14 40/40 收口后 D413 连续制接批；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；非竞争/单线程/x86_64 切片 SL/OC 全条已落；OC-5 探测 R1）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 56：trait 对象多实现/字段/传递 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b15r5/`**（8 `.man` + README）；新测试 `miscompile_probes::b15_r5_trait_objects_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_a_dyn | `A(10)` → `&dyn Op` → run(2)=10+2 | **12** |
  | T2_b_dyn | `B(3)` → `&dyn Op` → run(4)=3*4 | **12** |
  | T3_holder_dyn | `Holder(&a as &dyn Op)` → h.op.run(5)=15 | **15** |
  | T4_two_calls | apply(A,1)=11 + apply(B,2)=6 | **17** |
  | T5_two_methods | B(5).run(2)=10 + tag=2 | **12** |
  | T6_holder_b | Holder(B(4)): run(3)=12 + tag=2 | **14** |
  | T7_inherent_mut | A(10) 改 a=15 → dyn run(1)=16 | **16** |
  | T8_dyn_param | apply(A(10),7)=17 | **17** |
- **记录**：`&dyn T` 须显式 `&x as &dyn T`（隐式 `&x` → E-TYPE-MISMATCH；同 B14-R36）；trait 默认方法/泛型方法/多 trait 对象/VTable 布局细节未测；`&&dyn`/`Vec<&dyn>` 未测。
- **矩阵**：JSON `summary.r127` + MD `批 56`；**行数 129 不变**；**`miscompile_probes` 71→72/72**（新测试通过）；tests 1995→**1996**（evidence 总数 **2000**）；evidence OK（**129/2000/6/1994/1996**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. 未做 / 边界
- GL-04c M1 未落：真竞争/多核/QEMU 实测（不称多核安全）；OC-5 自动测试（仅 R1 探测证据）；SL-2 一般 borrow（P-384）；`E-STATIC-NOT-SYNC` 专门负例；性能数字；CS 单独负例；Option 其它形态。
- 批 56 边界：`&dyn T` 需显式 cast；trait 默认方法/泛型方法/多 trait 对象/VTable 细节未测；未新增语言特性。
- 全量门未跑（`ai-write.lock` 句柄被占）→ **B15 不称 clean（B14 终 clean 0/40；B15 0/5）**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **CI**：**success**：R1–R4、R8、R9、**R15–R26**、**R28**、**R30–R34**（R31/R32/R33/R34 新确认）；**failure 保留**：**R10–R14**（BI 漂移，修复前）、**R35 主 `1336f02f`**（探针缺失；补提交 `19b3afc2` 待回填；非代码/非 BI）；**仍 in_progress（Windows runner 严重排队）**：R27 `cd032b6d`、R29 `207cfcb8`、R35 补 `19b3afc2`、R36 `c456ccc2`、R38 `9bd2a952`、R39 `bc359746`、B15-R2 `a80b29cb`、B15-R3 `19b0e8d7`、B15-R4 `a5f44d70`；R37/R40/B15-R1 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**。
- **并行 Lead**：task-173 verify（R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b15_r5_trait_objects_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b15r5/`（8 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r127/批56）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 8 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）。
- **下一步（B15-R6+）**：回填 CI（R35 补提交等）；**多核/QEMU 真竞争实测**（如可行）；**SL-2 一般 borrow**（P-384；待 Lead）；GL-11j 批 57+；锁窗口全量门；交 Lead/task-147 独立 verify；D398 等用户项。
