# GL-11a 主线 R4（2026-12-19）：长度位置常量表达式（`[T; N + 1]`、`[v; LEN * 2]`）

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R4/40**。台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> R3 `60c7b78` 已支持 `[T; CONST]`/`[v; CONST]` 的**顶层 const 名**（`[u8; LEN]`）；本轮按 08 §5.7.3 第 3 步“先支持顶层 const 名，再做常量表达式”补**表达式**：`[u8; N + 1]`、`[u8; 1 << 4]`、`[v; LEN * 2]`、`(N + 1) * 2`、`(B as usize) + 2` 等。

## 1. 语义（本轮实现）

**语法**
- 数组长度 `[T; Expr]` 与重复次数 `[v; Expr]` 现在都直接解析**表达式**（`Expr` 全语法：二元/一元/括号/`as`/常量引用…）。
- AST：`Type::Array { elem, len: Box<Expr> }`、`Expr::Repeat { value, count: Box<Expr> }`；R3 的 `ConstArg{Lit,Name}` 移除；`dump` / `lanc doc` 用表达式打印器输出。
- EBNF：`ArrayType = "[" Type ";" Expr "]"`；`ArrayExpr` 重复分支 `"[" Expr ";" Expr "]"`；样本 G-S-27..30；05 §4.1.1 回填同步。
- 不完整表达式（`[u8; 2 +]`）在 parser 报 `E-PARSE-EXPR`/`E-PARSE-TOKEN`（不会静默成 `[T; 0]`）。

**类型/求值规则（resolve 阶段提前求值，写进 `TyData::Array` → 布局/MIR/codegen 零改动）**
- 求值语义与 R1/R3 **共用** `l_types::const_eval::int_binop`（溢出/无符号下溢/除零/`MIN÷-1`/移位越界/回绕一致）。
- 支持：
  - 整数字面量（带后缀按后缀；**无后缀在长度上下文默认 i64**——不同于普通表达式的 i32；R4 记录并测试）；
  - 顶层 `const` 引用（含前向引用/引用链；声明类型为整数/bool/char）；
  - 括号、一元 `-`（整数、按位宽回绕）、`!`（bool）；
  - 整数 `+ - * / % & | ^ << >>`；二元算术/位/移位从**已知的整数侧**传播类型（`[u8; 1 + N]` 中 `1` 按 `N` 的类型；`N + 1i64` 类型不一致 → `E-TYPE-MISMATCH`）；
  - `as` → 整数：源可为整数（截断/符号/零扩展）、bool（`true as usize`→1）、char（`'A' as usize`→65）；`as` 源若为无后缀整数按 i64；
  - 布尔值可用于 `as` 源：`!false as usize`、`(B as usize) + 2`（`const B: bool = true`）；字符常量 `(C as usize) - 60`；
  - 整数结果可为任意整数类型（i8..u64/isize/usize）；非负；0 允许；`usize/isize` 位宽跟随目标。
- 长度/次数表达式结果必须是整数：
  - bool/char/浮点/结构体等结果 → `E-TYPE-MISMATCH`「数组长度表达式的结果必须是整数（实际是 bool/char/f64/…）」；
  - 算术/位运算出现 bool/char 操作数 → `E-TYPE-MISMATCH`「算术/位运算的操作数必须是整数（实际是 bool）」；
  - 整数混合类型（`usize + i64`）→ `E-TYPE-MISMATCH`「整数运算两侧类型不一致（需要显式 `as` 转换）」；
  - 有符号负值（`2 - 5`、`K - 10`）→ `E-TYPE-MISMATCH`「数组长度不能为负：表达式求值为 -3」；
  - 溢出/除零/移位越界/循环引用/暂不支持初值 → `E-UNSUPPORTED`（消息保留「常量表达式溢出/除零/移位量越界」等）；
  - 未定义 const 名（表达式里任何 Path 位置）→ `E-RESOLVE-UNDEFINED`「找不到名字 `NOPE`」。
- **仍不支持（R4 边界，如实记录）**：
  - **比较/逻辑运算求值**：`[u8; 1 == 1]` 直接结果是 bool → 类型错误；`[u8; (1 < 2) as usize]` 报 `E-UNSUPPORTED`「不支持比较/逻辑运算」；`const B: bool = 1 < 2; [u8; B as usize]` 同样暂不支持（bool 常量只支持字面量/`!`/常量引用链）。留后续常量求值方言扩展。
  - 浮点常量参与长度（`1.5`、`1 + 1.5` 实数结果 → 类型错误；`as` 到整数亦不走浮点）；
  - 函数调用/聚合/字符串/指针/非标量 `as` 目标；
  - `[T; CONST]` 的 const 泛型、库常量（`use lib::N`）。
- **R3 消息细化**（R4 统一成“表达式”措辞；R3 证据保留当轮记录）：
  - bool/f64 直接当长度：`数组长度常量 X 的类型必须是整数（实际是 …）` → `数组长度表达式的结果必须是整数（实际是 …）`；
  - 负值：`…常量 N 的值是 -3` → `…表达式求值为 -3`；
  - R3 的 `[u8; 2 + 3]` / `[0u8; 1 + 1]` 旧负例（当时是 R4 边界）在 R4 变为正例。
- **已知非 R4 限制**：`[[0u8; 2]; 3]` 这类“重复值本身是数组”仍是 v1 既有边界（`[v; N]` 的 v 只支持常量标量初值）；嵌套数组用元素字面量/多个内层重复写（测试覆盖）。

## 2. 实现落点

