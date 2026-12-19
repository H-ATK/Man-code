# GL-11a 主线 R7（2026-12-19）：编译期断言 `const _: () = assert(cond)`

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R7/40**。台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> 06 §方法 C 目标形态：`const _: () = assert(size_of::<S>() == 24)`（此前标注“设计，未实现”；`const _` 会报重复定义、`assert` 在常量求值里报“函数调用不是常量”）。本轮按该形态补**编译期断言原语**（不造语法、不新增关键字/BI/EBNF）；`size_of`/`align_of` 等布局内建**仍未做**，如实记录。

## 1. 语义（本轮实现）

**写法（复用既有语法，无 EBNF 改动）**
- `const _: () = assert(cond)`：`const _` 是**匿名常量**（可重复、不进入名字表、不可读取、不生成运行期代码）；`()` 单位类型与 `_` 名字在 parser 里本来就可用（`()`→`Type::Tuple([])`；`_` 是 Ident）。
- 命名 unit 常量同样被校验：`const CHECK: () = assert(cond)`（不读也可；lower 校验所有 const 初值）。
- `assert` 仍是**运行期内建 BI-26**（不是新关键字/新内建）：在函数体里行为不变；在 `const`/`static` 初值里进入编译期判定（`HirCallee::Assert` 的常量求值分支）。

**判定**
- `cond` 必须是 `bool`（checker 既有检查：`E-TYPE-MISMATCH`「`assert` 的条件」）；条件由**现有常量表达式方言**求值：整数/浮点/`char`/`bool` 运算与比较、`&&`/`||`/`!`、`const` 引用、`as` 转换、移位/位运算等（与 R1/R2 同一语义/溢出检查）。
- 条件为真 → 通过（不生成任何运行期代码；全零占位不落盘）；
- 条件为假 → **`E-ASSERT-FAILED`**（新诊断码，**100**）：消息 `` `const _` 的编译期断言失败：`assert(条件)` 的条件求值为 false ``（命名常量显示其名；`static` 初值同理），help 指向 `const _: () = assert(cond)`；
- 条件非 bool → checker `E-TYPE-MISMATCH`（`assert` 的条件）；`assert(cond, "msg")` 在常量上下文 → `E-UNSUPPORTED`「编译期 `assert` 只支持 `assert(cond)`（不支持消息参数）」；条件里函数调用/除零等 → `E-UNSUPPORTED`（“初值必须是常量（函数调用不是常量 / 常量表达式除零…）”）；
- 命名常量重复仍 `E-RESOLVE-DUPLICATE`（匿名 `_` 豁免不外溢）；`const _: () = 5i64` → `E-TYPE-MISMATCH`（常量初值）。
- **无运行期代码**：`const _` 不发射 global、读取路径不可达；`--run` 正常返回；`assert` 在函数体内的运行期路径（panic/trap）不变。

**边界（如实）**
- **`size_of` / `align_of` / `offset_of` 等布局内建未实现** → 设计目标 `assert(size_of::<S>() == 24)` 仍不能写；当前编译期断言用于**常量关系**（数组长度/常量配置/开关/算式不变量等）；布局回归仍靠 `l-types` 的 Rust 测试 + clang 交叉验证。
- 编译期 `assert` 不支持消息参数；条件方言 = 常量表达式（不支持嵌套 `match`/调用/字符串等）；
- `assert` 只允许在 `const`/`static` 初值（unit 期望类型）里做编译期判定；在长度位置（`[u8; assert(..)]`）类型不匹配（unit 非整数）；运行期 `assert` 不变。
- **新增诊断码 1 条**：`E-ASSERT-FAILED`（99→**100**：`E-*` 97 + `W-*` 3）；`docs/l2/diagnostics.md`、18 章 §3.0（`scripts/gen-diag-list.ps1` 重生成；脚本 BOM 保留，见 P-15）、AGENTS、`status/manifest.json` 的 `diag_codes` 同步；**无新关键字/属性/内建名/EBNF/样本变更**。

## 2. 实现落点

- `crates/l-frontend/src/diag.rs`：新增 `ASSERT_FAILED = "E-ASSERT-FAILED"` + `codes::ALL` 登记。
- `crates/l-hir/src/resolve.rs`：`const _`（匿名）不进入 `consts`/`const_asts` 名字表、不做重复检查；`HirConst` 仍保留（lower 校验断言）；命名常量重复检查不变。
- `crates/l-mir/src/lower.rs`：
  - `eval_const_expr` 增 `HirCall { callee: HirCallee::Assert, args }` 分支 → `eval_const_assert`（仅 1 个 bool 条件；真 → `GlobalInit::Zero` 占位；假 → 以「编译期断言失败」为前缀的错误）；
  - `const`/`static` 初值校验点：`const_err_is_assert_failure` → `codes::ASSERT_FAILED` + `const_assert_message`（`` `const X`/`static X` 的编译期断言失败：… ``）；其余仍 `E-UNSUPPORTED`；
  - `bad_consts` 记录仍生效（避免读取时重复报）。
