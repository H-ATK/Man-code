# GL-11a 主线 R2（2026-12-19）：浮点常量运算 + 常量 `as` 转换

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R2/40**。台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> 上一轮 R1 `c0b6087`：整数/bool/char 常量运算；R1 文档把浮点常量运算/`as` 留到 R2。本轮补齐。
> 另修一个被 R2 暴露的 codegen 缺陷：`float_const` 对 NaN/±inf 的 LLVM 文本 IR 十六进制写法（见 §2.2、P-19）。

## 1. 语义（本轮实现）

**浮点常量运算（f32/f64，`TyData::Float{bits}`）**
- 算术 `+ - * / %`（运行期 `fadd/fsub/fmul/fdiv/frem`）；比较 `== != < <= > >=`（运行期 `fcmp`：`oeq/une/olt/ole/ogt/oge`）；一元 `-`（`fneg`）。
- **精度**：f32 的操作数先规整到 f32、按 f32 运算、结果存 f64（避免把 f32 表达式按 f64 算错）；f64 按 f64。
  - 例：`0.1f32 + 0.2f32 == 0.3f32` 为 **true**；`0.1 + 0.2 == 0.3` 为 **false**（f64）。
- **IEEE/NaN/inf/`-0.0`**：除零/NaN/±inf 不报错（与整数不同）；`NaN == NaN` false、`NaN != NaN` true、`NaN < x` false；`1.0 / -0.0 == -inf`；`1.0 % 0.0` 为 NaN；`-10.0 % 3.0` 为 -1.0。
- 浮点常量可作 `const`/`static`/数组/结构体元素并读取；`static` 的 ±inf/NaN 也按位模式发 IR（见 §2.2）。

**常量 `as` 转换（与运行期 `Rvalue::Cast` 白名单/语义一致）**
- int↔int：截断/符号扩展/零扩展（`300i32 as u8`→44、`255u8 as i8`→-1、`(-1i8) as u64`→u64::MAX、`(-1i64) as i32`→-1）；
- int→float：`sitofp/uitofp`；**直接一次舍入**（int→f32 不先转 f64，避免双重舍入）；
- float↔float：`fpext/fptrunc`（`1.5f32 as f64`、`0.1f64 as f32`）；
- float→int：`fptosi/fptoui` 的**截断向零**语义（`1.9 as i64`→1、`(-1.9) as i64`→-1、`255.9 as u8`→255、`(-128.9) as i32`→-128、`(-9223372036854775808.0) as i64`→i64::MIN）；**NaN/无穷/越界报 `E-UNSUPPORTED`**——运行期 `fptosi/fptoui` 对它们是 UB，不在编译期给"确定值"（不静默错值）；
- bool/char→int：零扩展（`true as i64`→1、`'a' as i64`→97、`'é' as i32`→233、`'😀' as u32`→128512、`'é' as i8`→-23）；
- 整数 0→指针：`0i64 as *mut u8` → 零初始化（`GlobalInit::Zero`）；**非零整数→指针**报 `E-UNSUPPORTED`（指针常量本身未支持）；指针/引用常量→任何类型报 `E-UNSUPPORTED`；
- `as` 目标/来源不在上述集合时（如 int→char/bool，checker 本就 `E-CAST-INVALID`）保底 `E-UNSUPPORTED`。

**仍不支持（R3+ 主线继续）**
- 嵌套聚合 `const` 读取；`const` 作数组长度；枚举/字符串/非零指针/函数指针/其它 `static` 地址初值；`LibConst`；`const fn`/fuel/常量折叠/const 泛型/位域/编译期断言/受限编译期代码生成。
- 常量求值仍按默认检查语义（整数溢出/移位越界报错），不跟随 `--overflow-checks=off`；浮点→整数越界/NaN 始终报错。

## 2. 实现落点

### 2.1 常量求值（`crates/l-mir/src/lower.rs`）
- `eval_const_expr` 的 `Cast` 分支 → `eval_const_cast(inner, target, ...)`；
- 新增 `const_float_value`（`Zero` 视作 0.0）、`const_float_round`、`const_float_binop`、`const_float_compare`、`const_float_to_int`、`eval_const_cast`；
- `eval_const_unary` 的 `Neg` 加 `TyData::Float`（`fneg` 语义，f32 先规整）；`eval_const_binary` 加 `TyData::Float` 算术；`eval_const_compare` 加 `TyData::Float` 比较；文档注释更新（R2 支持范围/边界）。
- **不新增**诊断码（仍 99）、关键字、属性、内建名、EBNF。

