# GL-11a 主线 R3（2026-12-19）：`const` 作数组长度 `[T; N]` 与重复次数 `[v; N]`

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R3/40**。台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> 前两轮：R1 `c0b6087`（整数/bool/char 常量运算）、R2 `3f99c52`（浮点常量运算/`as` 转换 + P-19）。
> 依据 08 §5.7.3 第 3 步：**“数组长度：允许 `[T; CONST]`（先支持顶层 const 名，再做常量表达式）”**。R3 做“顶层 const 名”；长度位置写表达式（`[T; N + 1]`）留 R4。

## 1. 语义（本轮实现）

**类型位置 `[T; N]` 与重复 `[v; N]`**
- `N` 可为：**整数字面量**（原有）或**顶层 `const` 名**（R3 新增）：`const LEN: usize = 16; static BUF: [u8; LEN] = [0u8; LEN]`。
- 覆盖所有类型位置：局部/参数/返回/结构体字段/嵌套数组/`static`/指针内层等（都走 `lower_type`）。
- 重复 `[v; N]`：`N` 同样可写字面量或顶层 `const` 名（`[0u8; LEN]`、`[9u8; N]`）。
- **R4 边界**：长度/次数位置**不接受任意表达式**（`[u8; N + 1]`、`[0; LEN * 2]` 在 parser 层报错）；也**不接受**库常量/限定路径（`lib::N`）——R4 再做。

**`const` 初值（数组长度解析用；在 resolve 阶段提前求值）**
- 支持：整数字面量（带/不带后缀，按声明类型掩码）、**常量引用链**（同声明类型；支持前向引用）、一元 `-`（按位宽回绕，同 R1）、`!`（bool）、整数 `+ - * / % & | ^ << >>`、`as`（整数↔整数、bool/char→整数；`as` 源类型按 checker 规则近似推断：后缀/默认 i32/常量声明类型/二元已知侧）。
- **语义共享**：整数运算直接调用 `l_types::const_eval::int_binop`（R1 的 l-mir 求值器也改为调用同一实现）；因此溢出/无符号下溢/除零/`MIN÷-1`/移位越界与常量读路径逐字一致。
- 诊断（不新增诊断码，仍 99）：
  - 未定义常量/重复次数里的未定义名 → `E-RESOLVE-UNDEFINED`「找不到名字 `NOPE`」+ help（数组长度/重复次数只能引用顶层 `const` 名）；
  - 直接用作长度的常量类型不是整数（bool/char/f64/struct…）→ `E-TYPE-MISMATCH`「数组长度常量 `B` 的类型必须是整数（实际是 bool）」；
  - 有符号负值 → `E-TYPE-MISMATCH`「数组长度不能为负：常量 `N` 的值是 -3」；
  - 循环引用 → `E-UNSUPPORTED`「…循环引用…」；溢出/除零/移位越界 → `E-UNSUPPORTED` +「常量表达式溢出/除零/移位量越界」；
  - 初值超出 R3 方言（函数调用/比较/逻辑/浮点/聚合等）→ `E-UNSUPPORTED`「…暂不支持的常量表达式…」+ help（R3 支持哪些；其余留 R4）。
- 允许任意整数类型的非负常量作长度（`i64`、`u64`、`usize`…；`usize/isize` 位宽跟随目标 `pointer_bits`）；零长度允许（与字面量 `[u8; 0]` 一致）。

**下游零改动（关键收益）**
- 数组长度在 **resolve** 阶段解析成 `u64` 写入 `TyData::Array{elem,len}`；布局、MIR、codegen、借用、`SliceBase::Array`、DAP 全都只看 `u64`，因此 `[T; N]` 与 `[T; 4]` 等价：
  - 数组字面量长度不符 → 「`a` 的初始值需要 `[i64; 4]`，却得到 `[i64; 2]`」；
  - 重复次数不符 → 「需要 `[u8; 4]`，却得到 `[u8; 2]`」；
  - 下标越界 → 「下标 4 越界：数组长度是 4」。
- **时序**：`run()` **最开头**收集顶层 `const` 声明（`const_asts`），早于 `predeclare`/`fill_struct_decl`/`recompute_nominal_layouts` → 支持 `struct Buf { data: [u8; N] }` 写在 `const N` 之前（前向引用）；也支持 const 初值引用后面声明的 const。

## 2. 实现落点

- `crates/l-types/src/const_eval.rs`（新）：`int_mask`/`int_sext`/`IntOp`/`int_binop` 共享纯函数（R1 l-mir 求值器与 R3 l-hir 数组长度解析共用）；2 个单测（掩码/符号扩展、检查语义/移位/位运算）。
- `crates/l-types/src/lib.rs`：`pub mod const_eval;`。
- `crates/l-frontend/src/ast.rs`：新 `ConstArg { Lit(u64), Name(String) }`；`Type::Array.len` 与 `Expr::Repeat.count` 改用它。
- `crates/l-frontend/src/parser.rs`：`[T; N]` 与 `[v; N]` 接受 `Int` 或 `Ident`；错误消息改为「必须是整数字面量或整数常量名（如 `[u8; LEN]`）」/「次数必须是整数字面量或整数常量名（如 `[0; LEN]`）」。
- `crates/l-frontend/src/dump.rs`、`crates/lanc/src/doc.rs`：`ConstArg::display()` 输出（`[T; 4]`/`[T; LEN]`）。
- `crates/l-hir/src/resolve.rs`：
  - 新字段 `const_asts`；`run()` 开头收集顶层 `const`；
  - `lower_type` 的 Array 分支与 `resolve_expr` 的 Repeat 分支解析 `ConstArg`；
  - 新 `resolve_const_arg_len`/`const_len_ty_of_decl`/`const_int_decl`/`eval_const_len_name`/`eval_len_value`/`infer_len_ty` + `LenTy`/`LenVal`/`ast_type_name`（R3 常量方言；整数运算走 `l_types::const_eval::int_binop`）。