- `scripts/gen-diag-list.ps1`：同步“新增 39 条（E-*）+3 W-*”文案（BOM 保留）；18 章 §3.0 由脚本重生成（100 行）。
- `crates/lanc/tests/const_assert.rs`（新，3 测试）：
  1. `const_asserts_compile_and_run`：14 个匿名/命名断言（整数/浮点/char/bool 运算、比较、逻辑、位/移位、`as`、`const` 引用、`FLAG`）`--check` 通过、`--run` 返回 0（证明不生成运行期代码）；
  2. `const_assert_failures_use_dedicated_diagnostic`：4 个失败例（字面量假、`const` 引用假、命名 `const CHECK` 假、第二个断言假）→ exit 1、`E-ASSERT-FAILED`、消息含 const 名与「编译期断言失败」、**不是** `E-UNSUPPORTED`；
  3. `const_assert_boundaries_are_checked`：7 个边界（非 bool 条件、`0i64` 条件、消息参数、条件函数调用、除零、unit 初值类型错、命名常量重复）→ 对应 `E-TYPE-MISMATCH`/`E-UNSUPPORTED`/`E-RESOLVE-DUPLICATE`。

## 3. 验证

- 定向（2026-12-19 11:3x–11:40）：`cargo test -p lanc --test const_assert` → **3/3 通过**；`cargo test -p l-frontend` → **66 passed**（含 `contract` 码表 ↔ docs 双向、`grammar_contract`、关键字 27 不变）；`checks` 363 + 1 ignored + 8 个 const 系（`const_assert` 3、`const_enum` 3、`const_static` 6、`const_nested_read` 3、`const_len_expr` 3、`const_array_len` 3、`const_eval_ops` 3、`const_eval_float_cast` 3）= **390 passed / 0 failed / 1 ignored**（9 result 行）；`clippy -p l-frontend -p l-hir -p l-mir -p lanc --all-targets -- -D warnings` → **0**。
  - 如实记录：precheck 第一次误把 `grammar_contract` 写成 `-p lanc --test`（它实际在 `l-frontend`）→ 该次只有 `l-frontend` 66 跑完；改正后跑 `checks`+const 系（390/1 ignored），即上列结果。
- **官方本地全量门**（2026-12-19 11:40–11:50；main `6b914b1`（修复 AI 续期窗口 273，DAP `next` 越过调用）+ R7 改动；默认 target、串行、无并发全量门）：**exit 0 / 1384 passed / 0 failed / 6 ignored / 102 result 行 / 611.3s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 + H1 fuzz 1；**门后孤儿 0**（无 `a.out`/`lanc`/`qemu` 残留；temp `a.out` 0）。
  - **并发窗口如实记录**：门启动时修复 AI 273 仍是 WIP（`dap.rs`/`tests/dap.rs` 已于 11:34 写完、未提交；门编译含其 `dap 41→42`、`bin 59→60`）；门运行中 273 提交为 `6b914b1`。核对：273 提交前后 `dap.rs`/`tests/dap.rs` 的 SHA-256 未变（`99FA801C…`/`CCB256F5…`），即门编译内容 = 273 提交内容；R7 提交 `89e044a` 在其之上，最终树与门树一致。
  - **1384 = R6 1379 + 修复 AI 273（`dap 41→42`、`bin 59→60`，+2）+ R7 3**（`const_assert` 新测试二进制；其余 const 系计数不变）。
- **CI**：R6 CI `50438014326` **completed/success**；修复 AI 273 CI 写稿时未触发/待核对；R7 推送后触发（HEAD 为本轮状态提交；写稿时 pending；R8 核对回填）。
- **孤儿清理/提交**：**门后孤儿 0**（清理前后候选：仅 DSH 自身进程；未杀任何测试进程；temp `a.out` 0）；提交 **`89e044a`**（feature/docs：代码+测试+新码 100+18/码表/AGENTS/手册/P-23/scripts+05/06/08/17/18/22/三环镜像）；状态提交（本证据/台账/21/交接/HANDOFF/manifest + hash 回填）见 `git log`。

## 4. 下一步（R8 主线继续）

- **R8：位域/寄存器布局**（先核对 05/08/12/22 设计：`#[repr(...)]`/位域语法/`Volatile`/`Mmio`/`size_of`/`offset_of`；`size_of`/`align_of`/`offset_of` 很可能要先补，让 `const _: () = assert(size_of::<S>() == N)` 真正可写）；
- 之后 R9–R10 位域/寄存器、R11 `const fn`/fuel、R12 GL-11a 收口审计；再 P0 GAP-03/07/25 → GL-11b/c/d → GL-11f–k → GL-08/09/10/手册/契约。
- 边界：Gate-L 未过、无发布；GAP-28 🟡；P0 GAP-03/07/25。
- 证据/台账：本文件、`docs/l9.5/mainline-40-rounds-2026-12-19.md`、21 §257；`HANDOFF.md`、`status/manifest.json`、`KNOWN_PITFALLS.md` P-23。
