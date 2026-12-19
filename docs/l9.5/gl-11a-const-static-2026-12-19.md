# GL-11a 首刀（主线）：`const` 可读（标量/单层聚合）+ `static` 聚合初始化 + `static` 初值类型检查（2026-12-19）

> 用户 2026-12-19 指示：**本窗口推主线**（编译语言新特性、GL-11 / 1.0）；**`Man语言开发\规划清单\Man语言-待修清单.md` §3.2 由另一 AI 修**；主线未做完的能力/缺口登记到待修清单，不自己修待修清单项。
> 本轮是非自动轮次的主线轮；自动轮次账本保持第 263 轮收口状态（121/130），不占用自动轮次额度。
> 目标：GL-11a（GAP-28，当前 1.0 必过）的第一刀——设计 §5.7.3 的最小步骤 1/2 与 `static` 聚合初始化。

## 1. 背景（开工时实测）

- `const` 是"能声明、能检查初值、但不能在 `let`/表达式里正常使用"的半成品：
  - `const N: i64 = 5; let x: i64 = N` → `--check` 报 `E-UNSUPPORTED`（`x` 的初始值无法降级到 MIR；`check.rs` 的 `Const` 分支返回 `None`，`lower_expr` 返回 `None`）。
- `static` 初值只支持 `[0; N]`/整数零/标量整数/bool；数组/结构体/非零重复/嵌套都报 `E-UNSUPPORTED`（`static` 的初值必须是常量）。
- `static X: i64 = true` 能过 `--check`（`static` 初值根本没做类型检查）→ 属"语义层接受、codegen 拒绝"形状的 P0 风险。
- `[0; 8]` 这种没有后缀的重复数组在期望 `[u8; 8]` 下类型推断不落位（`Repeat` 分支不看 `expected`）→ 会默认 `i32` 再报类型不符。

## 2. 做法（当前实现）

### 2.1 `const` 可读（标量 + 单层聚合）

- `check.rs`：`Checker` 增加 `const_tys: Vec<TyId>`（下标 = `ConstId`，来自 `hir.consts[].ty`）；`HirExprKind::Const(id)` 返回声明类型（`LibConst` 仍 `None`，等库签名）。
- `lower.rs`：
  - `const` 初始值求值器 `eval_const_expr(expr, expected_ty, types, consts, stack)`：支持
    整数/浮点/布尔/字符字面量、`const` 引用（带循环引用检测/深度上限）、数组字面量、`[v; N]`、结构体构造 `S(..)`（字段表来自 `struct_def`），可任意嵌套；
    支持把常量值压成 `zeroinitializer`（`[0; N]`、`[false; N]`、全零嵌套等）。
  - 函数体里读 `const`（`HirExprKind::Const`）→ `lower_const`：标量 → `Rvalue::Const`；单层聚合（数组元素/结构体字段均为标量，含 `Zero`）→ `Rvalue::Aggregate`（字段为常量操作数）。**嵌套聚合的读取**暂不支持（`E-UNSUPPORTED`），静态初值仍支持嵌套。

### 2.2 `static` 聚合初始化（`GlobalInit` 扩展）

- `l-mir/mir.rs`：`GlobalInit` 从 `Zero/Int/Bool` 扩为
  `Zero | Int(u64) | Bool(bool) | Char(char) | Float(f64) | Aggregate(Vec<GlobalInit>)`；
  聚合字段/元素按声明顺序，类型由 `MirGlobal::ty` 给出。
- `lower.rs`：所有 `static`/`static mut` 初值统一走 `eval_const_expr`（与 `const` 同一求值器）：
  支持数组字面量、`[v; N]`（非零重复展开为 `Aggregate`；全零仍 `Zero`）、结构体构造 `S(..)`、嵌套数组/结构、`const` 引用；`Int 0` 对指针/原子/浮点类型仍保留 `Zero`（兼容既有 `static mut P: *mut u8 = 0` / `static mut A: AtomicU64 = 0`）。
  不支持的初始值报 `E-UNSUPPORTED`（`static` 名字 + 原因）。
- `l-codegen-llvm/emit.rs`：`global_init_text(types, ty, init)` 递归生成 LLVM 常量：
  数组 `[T v, ...]`；结构体 `{ T v, ... }` / packed `<{ ... }>`；标量用 `int_const`/`float_const`/char 码位/bool 1/0；`Zero` 保持 `zeroinitializer`。
  不再只发 `Zero/Int/Bool` 三种。

### 2.3 类型检查补齐

- `check.rs` 末尾新增 `static`/`static mut` 初值检查：对每个 static `infer(&mut init, Some(ty))` + `expect(..., "static 初值")`；`static X: i64 = true` 现在报 `E-TYPE-MISMATCH`。
- `check.rs` 的 `Repeat` 推断：当 `expected` 是 `[T; N]` 且 `N == count` 时按元素类型 `T` 推断重复值（如 `static A: [u8; 8] = [0; 8]` 的 `0` 落位成 `u8`）。