- `crates/l-mir/src/lower.rs`：`const_int_mask`/`const_int_sext`/`const_int_binop` 改为委托 `l_types::const_eval`（删重复实现；R1/R2 语义不变）。
- **不新增**诊断码（仍 99）、关键字、属性、内建名；EBNF/语法样本按实际文法同步（见 §2.1）。

### 2.1 文法/规范同步
- `docs/spec/man-grammar.ebnf` 与 `docs/spec/grammar-samples.json`：数组长度/重复次数改为 `INT | IDENT`，并补样本；05 章 B5-15/M-02（原“数组长度非字面量必须 E-PARSE-TYPE”）改为 R3 新行为（保留 `[u8; 2 + 3]` 这类表达式仍是 `E-PARSE-TYPE`，R4 再支持）；06/08/17/22/三环/手册同步。

## 3. 测试

- 新 `crates/lanc/tests/const_array_len.rs`（3 测试）：
  1. `const_array_lengths_and_repeats_run`：`N=4`、`M=N*2`、`SHIFTED=1u64<<5`、`PLUS_ONE=(N-1) as usize`、`AS_BOOL=true as usize`、`AS_CHAR='A' as usize`、`FORWARD=BACK+1`/`BACK=2`、`I64LEN: i64=5`；结构体字段 `[u8; N]`（结构体写在 `const N` 前）、`static` 数组、`[0u8; N]` 重复、局部数组/可变数组、索引/字段/指针读回校验；返回 0。
  2. `const_array_lengths_in_nested_and_fn_types_run`：`[[i64; COLS]; ROWS]` 嵌套数组（结构体字段/局部）、数组参数、数组返回、结构体按值参数 + 字段访问；返回 0。
  3. `const_array_len_diagnostics`：**17 个负例**——未定义（类型/重复）、bool/f64 长度、负值、循环、溢出、除零、移位越界、不支持初值（调用，R4 边界）、`[u8; 2 + 3]` 与 `[0u8; 1 + 1]`（R4 边界，parser 报错）、数组字面量长度不符、重复次数不符、下标越界用已解析长度。
- 回归（2026-12-19 10:07–10:11）：`checks`（363 passed + 1 ignored）+ `const_eval_ops` 3 + `const_eval_float_cast` 3 + `const_static` 6 + `const_static_repair` 5 + `const_array_len` 3 → **383 passed / 0 failed / 1 ignored**（6 result 行）；`cargo test -p l-types -p l-frontend -p l-hir` **exit 0**（含 `l-types::const_eval` 2 单测）；`grammar_contract` **4/4**（含 samples G-S-27..29、05 §4.1.1 与 EBNF 逐字同步）。
- **官方本地全量门**（2026-12-19 10:15–10:24；main `b345a57`（修复 AI 269）+ R3 改动；默认 target、串行、无并发全量门）：**exit 0 / 1365 passed / 0 failed / 6 ignored / 98 result 行 / 522.3s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 + H1 fuzz 1；**门后孤儿 0**（无 `a.out`/`lanc`/`qemu` 残留；temp `a.out` 0）。1365 = R2 后 1358 + 修复 AI 269（dap/bin +2）+ R3 3 + `l-types::const_eval` 2 单测。
- **首跑失败如实记录**：10:12 首跑（22.9s，exit 1）失败在 `cargo clippy`/`cargo test`——原因不是 R3：修复 AI 269 的 WIP `crates/lanc/tests/dap.rs` 当时编译不过（`invalid format string: expected '}', found 'x'`）；等 269 提交 `b345a57` 后重跑（10:15–10:24）全绿。
- **CI**：推送后触发（HEAD 为本轮状态提交；写稿时 pending；R4 核对回填；GitHub API 10:11 起一度限流，需稍后核对）。
- **提交**：`60c7b78`（feature/docs：代码+测试+P-20+手册+EBNF/样本+05/06/08/17/19/20/22/三环镜像）；状态提交（本证据/台账/21/交接/HANDOFF/manifest + hash 回填）见 `git log`。

## 4. 下一步（R4 主线继续）

- **长度位置常量表达式**：`[T; N + 1]`、`[T; 1 << 4]`、`[v; LEN * 2]`（parser 的 type/repeat 入口接表达式，resolve 复用 `eval_len_value`/`eval_const_len_name`）；
- 之后：嵌套聚合 `const` 读取、枚举常量、编译期断言、位域/寄存器布局、`const fn`/fuel/常量折叠……
- 边界：Gate-L 未过、无发布；GAP-28 🟡；P0 GAP-03/07/25。
- 证据/台账：本文件、`docs/l9.5/mainline-40-rounds-2026-12-19.md`、21 §253；`HANDOFF.md`、`status/manifest.json`、`KNOWN_PITFALLS.md` P-20。