### 2.2 codegen 修复：`float_const` 的 NaN/±inf（`crates/l-codegen-llvm/src/emit.rs`，P-19）
- 旧：`-inf` 发 `-0x7FF0000000000000`（LLVM 非法）；f32 NaN/inf 发 `0x7FC00000`/`0x7F800000`（8 位，LLVM 文本 IR 非法）。
- 新：NaN → `0x7FF8000000000000`；+inf → `0x7FF0000000000000`；-inf → `0xFFF0000000000000`（f32 也用 64 位双精度位模式）；有限值不变。
- 回归在 `const_eval_float_cast.rs`（const/static 的 ±inf、NaN、f32 inf）。**这是 R2 暴露的既有缺陷**，不属待修清单。

## 3. 测试

- 新 `crates/lanc/tests/const_eval_float_cast.rs`（3 测试）：
  1. `float_const_ops_match_runtime`：f64/f32 算术/比较/`-0.0`/NaN/±inf/`frem`/f32 精度，const↔运行期逐项对拍；`static` ±inf/f32 读回；
  2. `casts_const_match_runtime`：上述 `as` 转换逐项对拍（含 i64::MIN、u64::MAX、`1e40 as f32`→inf、`bool→int`、`char→int`、`0→指针`）；
  3. `float_cast_boundaries_are_diagnostics`：11 个负例（NaN/inf→int、u8/i8/i32/i64/u64 越界、static 路径、非零整数→指针）。
- 边界测试更新（R2 使旧“不支持”断言失效）：
  - `crates/lanc/tests/const_eval_ops.rs`：删除 `const_float_arith_r1`/`const_cast_r1` 两条 R1 时期负例（R2 已支持；改由 R2 文件覆盖）。
  - `crates/lanc/tests/const_static.rs`：原“浮点算术/`as` 不支持”两条负例替换为 R2 边界（NaN 转整数、非零整数→指针）；头注释更新。
  - `crates/lanc/tests/const_static_repair.rs`：无 float/cast 边界断言，未改。
- 定向（2026-12-19 09:5x）：`cargo test -p lanc --test const_eval_float_cast --test const_eval_ops --test const_static --test const_static_repair` → **17/17 通过**（3+3+6+5）。
- **官方本地全量门**（2026-12-19 09:52–10:00；main `da28892`（修复 AI 268）+ R2 改动；默认 target、串行、无并发全量门）：**exit 0 / 1358 passed / 0 failed / 6 ignored / 97 result 行 / 521.6s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 + H1 fuzz 1；**门后孤儿 0**（无 `a.out`/`lanc`/`qemu` 残留）。1358 = 1353 + 修复 AI 268（dap/bin +2）+ R2 3。
- **CI**：R2 推送后触发（HEAD 为本轮状态提交；写稿时 pending；R3 核对回填）；**R1 CI**：run `50427510466` **completed/success**、release `50427510496` success（2026-12-19 10:0x 核对）。
- **提交**：`3f99c52`（feature/docs：代码+测试+KNOWN_PITFALLS P-19+手册+05/08/17/22/三环）；状态提交（本证据/台账/21/交接/HANDOFF/manifest + hash 回填）见 `git log`。

## 4. 下一步（R3 主线继续）

- **`const` 作数组长度 `[T; N]`**（解析/AST/resolve/类型/布局/lower 全链路；先核对 05/06/08 既有规范与 `parse_type`）；
- 之后：R4 数组长度进阶（表达式/嵌套/static/诊断）、R5 嵌套聚合 `const` 读取、R6 枚举值作常量初值/读取、R7 编译期断言（先核对设计）……
- 证据/台账：本文件、`docs/l9.5/mainline-40-rounds-2026-12-19.md`、21 §252；`HANDOFF.md`、`status/manifest.json`、`KNOWN_PITFALLS.md` P-19。