## 3. 语义边界（如实）

**支持（本轮新增）**
- `const` 读：整数（任意整数宽度/符号）、浮点（f32/f64）、`bool`、`char` 的常量；数组/结构体常量（元素/字段为标量，单层）。
- `const` 初值：字面量、`const` 引用（允许前向引用；循环引用报错）、数组字面量、`[v; N]`、结构体构造（可嵌套）、全零聚合。
- `static`/`static mut` 初值：标量、数组、结构体、嵌套数组/结构体、非零重复、`const` 引用、`Zero`；类型检查。
- `static` 的 `#[used]`/`#[repr(align(N))]`/`#[link_section]`/`Sync` 检查/`CriticalSection`/`Cap` 禁止/`static mut` `unsafe` 访问等既有规则不变。

**不支持（已登记待修清单；GAP-28 未关闭）**
- 常量表达式里的算术/位运算/负号/类型转换/比较（`2i64 + 3i64` 等）→ `E-UNSUPPORTED`；`const` 负数字面量同理。
- `const` 作数组长度（`[T; N]` 的 N 仍只吃整数字面量）。
- 嵌套聚合的 `const` 在函数体里读取（静态初值支持嵌套）。
- 枚举值、字符串、`static` 地址/指针（非零）、函数指针作为 `const`/`static` 初值。
- `LibConst`（库常量）仍无类型；`const fn`/fuel/常量折叠/`const` 泛型/位域/编译期断言未做。
- `static` 初值类型检查对整数→指针/原子/浮点只放行零值（非零仍 `E-UNSUPPORTED`）；`static` 初值里的函数调用仍报 `E-UNSUPPORTED`（如 `shared_new`）。
- 二元/一元表达式的字面量期望类型传播仍是既有缺口（`const N: i64 = 2 + 3` 会因 2/3 默认 i32 先报 `E-TYPE-MISMATCH`）；已登记待修清单。

**不变量/边界**
- 无新关键字、无新属性、无新内建名、无新诊断码（仍 99）；无 EBNF 变更；语义/诊断改动只在 `l-hir`/`l-mir`/`l-codegen-llvm`。
- `static`/`const` 初值不能含 `CriticalSection`/`Cap`（既有 resolve 检查不变）；`static` 名字在表达式里仍是地址（`*mut/*const T`），本轮不改。

## 4. 实现落点

- `crates/l-hir/src/check.rs`：`Checker::const_tys`；`infer_inner` 的 `Const`；`Repeat` 期望类型；`static` 初值类型检查。
- `crates/l-mir/src/mir.rs`：`GlobalInit` 扩展。
- `crates/l-mir/src/lower.rs`：`eval_const_expr`/`const_init_is_zero`（自由函数）；`FnBuilder::consts`；`lower_const`/`const_value_rvalue`/`const_scalar`；`static` 初值统一求值；`Const` 分支降级。
- `crates/l-codegen-llvm/src/emit.rs`：`global_init_text`（递归常量初始化）。
- `crates/lanc/tests/const_static.rs`（新，6 测试）：运行级 + IR 级 + 类型检查/循环引用/非恒定初值/边界负例。
- 规范：`05 §3.4`、`08 §5.7/§7.7/§8.2/§8.3/§9`、`17 §3.7.1`、`22 GAP-28`、`21 §250`、`三环清单` GL-11a、手册 `§2.7`（并重建桌面 HTML）；`AGENTS.md` 旧"static 只能零初始化"备注更新 + 新增「双 AI 协作」节；`KNOWN_PITFALLS.md` P-18 补第 264 轮缓解（修复 AI 的 `run_built`）。
- **待修清单**（用户 2026-12-19 简化规则：同仓库/同路径、不拆 worktree）：**GL-11a 需修复项已直接写入原 `Man语言开发\规划清单\Man语言-待修清单.md` §3.2「GL-11a 首刀遗留」**（写前抢 `Man本地文件\ai-write.lock`）；**主线继续项只在 §6（不写待修清单）**；不改既有待修项。
- **协作/合并**：按用户 2026-12-19 指示，在 `feature/gate-l` worktree 收口提交后合并回 `main`，删除 worktree，回原目录继续；共享文件写前抢锁；未跑 `github-sync.ps1`、未 `git add -A`。

## 5. 验证

- 新增测试：`cargo test -p lanc --test const_static` → **6/6 通过**（2026-12-19 首次独立验证）。
- 全量测试（隔离 `CARGO_TARGET_DIR`/`TEMP`，`cargo test --workspace`，92 result 行）：**1340 passed / 0 failed / 6 ignored**；`checks` 363 passed + 1 ignored / 159.25s；conformance 13；`const_static` 6/6；无失败。
- 本地质量门（`scripts\check.cmd`，worktree `feature/gate-l`，串行、隔离 target/TEMP）：见 §5.1（收口回填）。
- CI/发布：`0695dfe` push 后 `release` run `50421074010` **success**；`ci` run `50421074068` 见 §5.1。