- `crates/l-frontend/src/ast.rs`：`ConstArg` 移除；`Type::Array.len: Box<Expr>`、`Expr::Repeat.count: Box<Expr>`。
- `crates/l-frontend/src/parser.rs`：`[T;` 与 `[v;` 后用 `parse_expr()` 解析长度/次数；不再有“必须是整数字面量/常量名”的专用分支。
- `crates/l-frontend/src/dump.rs`、`crates/lanc/src/doc.rs`：用 `dump::expr` 输出长度/次数表达式。
- `crates/l-hir/src/resolve.rs`：
  - `LenTy` 增 `Other(String)`（非整数类型名）；新 `LenExprErr {Type, Unsupported}`、`len_ty_name`；
  - `check_len_names`（预走表达式收集未定义 const → `E-RESOLVE-UNDEFINED`）；
  - `infer_len_expr_ty`（长度上下文类型推断：无后缀整数默认 i64、二元从已知整数侧传播、混合类型报错、比较/逻辑结果 bool、浮点/非整数 → `Other`、cast 目标决定类型）；
  - `resolve_const_len_expr`（类型检查 → 求值 → 非负检查 → 返回 u64；统一错误映射）；
  - `eval_len_value` 去掉 `const_name` 参数并统一报错；`Path`/`Cast`/`Unary`/`Binary` 复用 R3 语义；cast 源类型改用 `infer_len_expr_ty`；
  - `lower_type` 的 Array 与 `resolve_expr` 的 Repeat 改调 `resolve_const_len_expr`。
- **不新增**诊断码（仍 99）、关键字、属性、内建名；`l-mir`/`l-codegen-llvm`/`l-borrow`/`l-types` 代码本轮未改（共享求值器沿用 R3）。
- 测试边界更新：
  - R3 `crates/lanc/tests/const_array_len.rs`：更新 3 条消息（bool/f64/负值），删除 2 条“长度/次数写表达式 → parse 错”的旧负例（R4 已支持，移入 R4 正例）；
  - R4 新 `crates/lanc/tests/const_len_expr.rs`（3 测试，22 个负例）。

## 3. 测试

- 新 `crates/lanc/tests/const_len_expr.rs`（3 测试）：
  1. `const_len_exprs_run`：局部数组/重复的内联表达式（`2+3`、`1<<3`、`N+1`、`N*2+1`、`(N+1)*2`、`K+2`、`1+N`、`(B as usize)+2`、`(C as usize)-60`、`(!false) as usize + 1`、`(N as i64)+1i64`、`N as usize`、嵌套 `[[u8; 1+1]; 2+1]`），索引/赋值校验；返回 0。
  2. `const_len_exprs_struct_static_fn_run`：结构体字段 `[u8; 1+1]`/`[u8; N+2]`、`static` 数组/重复、`static` 结构体聚合、参数 `[i64; 1+2]`、返回 `[u8; K+2]`；读回校验；返回 0。
  3. `const_len_expr_diagnostics`：22 个负例（bool 字面量/比较结果/char/float/浮点算术/算术混 bool/混合整数/负值 ×2/除零/移位越界 ×2/溢出/未定义 ×2（类型/重复）/调用/`as bool`/`(1<2) as usize` 暂不支持/循环/重复次数 bool/长度不符/下标越界/解析不完整）。
- 定向回归（2026-12-19 10:30–10:33）：`checks` 363 passed + 1 ignored、`const_eval_ops` 3、`const_eval_float_cast` 3、`const_static` 6、`const_static_repair` 5、`const_array_len` 3、`const_len_expr` 3 → **386 passed / 0 failed / 1 ignored**（7 result 行）；`grammar_contract` **4/4**；`clippy`（changed crates）0。
- **官方本地全量门**（2026-12-19 10:38–10:47；main `f82045f`（修复 AI 270）+ R4 改动；默认 target、串行、无并发全量门）：**exit 0 / 1369 passed / 0 failed / 6 ignored / 99 result 行 / 486.1s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 + H1 fuzz 1；**门后孤儿 0**（无 `a.out`/`lanc`/`qemu` 残留；temp `a.out` 0）。1369 = R3 后 1365 + 修复 AI 270（dap 37→38，+1）+ R4 3（`const_len_expr` 新测试二进制；`const_array_len` 仍 3）。
- **CI**：推送后触发（HEAD 为本轮状态提交；写稿时 pending；R5 核对回填）。
- **提交**：`777f7e1`（feature/docs：代码+测试+P-20+手册+EBNF/样本+05/06/08/17/19/20/22/三环镜像）；状态提交（本证据/台账/21/交接/HANDOFF/manifest + hash 回填）见 `git log`。

## 4. 下一步（R5 主线继续）

- **R5：嵌套聚合 `const` 读取**（`const NESTED: [[i64; 2]; 2]` 读取/元素/字段；当前 `const` 读只支持标量+单层聚合；`static` 初值已支持嵌套）；
- 之后 R6 枚举常量、R7 编译期断言（先核对 05/08 设计）、R8–R10 位域/寄存器布局、R11 `const fn`/fuel、R12 GL-11a 收口审计；再 P0 GAP-03/07/25 → GL-11b/c/d → GL-11f–k → GL-08/09/10/手册/契约。
- 边界：Gate-L 未过、无发布；GAP-28 🟡；P0 GAP-03/07/25。
- 证据/台账：本文件、`docs/l9.5/mainline-40-rounds-2026-12-19.md`、21 §254；`HANDOFF.md`、`status/manifest.json`、`KNOWN_PITFALLS.md` P-20（更新）。
