# GL-11a 主线 R8（2026-12-19）：布局内建 `size_of::<T>()` / `align_of::<T>()` / `offset_of(T, field)`

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R8/40**。台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> 06 §3.3.6 设计（`size_of::<Point>()` / `align_of::<Point>()` / `offset_of(Point, y)`，此前“L 管线未实现”）；03 BI-12/13/14；01 “布局只准 `l-types` 计算；`size_of/align_of/offset_of` 走同一函数”；R7 的 06 方法 C 目标形态 `const _: () = assert(size_of::<S>() == 24)` 正缺这三个内建。

## 1. 语义（本轮实现）

**形式（复用上下文内建词；不新增关键字/BI 编号/诊断码）**
- `size_of::<T>()`（BI-12）、`align_of::<T>()`（BI-13）：`::<` turbofish 只对这两个名字识别（parser `LayoutExpr`；EBNF 第 65 条）；结果类型 **`usize`**、编译期常量；
- `offset_of(T, field)`（BI-14）：第一个参数是**类型**、第二个是字段名（`field` 为 `Ident`），结果 `usize`、编译期常量；
- **唯一值来源**：`crates/l-types::TypeTable::layout_of`（size/align）与 `field_by_name`（offset）——不另算、不硬编码；`#[repr(packed)]`/`#[repr(align(N))]`/数组/指针/枚举/内建泛型（`Option`）均走同一布局；
- 旧写法 `size_of(T)` 仍是 `E-RESOLVE-UNDEFINED`（设计形式是 `size_of::<T>()`）。

**可用位置（已实现）**
- `const` 初值：`const SZ: usize = size_of::<Point>()`、`const OFF: usize = offset_of(Mixed, c)`；
- `static mut` 初值：`static mut G_SZ: usize = size_of::<Mixed>()`（读取按既有 `static mut` 指针规则 `*G_SZ`）；
- 编译期断言（R7 目标形态）：`const _: () = assert(size_of::<Point>() == 16)`、`assert(align_of::<Point>() == 8)`、`assert(offset_of(Mixed, b) == 8)`；
- 运行期表达式：`let n: usize = size_of::<Mixed>()`、`if offset_of(Point, y) != 8 { ... }`、传参/算术；与 `usize` 变量或**无后缀整数字面量**比较/运算（如 `size_of::<Point>() != 16`、`offset_of(...) + offset_of(...) != 36`）可用（字面量按 lhs 期望落位）。

**边界（如实）**
- **数组长度/长度上下文暂不支持**：`[u8; size_of::<Point>()]` 与 `const N: usize = size_of::<Point>(); struct Buf { d: [u8; N] }` → `E-UNSUPPORTED`「布局内建（size_of/align_of/offset_of）暂不能用于数组长度/长度上下文（后续轮）」。原因：R3/R4 的长度在 resolve 期求值，而布局在 struct 字段填充/前向引用重算后才稳定；需 R9 做“长度解析顺序/延迟求值”后再接（不能给错长度）；
- `offset_of`：只接受**结构体直接字段**（不接枚举/元组/嵌套路径/数组下标）；非结构体 → `E-TYPE-MISMATCH`「`offset_of` 的第一个参数必须是结构体类型」；无此字段 → `E-FIELD-UNKNOWN`「结构体没有字段 `…`（`offset_of`）」；
- `Format` 没有布局且**不可命名为类型**：`size_of::<Format>()` 当前在 resolve 就报 `E-TYPE-UNKNOWN`（checker/lower 仍保留 `Format` 守卫，等 Format 可命名时生效）；`str` 有胖指针布局（16），按 `layout_of` 返回；
- 类型不匹配：`const BAD: i64 = size_of::<i64>()` → `E-TYPE-MISMATCH`（常量初值 usize vs i64）；布局断言假 → `E-ASSERT-FAILED`；
- 语法残缺：`size_of::<i64>`（缺 `()`）、`offset_of(Point)`（缺 `, field`）→ `E-PARSE-TOKEN`（expect 报错）；
- **无新诊断码**（仍 100：E-* 97 + W-* 3）、**无新关键字**、**BI 数量仍 28**（BI-12/13/14 原已登记，本轮真正实现）；**EBNF 64→65 条**（`LayoutExpr`）；05 §4.1.1 回填同步；样本 G-S-31..34；`grammar_contract` 的 `CONTEXT_WORDS` 增 `size_of`/`align_of`/`offset_of`（上下文内建词，不是 lexer 关键字）。

