# B14-R36（B14 第三十六轮；GAP-25 / GL-11j 批 50）——**`impl` 方法/关联函数 + trait 静态与 dyn 分派 4 O 级**（8 形状：`&self` 读 / `&mut self` 写 / `self` 消费 / `P::make` / trait 静态 / `&dyn T` 分派 / `&dyn T` 参数 / 链式）；首个 impl/trait 4 O 级批；`miscompile_probes` 66/66；B14 36/40——2026-12-28

> **状态（B14-R36，2026-12-29 20:3x）**：**B14 第三十六轮**（D413 连续制；goal active）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；R9–R11、R14、R16–R20、R23–R36）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 50：impl / trait / dyn 分派 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b14r36/`**（8 `.man` + README）；新测试 `miscompile_probes::b14_r36_impl_trait_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | M1_method_read | `P(3,2).add(4)` → 3+4 | **7** |
  | M2_method_mut | `p.add_to(5)` → p.x=8 | **8** |
  | M3_method_consume | `P(10,0).consume(5)` → 15 | **15** |
  | M4_assoc_fn | `P::make(3)` → P(3,6) → x+y | **9** |
  | M5_trait_static | `p.mix(2)`+p.y → 6+2 | **8** |
  | M6_dyn_dispatch | `(&p as &dyn T).mix(3)` → 3*3 | **9** |
  | M7_dyn_param | `apply(&p as &dyn T, 4)` → 3*4 | **12** |
  | M8_chained | `P::make(2).add(3)` → 2+3 | **5** |
- **记录**：`&dyn T` 须显式 `&p as &dyn T`（隐式 `&p` → E-TYPE-MISMATCH）；**首个 impl/trait/dyn 4 O 级批**（此前 P36 探针语料无 `impl`/`trait` 形状）；trait 默认方法/泛型方法/多 trait 对象/VTable 布局细节未测。
- **矩阵**：JSON `summary.r121` + MD `批 50`；**行数 129 不变**；**`miscompile_probes` 65→66/66**（新测试通过）；tests 1989→**1990**；evidence OK（**129/1994/6/1988/1990**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. 未做 / 边界
- GL-04c M1 未落：真竞争/多核/QEMU 实测（不称多核安全）；OC-5 panic→InProgress；SL-2 一般 borrow（P-384）；`E-STATIC-NOT-SYNC` 专门负例；性能数字；CS 单独负例；Option 其它形态。
- 批 50 边界：`&dyn T` 需显式 cast；trait 默认方法/泛型方法/多 trait 对象/VTable 细节未测；未新增语言特性。
- 全量门未跑（锁 busy）→ **B14 不称 clean（clean 0/36）**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **CI 回填**：B14-R1–R4、R8、R9、**R15–R26 → success**；**R10–R14 → failure（BI 单源漂移，修复前；保留不追溯；R15 修复 4/4 success）**；**R27 `cd032b6d`、R28 `089d5516`、R29 `207cfcb8`、R30 `7508f62e`、R31 `9801f676`、R32 `92b7e41c`、R33 `cc310a54`、R34 `a4687450`、R35 `1336f02f`/`19b3afc2` in_progress（Windows runner 慢）**；R36 本轮 push 触发；R5–R7、R22 docs-only skip；B13 终稿产品轮 32/32 success（R9/R35 att2；att1 保留）。
- **锁/全量门**：`ai-write.lock` 仍 busy（Lead 并行 verify 占锁）→ **全量门未跑；B14-R36 不称 clean**。
- **并行 Lead**：task-173 verify（R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b14_r36_impl_trait_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b14r36/`（8 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r121/批50）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- **教训应用（R35）**：本轮 `--only` 显式列表**含全部 8 个 `.man`**（`git show --stat` 已核）；避免 R35 漏文件重演。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）。
- **下一步（B14-R37+）**：回填 R27–R36 CI；M1 验收矩阵 v3；多核/QEMU 真竞争验证（如可行）；OC-5；锁窗口全量门；交 Lead 独立 verify。