### 5.1 收口回填（本地门 / CI / 合并）

- **官方本地门**（worktree `feature/gate-l`，base `0695dfe`+`cb0adee`；`CARGO_TARGET_DIR`/TEMP 隔离、串行、无并发全量门）：**exit 0 / 1342 passed / 0 failed / 6 ignored / 94 result 行 / 414.1s / `QUALITY GATE PASSED`**；`cargo fmt --check` 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 passed（4.17s）；H1 fuzz 1 passed（1.92s）；**门后孤儿 0**（无 `a.out`/`lanc`/`qemu`/`cargo` 残留；仅 DSH 自身进程）。
- **合并 `9f90d78`（修复 AI 第 265 轮，`test_cmd` 18→19）后**：本地定向 `test_cmd` 19/19 + `const_static` 6/6 + `cargo fmt --all -- --check` 0；**本地合并后全量门未重跑**；**合并后全量 1343 通过（已确认，2026-12-19 09:2x 核对）**：合并提交 `d1c2f3d` 的 CI run `50423102495` **completed/success**（Windows `Tests` step success `01:11:27Z→01:17:12Z` + Ubuntu success；1343 = 合并前官方门 1342 + 265 新增 `test_cmd` 1 项，本地 `test_cmd` 19/19 已验）。
- **CI**：`0695dfe` → CI run `50421074068` **success**（Windows Tests 00:53:42→00:58:47Z；Ubuntu 绿）；release run `50421074010` **success**；`cb0adee` CI run `50421194701` **success**、release `50421194703` **success**；`9f90d78` CI run `50422706050` **success**、release `50422706154` **success**；**`d1c2f3d` CI run `50423102495` completed/success**（Windows Tests success + Ubuntu success）；`0fbf140`（审计文档）CI run `50423489862`：Ubuntu success、Windows `Tests` success（run 收尾中）。
- **合并/清理**：`feature/gate-l` → `main` 合并；`Man语言开发-mainline` worktree 删除；后续回原目录 `Man语言开发` 继续；旧 `HANDOFF.md`（387 行）归档 `Man本地文件\HANDOFF-archive-20261219.md`，新稿只保留当前；**修复 AI 266 WIP**（`check.rs`/`lower.rs`/`const_static_repair.rs`/`repair-266-*`，未提交）。

## 6. GL-11a 后续

### 6.1 需修复项（已直接写入 `Man语言开发\规划清单\Man语言-待修清单.md` §3.2「GL-11a 首刀遗留」；修复 AI 可认领）

- 二元/一元表达式的字面量期望类型传播：`let x: i64 = 2 + 3`、`const N: i64 = 2 + 3` 的 `2`/`3` 仍先落 `i32` → `E-TYPE-MISMATCH`（`let x: i64 = N + 1` 可过）。
- `const`/`static` 初值在 `infer` 返回 `None` 时 `expect` 被跳过：`static B: bool = 0` 在 check 放过、lower 才报 `E-UNSUPPORTED`（应为 `E-TYPE-MISMATCH`）；`const B: bool = 0` 未读时 `--check` 通过；`static X: i64 = true` 已修——D35/G-08-1 残留面。
- 未读 `const` 初值不校验：`const N: i64 = foo()`、`const N: i64 = 2i64 + 3i64` 未读时 `--check` 通过（读/用于 static 才 `E-UNSUPPORTED`）；是否在声明处统一求值/常量性校验待定，至少给一致诊断。

### 6.2 主线自己继续（留在本 evidence；不写入待修清单）

- **R1（2026-12-19，主线 40 轮 R1）已完成**：整数 `+ - * / % & | ^ << >>`、比较、一元 `-`；`bool` 短路 `&&`/`||`/`!`/`==`；`char` 比较（见 `docs/l9.5/gl-11a-const-eval-ops-2026-12-19.md`）。
- **仍缺（R2+）**：浮点常量运算/比较/负号、`as` 类型转换；`const` 作数组长度；嵌套聚合 `const` 读（静态初值已支持嵌套）。
- 枚举/字符串/非零指针/函数指针/其它 `static` 地址作为 `const`/`static` 初值；`LibConst`。
- `const fn`/fuel/常量折叠/const 泛型/位域/寄存器布局/编译期断言/受限编译期代码生成/编译期·单态化·代码体积预算；GAP-28 仍未关闭。
- （原文列为"二元/一元表达式的字面量期望类型落位"的推断缺口，按用户 2026-12-19 指示归入 **§6.1 需修复项 → 待修清单**，主线不再重复跟踪。）

> 诚实口径：本轮只是 GL-11a 首刀；**Gate-L 未过、无发布**；P0 仍为 GAP-03/07/25；GAP-28 记为 🟡 部分。测试数量/门禁/CI 以 `status/manifest.json` 与 `HANDOFF.md` 为准（收口已回填 §5.1）。