## 2. 实现落点

- `crates/l-frontend/src/ast.rs`：`LayoutKind { SizeOf, AlignOf, OffsetOf }` + `Expr::Layout { kind, ty: Type, field: Option<String>, span }`（`Expr::span()` 同步）。
- `crates/l-frontend/src/parser.rs`：primary Ident 分支新增 `size_of::<T>()`/`align_of::<T>()`（`::` 后紧跟 `<` 才走内建；否则仍走 `Variant` 路径）与 `offset_of(Type, field)`（首参按 `parse_type`）；残缺语法给 `E-PARSE-TOKEN`。
- `crates/l-frontend/src/dump.rs`：打印 `size_of::<T>()` / `align_of::<T>()` / `offset_of(T, field)`（`lanc doc` 同源）。
- `crates/l-hir/src/hir.rs`：`HirExprKind::Layout { kind, ty: TyId, field }`；`resolve.rs`：`lower_type` 定目标类型；长度上下文（`infer_len_expr_ty`/`eval_len_value`）显式返回「布局内建暂不能用于数组长度/长度上下文（后续轮）」（`E-UNSUPPORTED`）。
- `crates/l-hir/src/check.rs`：`Layout` 恒为 `usize`；`offset_of` 校验结构体/字段（`E-TYPE-MISMATCH`/`E-FIELD-UNKNOWN`）；`Format` 守卫（`E-UNSUPPORTED`，当前 Format 不可命名）。
- `crates/l-mir/src/lower.rs`：`const_layout_value`（SizeOf/AlignOf→`layout_of`；OffsetOf→`field_by_name`；`Format` 拒绝）；`eval_const_expr` → `GlobalInit::Int`；`lower_expr` → `Rvalue::Const(ConstValue::Int)`（`usize`）。
- `crates/lanc/src/audit.rs`：`HirExprKind::Layout` 作为叶子（无子表达式）。
- 文法/契约：`docs/spec/man-grammar.ebnf`（`Primary` 增 `LayoutExpr`；新规则 1 条 → 65）；05 §4.1.1 逐字同步（`grammar_contract`）；`grammar-samples.json` G-S-31..34（3 正 + 1 反）；`crates/l-frontend/tests/grammar_contract.rs` 的 `CONTEXT_WORDS`。
- 新 `crates/lanc/tests/layout_builtins.rs`（3 测试）：
  1. `layout_builtins_const_and_asserts_run`：`Point`（16/8；offset x=0,y=8）、`Mixed{u8,u64,u32,u8}`（24/8；0/8/16/20）、`#[repr(packed)]`（9/1；0/1）、`#[repr(align(16))]`（16/16）、`[u64;3]`、`[u8;3]`、`*mut u8`、`Option<i64>`（16/8）、unit 枚举（4/4）、`()`（0）；24 个 `const _: () = assert(...)`（含 `size_of::<Point>() * 2 == 32`）；`--check` + `--run` 返回 0；
  2. `layout_builtins_runtime_and_static_run`：函数内 `size_of`/`align_of`/`offset_of`、`usize` 变量/无后缀字面量比较、传参/算术、`static mut` 初值 + `*G_*` 读；`--run` 0；
  3. `layout_builtin_boundaries_are_diagnostics`：11 个负例（未知字段、枚举/整数 `offset_of`、`Format` 不可命名、未知类型、常量类型错、布局断言假→`E-ASSERT-FAILED`、数组长度 `size_of`、`const N=size_of` 作长度、缺 `()`、缺 `,`）。

## 3. 验证

