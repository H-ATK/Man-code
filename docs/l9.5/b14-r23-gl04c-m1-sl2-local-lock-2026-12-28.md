# B14-R23（B14 第二十三轮；task-147 GL-04c M1 第七刀）——**SL-2 本地 lock 强制**：guard 存活期间被 `spin_lock(&l)` 锁定的本地 lock 不可再被使用/移动/借用（`E-BORROW-CONFLICT`「SL-2：…」）；修复 R18 已知缺口的本地 lock 情形；一般「借用后移动整本地」（String/Vec）仍不拦（v1 边界）；B14 23/40——2026-12-28

> **状态（B14-R23，2026-12-29 16:4x）**：**B14 第二十三轮**（D413 连续制）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；R9–R11、R14、R16–R20、R23）；call_once/once_get（Option 前置）、OC、ISR/CS、blocking-effect 未做**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GL-04c M1 第七刀：SL-2 本地 lock 强制——修复 P-384 的 lock 情形）
- **checker（`crates/l-hir/src/check.rs`）**：
  - 新字段 `Checker.locked_locals: Vec<u32>`（已被 `spin_lock(&l)` 锁定的**本地** lock 的 LocalId）；`check_block` 进入保存 `guard_depth` + `locked_locals.len()`，离开恢复/truncate（guard 作用域=块；块外 lock 恢复可用）；`check_fn` 重置。
  - `Callee::SpinLock` arm：参数为 `&l`（`Unary { op: Ref, expr: Local(id) }`）时记录 `id`（`&*L` static 无本地 → 不记录）。
  - `HirExprKind::Local(id)`（infer）：`guard_depth > 0 && locked_locals.contains(id)` → **`E-BORROW-CONFLICT`「SL-2：lock 在 SpinGuard 存活期间不可移动/重新使用（先让 guard 离开作用域）」** + help；`return None`。
- **修复 R18 已知缺口（本地 lock 情形）**：
  - `let l: SpinLock<u64> = spin_new(1u64); let g = spin_lock(&l); let l2: SpinLock<u64> = l; ...` → **`--check` 拒**（E-BORROW-CONFLICT + SL-2）；实测（`%TEMP%\b14r23`）；
  - `let g = spin_lock(&l); let r: &SpinLock<u64> = &l; ...`（guard 存活期再借用）→ **拒**（同 SL-2）；
  - 允许：guard 限独立函数 `hold(&l)` 内、**释放后** move：`let r = hold(&l); let l2 = l; let r2 = hold(&l2)` → 1+1=2、`--run` exit 0；块结束 guard drop 后 lock 恢复可用；static `spin_lock(&*L)` 不受影响（无本地记录）。
- **测试更新**：`gl04c_m1_sl2_borrow_move_boundaries`（R18）改为断言 move/borrow 均 `!ok` + E-BORROW-CONFLICT + SL-2（原来「已知缺口」钉住）；保留一般 String「借用后移动整本地」仍 ok（v1 借用检查边界，**非 lock**；交 Lead）；doc 注释更新。
- **仍存在的一般边界（诚实）**：`let r: &String = &x; let y: String = x;`（String/Vec 等「借用后移动整个本地」）当前仍通过——**本次只修本地 lock 情形（SL-2 需要）**，未改一般 borrow 规则（影响面大，须 Lead 决策）。

## 2. 验证
- `const_static` **15 passed**（9 M1 测试）；`l-hir`/`l-borrow`/`l-mir` 测试全通过（15/6/11/…/9 等）；clippy **0**；contract-bi **PASS**（0 fail/1 warn/2 info；block_sha256 `06792994…`）；tests **1980** 不变（改既有测试，无新测试）；evidence OK（**129/1984/6/1978/1980**）；borrow 179；矩阵 129；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）。
- **CI 回填**：B14-R1–R4、R8、R9、R15、R16 → **success**；**R17 `e3221cf6` → completed/success（新确认）；R18 `177a3da8` → completed/success（新确认）**；**R10–R14 → failure（BI 单源漂移，修复前；保留不追溯）**；**R19 `4a9184ed`、R20 `d77c80d6`、R21 `93670eb9` 仍 in_progress（Windows runner 慢）**；R23 本轮 push 触发；R22 docs-only skip；R5–R7 skip；B13 终稿产品轮 32/32 success（R9/R35 att2；att1 保留）。
- **锁/全量门**：`ai-write.lock` 仍 busy（Lead 并行 verify 占锁）→ **全量门未跑；B14-R23 不称 clean**。

## 3. 未做（M1 仍进行中；不关闭 GL-04c）
- **一般 borrow「借用后移动整本地」**（String/Vec 等）：未修（v1 边界；交 Lead）；SL-2 现仅对本地 lock 强制。
- **SL-2 其它形态**：guard 经非 `let` 绑定不追踪；参数 `l: &SpinLock<T>` 不记录（本身不可 move）；`Once` 的类似约束未做。
- **`call_once`/`once_get`**（OC-1..7；S1 `FnRef`+`!is_decl`；S3 序；payload acquire 读）：未实现（**前置：无 Option 语言类型**；待 Lead/task-147 决策）。
- **ISR/CS 交互、blocking-effect、`#[no_alloc]` 拦截**：未实现。
- 单线程 x86_64；无 contention/多核/ARM；不称安全/多核；不关闭 GL-04c；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**代码轮**；改动：`crates/l-hir/src/check.rs`（locked_locals + SL-2 Local 检查 + SpinLock 记录 + 块保存/恢复）、`crates/lanc/tests/const_static.rs`（R18 测试改为断言 SL-2 强制）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（contract-bi 已验 PASS）**。
- 不动 IR-83（OPEN）；矩阵 129 行；borrow 179；R-12 11/11；miscompile 64/64 未变（未跑重）。
- **下一步（B14-R24+）**：回填 R19–R23 CI；`call_once` HIR 检查层（S1 `FnRef`+`!is_decl`；不依赖 Option）或按 Lead 决策 Option/SL-2 一般修复；ISR/CS/`#[no_alloc]`；QEMU/4 O 探针；锁窗口全量门。
