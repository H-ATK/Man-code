# GL-11a 主线 R1（2026-12-19）：常量表达式运算（整数/bool/char）

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R1/40**。台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> 上一轮：`0695dfe`（GL-11a 首刀：const 标量/单层聚合读、static 聚合初始化、static 初值类型检查）+ `94f56a6`（修复 AI 266：字面量期望类型传播、`infer None` 兜底 `E-TYPE-MISMATCH`、未读 const 声明处校验）。
> 本轮只补**常量求值器**：首刀时 `eval_const_expr` 对一元/二元/`as` 一律 `E-UNSUPPORTED`；266 修好字面量落位后 `2 + 3` 能过 check 但仍报“暂不支持算术/位运算常量表达式”。R1 让整数/bool/char 的常量运算可用。

## 1. 语义（本轮实现）

**支持（`const` 初值、`static`/`static mut` 初值、数组/结构体/重复初值的元素、`const` 引用链、`const` 读出的值）**
- 整数（`i8/i16/i32/i64/isize?` 与 `u8/u16/u32/u64/usize`，按 `TyData::Int{bits,signed}`）：
  - 算术 `+ - * / %`；位运算 `& | ^`；移位 `<< >>`；
  - 比较 `== != < <= > >=`（结果 `bool`；有符号按补码符号比较，无符号按位宽无符号比较）；
  - 一元 `-`：按位宽回绕（`0 - x mod 2^bits`），与运行期 `sub 0, x`（不检查溢出）一致。
- `bool`：`&&`/`||` **短路**（左侧已决定时右侧不求值：`false && (1/0 == 7)` 合法；`true && (1/0 == 7)` 报除零）、`!`、`==`/`!=`。
- `char`：`== != < <= > >=` 按 Unicode 码点（无符号）。
- 常量运算结果可作为 `const`/`static` 初值、数组/结构体元素；`const` 声明处常量性校验（266）同样覆盖。

**编译期语义（与 Man 默认运行语义一致；诊断统一 `E-UNSUPPORTED` + 原因，不新增诊断码）**
- `+ - *`：有符号溢出/无符号上溢或下溢 → `常量表达式溢出`；
- `/ %`：除零/取余零 → `常量表达式除零`；有符号 `MIN / -1`、`MIN % -1` → `常量表达式溢出（有符号最小值除以 -1 / 取余）`；
- `<< >>`：移位量必须 `0 <= amt < bits`（有符号负值/无符号超界）→ `常量表达式移位量越界`；左移按位宽截断（同运行期 `shl`）；右移有符号算术、无符号逻辑；
- 位运算按位宽截断。
- **诚实边界**：`--overflow-checks=off` 时运行期 `+ - *` 回绕，但常量求值仍按检查语义报错（保守拒绝；不静默给错值）。后续轮次再决定是否让常量求值跟随该开关。

**仍不支持（R2+ 主线继续；不写待修清单）**
- 浮点常量运算/比较/一元负号（目前报“暂不支持浮点常量运算（后续主线 R2）”）；
- 类型转换 `as`（报“暂不支持类型转换常量表达式”）；
- 嵌套聚合的 `const` 读取；`const` 作数组长度；枚举/字符串/非零指针/函数指针初值；`LibConst`；`const fn`/fuel/常量折叠/const 泛型/位域/编译期断言/受限编译期代码生成；
- 指针/引用/字符串比较；`bool` 的 `<` 等（checker 本就拒绝）。

## 2. 实现落点

- `crates/l-mir/src/lower.rs`：
  - `eval_const_expr` 的 `Unary`/`Binary` 分支改为 `eval_const_unary`/`eval_const_binary`；
  - 新增 `const_int_mask`/`const_int_sext`/`const_int_value`/`const_int_compare`/`const_int_binop`/`eval_const_compare`/`eval_const_unary`/`eval_const_binary`；
  - `eval_const_expr` 文档注释更新（R1 支持范围/边界）。
