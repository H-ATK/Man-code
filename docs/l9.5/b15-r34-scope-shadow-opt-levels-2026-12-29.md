# B15-R34（B15 第三十四轮；GAP-25 / GL-11j 批 80）——**作用域与遮蔽 4 O 级**（9 形状：if 块内同名局部、while/for 体内局部、参数同名重绑、while 内遮蔽、for 变量遮蔽、嵌套 if 局部、循环体多局部、嵌套 while 局部；**记录：同作用域重复 `let x` → E-RESOLVE-DUPLICATE；裸块 → E-PARSE-EXPR；循环变量被内层 let 遮蔽后赋值 → E-ASSIGN-IMMUTABLE**；**首次运行遇瞬态 lld-link permission denied（重跑全过；非错编译）**）；`miscompile_probes` 96/96；tests 2022；B15 34/40——2026-12-29

> **状态（B15-R34，2026-12-29 20:xx 起）**：**B15 第三十四轮**（B14 40/40 收口后 D413 连续制接批；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；§9-2 QEMU 单核 4 O ✅ R7；§9-4 asm ✅ R8；R6 审计；R10/R22 盘点）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 80：作用域与遮蔽 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b15r34/`**（9 `.man` + README）；新测试 `miscompile_probes::b15_r34_scope_shadow_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | S4b_if_local_used | 外层 x=5；if 内 `let x=7` r=7；5+7+10 | **22** |
  | S5_while_local | while 每轮 `let t=i*2`：0+2+4+6 | **12** |
  | S6_for_local | for 每轮 `let j=i+1`：1+2+3+4 | **10** |
  | S7_param_shadow | `fn f(x) { let x = x*2; }` → 12 | **12** |
  | S10_while_shadow | while 内 `let i=10` ×3 | **30** |
  | S11_for_shadow | for i 遮蔽外层 i：3+5+10 | **18** |
  | S12_nested_if_local | 嵌套 if 局部 y=10；10+1 | **11** |
  | S14_block_local_fn | while 体 `let t=2; let u=t*3` ×3 | **18** |
  | S15_nested_local | 嵌套 while 块局部：t=i+j+1 → 1+2+2+3+3+4 | **15** |
- **可用**：if/while/for 块内局部变量（含与外层同名遮蔽）；for 变量遮蔽外层同名（外层保持）；函数参数同名 `let` 重绑（S7=12）；嵌套 while 块局部（S15=15）。
- **不支持/限制（记录；未入套件）**：**同一作用域重复 `let x` → E-RESOLVE-DUPLICATE**（「同一个作用域里重复定义 `x`」；无同层遮蔽）；**裸块 `{ ... }` 语句 → E-PARSE-EXPR**（「这里需要表达式，却看到 `{`」；S3）；循环体内若用内层 `let i` 遮蔽循环变量后再 `i = i + 1` → **E-ASSIGN-IMMUTABLE**（S9）；未读的块内变量 → W-UNUSED-VARIABLE（探针避免）。
- **⚠ 瞬态构建失败观测（非错编译；本轮实测）**：首次运行 `b15_r34` 测试遇 **`lld-link: error: failed to write output '…\Temp\lanc-30152\a.out': permission denied`**（stderr 捕获；同一 `lanc-30152` 路径与 R18 相同）→ **重跑 23.05s 全过（4 O × 9 形）**；另诊断时遇一次 `--run` rc=1、stderr 空（无参诊断）→ 瞬态类同。**不登记 FN/P0**；累计瞬态类同观测：R2、R18、R19-C9、R34（+诊断）→ 均系 `--run` 临时构建/链接失败，非 miscompile。
- **矩阵**：JSON `summary.r151` + MD `批 80`；**行数 129 不变**；**`miscompile_probes` 95→96/96**（新测试通过）；tests 2021→**2022**；evidence OK（**131/2026/6/2020/2022**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. 未做 / 边界
- GL-04c M1：§9-2 QEMU 单核 4 O ✅（R7）；§9-4 asm ✅（R8）；**仅剩 §9-7 verify + independent + 全量门 + CI 4/4**（全量门未跑锁被占；CI 未全绿）；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 80 边界：同层不可遮蔽（E-RESOLVE-DUPLICATE）；裸块不支持；未新增语言特性。
- 全量门未跑（`ai-write.lock` 句柄被占）→ **B15 不称 clean（B14 终 clean 0/40；B15 0/34）**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **success**：R1–R4、R8、R9、**R15–R26**、**R28**、**R30–R34**、**R35 补 `19b3afc2`**、**R36 `c456ccc2`**、**R38 `9bd2a952`**、**R39 `bc359746`**、**B15-R2–R5/R7–R9/R11–R21/R23/R24**；**failure 保留**：**R10–R14**（BI 漂移，修复前）、**R35 主 `1336f02f`**（探针缺失；不追溯）、**B15-R25 `1b384509` att1** 与 **B15-R26 `31711dcc` att1**（均 Windows job step「LLVM 23.1.7 + QEMU (Windows test oracle)」failure：`QEMU not found at C:\Program Files\qemu after choco install`；各三 Linux job success；**非代码**；**均 rerun → att2 in_progress**）；**仍 in_progress**：R27 `cd032b6d`、R29 `207cfcb8`、**R25 att2（run 52295739609 att=2）**、**R26 att2（run 52296255617 att=2）**、R27 `6799493c`、**B15-R28 `83a5691f`**、**B15-R29 `753e608a`**、**B15-R30 `1ac59bde`**、**B15-R31 `4269cec7`**、**B15-R32 `67a57a7b`**、**B15-R33 `f01cec7e`**；R37/R40/B15-R1/R6/R10/R22 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **⚠ 新增 CI 失败调查（B15-R27 `6799493c` att1 → failure；同因、非代码）**：run `52296740147`——linux-full / ubuntu-latest / ubuntu-24.04-arm 三 job **success**；**test(windows-latest) failure 于 step「LLVM 23.1.7 + QEMU (Windows test oracle)」**，annotation **`QEMU not found at C:\Program Files\qemu after choco install`**（与 B15-R25/R26 att1 同因；choco/QEMU 安装失败）→ 同因 infra failure，**非代码/非错编译**；已 `rerun-failed-jobs`（201）→ **att2 queued**；att1 failure 保留、不追溯、不称成功。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b15_r34_scope_shadow_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b15r34/`（9 `.man` + README；含 S7 独立 `fn f`、S15 替换 S13）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r151/批80）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B15-R35+）**：回填 CI（**R25/R26 att2、R28、R27、R29、R30–R34**）；**锁窗口全量门**（若锁可用按 D407 核后回收）；GL-11j 批 81+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。