- 定向（2026-12-19 11:5x–12:0x）：`cargo test -p lanc --test layout_builtins` → **3/3 通过**；`cargo test -p l-frontend --test grammar_contract --test contract` → **4/4 + 6/6 通过**（`LayoutExpr` 闭包/样本/05 同步；码表 100 双向、关键字 27）；`l-frontend` 全量 66 passed。
- precheck（2026-12-19 11:55–11:59，182.6s）：`l-frontend` **66 passed**（含 grammar_contract 4/4、contract 6/6）；`checks` 363 passed + 1 ignored + 9 个 const/layout 系（`layout_builtins` 3、`const_assert` 3、`const_enum` 3、`const_static` 6、`const_nested_read` 3、`const_len_expr` 3、`const_array_len` 3、`const_eval_ops` 3、`const_eval_float_cast` 3）= **393 passed / 0 failed / 1 ignored**；`clippy -p l-frontend -p l-hir -p l-mir -p lanc --all-targets -- -D warnings` → **0**；合计 **459 passed / 1 ignored**（18 result 行）。
- **官方本地全量门**（2026-12-19 12:00–12:08；main `9aa15f9` + R8 改动（门启动时修复 AI 274 尚未提交）；默认 target、串行、无并发全量门）：**exit 0 / 1389 passed / 0 failed / 6 ignored / 103 result 行 / 438.5s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 + H1 fuzz 1；**门后孤儿 0**（无 `a.out`/`lanc`/`qemu` 残留；temp `a.out` 0）。
  - **并发窗口如实记录**：门 12:00 启动；修复 AI 续期窗口 274 在 12:05 提交 `0cdb580`（`-g` 调试类型：fn 指针 / 指向数组的引用·指针；`emit.rs` debug 发射 + `dap.rs`；`dap 42→44`、`bin 60→61`，+3 tests）。门内**晚编译**的 `dap` 测试二进制编入其 +2（42→44，故 **1389 = 1387 + 2**），其 `bin` +1（60→61）未编入门（bin 在门早期已编译为 60）。
  - R8 自身 3 项（`layout_builtins`）与 R8 全部改动在门内；**最终树 = `0cdb580`（274）+ R8 `32a4d77`，全仓 1390 = 1387 + 274 3**；最终树由 R8 CI 验证（R9 可复跑门复核）。
- **CI**：R7 CI `50440025701` **completed/success**（release `50440025722` success）；修复 AI 273 CI `50439617482` success；274 CI 推送后触发（待核对）；R8 推送后触发（HEAD 为本轮状态提交；写稿时 pending；R9 核对回填）。
- **孤儿清理/提交**：**门后孤儿 0**（清理前后候选：仅 DSH 自身进程；未杀任何测试进程；temp `a.out` 0）；提交 **`32a4d77`**（feature/docs：代码+测试+EBNF/样本/05 同步+03/05/06/08/17/22/三环镜像+P-24+手册）；状态提交（本证据/台账/21/交接/HANDOFF/manifest + hash 回填）见 `git log`（在修复 AI 274 `0cdb580` 之上）。

## 4. 下一步（R9 主线继续）

- **R9**：布局内建进**数组长度/长度上下文**（`[u8; size_of::<S>()]`、`const N: usize = size_of::<S>(); [u8; N]`）——需解决 resolve 期布局稳定/前向引用（可考虑把长度解析延后/两遍重算）；顺带补 `#[repr(C)]`/`packed`/`align`/`offset_of` 的寄存器布局证据与交叉验证；
- R10 位域（字段级位宽；需先定语法/布局/读写语义——设计文档尚无细则，先核对 05/06/12/D88 再定最小可用形态，或改做 `const` 泛型/寄存器布局收口）；
- R11 `const fn`/fuel；R12 GL-11a 收口审计；再 P0 GAP-03/07/25 → GL-11b/c/d → GL-11f–k → GL-08/09/10/手册/契约。
- 边界：Gate-L 未过、无发布；GAP-28 🟡；P0 GAP-03/07/25；诊断码 100。
- 证据/台账：本文件、`docs/l9.5/mainline-40-rounds-2026-12-19.md`、21 §258；`HANDOFF.md`、`status/manifest.json`、`KNOWN_PITFALLS.md` P-24。