- **不新增**诊断码（仍 99）、关键字、属性、内建名、EBNF；不改 checker/parser/codegen。
- 测试边界更新（新能力使旧“不支持”断言失效）：
  - `crates/lanc/tests/const_static.rs`：原 `const_arith_init`/`static_neg_init` 两条“算术/负号不支持”负例，替换为浮点算术/`as` 转换（R2 边界）；头注释更新。
  - `crates/lanc/tests/const_static_repair.rs`（修复 AI 266 的测试）：`const N: i64 = 2i64 + 3i64` 与 `const N: i64 = 2 + 3`（未读/读取）由“应报 `E-UNSUPPORTED`”改为“应通过”（R1 新能力）；`foo()` 调用、循环引用、`infer None`、零初始化等 R266 回归断言全部保留；头注释说明 R1 边界变更。
- 新测试：`crates/lanc/tests/const_eval_ops.rs`（3 测试）：
  1. `const_ops_match_runtime`：`const` 与运行期同一表达式逐项对拍（i64/i8/u8/u32/u64、负号/位运算/移位/除余/比较、`bool` 短路、`char` 比较、`MIN` 与 `-MIN` 回绕）；
  2. `const_ops_in_static_aggregates_run`：常量运算用于 `const` 引用链/数组/`static`/`static mut` 初值（含 `-7/2`、`-7%2`、`1<<4`、`0x80u8>>7`），运行期读回校验；
  3. `const_ops_overflow_div_shift_are_diagnostics`：15 个负例（溢出/下溢/除零/取余零/`MIN/-1`/`MIN%-1`/移位越界/负移位/短路右侧除零/static 除零/浮点 R2/`as` R2）。

## 3. 验证

- 定向（2026-12-19 09:2x）：`cargo test -p lanc --test const_eval_ops --test const_static --test const_static_repair` → **14/14 通过**（`const_eval_ops` 3、`const_static` 6、`const_static_repair` 5）。
- **官方本地全量门**（2026-12-19 09:37–09:46；main `d1e5128` + R1 改动；默认 target、串行、无并发全量门）：
  - **首跑：1351 passed / 0 failed（96 result 行），但 `cargo clippy` 失败**——原因在我们：`eval_const_binary` 8 参数超过 clippy 7 参数上限（`-D warnings`）；修复：去掉多余 `expected` 参数（用 `expr.ty`）。
  - **重跑：exit 0 / 1353 passed / 0 failed / 6 ignored / 96 result 行 / 503.8s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 passed + H1 fuzz 1 passed；**门后孤儿 0**（无 `a.out`/`lanc`/`qemu` 残留）。
  - 1353 = 修复 AI 267（`d1e5128`，dap/bin +2）后的 1350 + R1 3；首跑为 266 基线（1348 + R1 3 = 1351）。首跑与重跑之间修复 AI 提交 267（其 WIP 曾与首跑并发；重跑时工作树只有主线文件 + 267 已提交）。
- **CI**：run `50427510466` **completed/success**（release `50427510496` success；2026-12-19 10:0x 核对回填）。
- **孤儿清理**：门后候选 0；无 `a.out`/`lanc`/`qemu` 残留；仅 DSH 自身进程；未全局按名杀。
- **提交**：`c0b6087`（feature/docs：代码+测试+本证据+台账+05/08/17/22/三环/手册）；状态提交（HANDOFF/manifest/21/交接 + hash 回填）见 `git log`。

## 4. 下一步（R2 主线继续）

- 浮点常量运算（f32/f64 精度：f32 按 f32 运算再存 f64，避免双重舍入）、浮点比较（IEEE/NaN）、一元负号（`fneg` 语义，含 `-0.0`）；
- 类型转换 `as` 的常量求值（整数截断/符号扩展、char↔int、bool↔int、float↔int 先核对 `cast_allowed` 与运行期语义）；
- **R2 已补**：浮点常量运算/比较/一元负号与 `as` 常量转换见 `docs/l9.5/gl-11a-const-eval-float-cast-2026-12-19.md`（R1 文档保留当轮边界；R1 的旧“浮点/`as` 不支持”负例已删除/改为 R2 边界）。
- 之后 R3：`const` 作数组长度。
- 证据/台账：本文件、`docs/l9.5/mainline-40-rounds-2026-12-19.md`、21 §251；`HANDOFF.md`、`status/manifest.json`。
