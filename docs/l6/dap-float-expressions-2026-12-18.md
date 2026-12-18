# DAP `evaluate` 浮点表达式（2026-12-18，第 254 轮）

> 用户 2026-12-18“继续。直接开30轮。每轮结束后自动下一轮” → 续期 100→130；第 254 轮 = 112/130；目标 12/30。
> 按 100 轮审计 §6 / GAP-24 DAP 剩余项“`*p + 1.5` 浮点表达式”补；顺带验证并记录：`Vec` 元素参与链式解引用表达式（`*v[0] + 1`/`*v[0] + *v[1]`/`**vv[0]`/`*arr[0] + 1`）**在 249/238 轮后已可用**（本轮实测，不再是缺口）。

## 1. 语义（`evaluate` 观察用求值，不复制 Man 精确类型规则）

- **浮点字面量**：`1.5`、`2.5`、`1e3`、`1.5e-3`、`1.5f64`、`2.5f32`（小数/指数 + 可选 `f32`/`f64` 后缀；`1.5f16` 等非法后缀报“无法识别浮点字面量”）；
- **浮点局部**：`f32`/`f64` 变量参与表达式（`f + g`、`f * 2`、`f - 1`、`h32 + 0.5`）；纯变量求值仍按原类型显示（`h32` → `f32 1.5`，不因本轮改变）；
- **指针解引用浮点**：`*fp`（`fp: *const f64`）→ `1.5`；`*fp + 1.5` → `3`；`*fp + *fp` → `3`；`(*fp) * 2 + 1` → `4`；`*fp * *fp` → `2.25`；`*fp == 1.5`/`*fp < 2.5` → bool；
- **整数/浮点混合（观察用提升）**：`*p + f`（`*p` = 7 i64，`f` = 1.5 f64）→ `8.5`；`f + 1.5 == 3` → `true`；`7 / 2` 仍整数 `3`（i64）、`3 / 2.0` → `1.5`；`1.5 + 2 * 2` → `5.5`（优先级/括号沿用既有解析器）；`-1.5 + 2` → `0.5`；
- **结果类型/显示**：浮点结果统一报 `f64`、按变量面板同一格式（`format!("{}", f)`，如 `3`、`0.5`、`12.5`；`inf`/`NaN` 按 Rust 显示）；**不复制 Man 的精确类型规则**（Man 里 `i64 + f64` 需显式 `as`、`f64` 除零有定义失败等；DAP 是观察工具，混合求值仅用于看清数值）；
- **错误**：浮点除零 `1.0 / 0.0`、`f / 0` → “表达式除以零”；`f % 0` → “表达式取余零”；`1.5 && true` → “`&&` 两边必须是 bool”；`1.5 < true` → “两边必须是整数或浮点”；`==`/`!=` 类型不一致（数值 vs bool）→ “两边类型需一致（整数、浮点或 bool）”；`*fp + *pp`（右侧解引用结果聚合）仍按既有“不能参与标量表达式”报错；
- **回归保持**：整数/布尔表达式与指针表达式不变（`*p + 1`、`*p + 1 + *q`、`(*pp).x + *q`、`*p + (*pp).x`、`*p * 2`、`*p == *q`、短路 `false && (1 / 0 == 0)` 等）；非 ASCII 输入仍返回错误不 panic；
- **本轮实测已可用（非新做，仅记录）**：`*v[0] + 1`（`Vec<*const i64>`）→ `8`、`*v[0] + *v[1]` → `11`、`*v[0] == 7` → `true`、`**vv[0]`（`Vec<*const *const i64>`）→ `7`、`*arr[0] + 1`（`[*const i64; 2]`）→ `8`、`*arr[0] + *arr[1]` → `11`（249 轮 `expand_dap_derefs` 的 `target` 允许 `.`/`[`/`]` + 238 轮 `eval_path` 的 `Vec`/数组下标组合的结果）。

## 2. 实现（`crates/lanc/src/dap.rs`）

- `EvalExpr` 加 `Float(f64)`；`EvalTok` 加 `Float(f64)`；`EvalValue` 加 `Float(f64)`；
- `tokenize_eval` 数字分支重写：整数部分 + 可选小数（`.` 后须数字）+ 可选指数（`e`/`E` 可带符号，后须数字）+ 可选后缀（浮点：`""`/`f32`/`f64`；整数仍走 `eval_literal` 既有后缀/进制/范围检查）；`1.5f16` 等非法后缀报错；
- `EvalParser::parse_primary` 处理 `Float`；
- `eval_operand`：`f32`/`f64` → `value.parse::<f64>()` → `EvalValue::Float`（`format_scalar` 对 f32 显示 `1.5`，可解析；`inf`/`NaN` 亦可）；不支持类型错误消息更新为“仅整数/浮点/bool；聚合/char/指针未做”；
- `eval_num_f64`（新）：整数→f64、浮点→f64、bool 拒绝；`eval_bool` 加 Float 分支（要求 bool）；
- `eval_ast`：
  - 一元 `-`/`+`：浮点取负/原样；整数保持 `checked_neg`；bool 报错；
  - `==`/`!=`：Int-Int、Float-Float、Int-Float/Float-Int（提升比较）、Bool-Bool；否则报错；
  - `<`/`<=`/`>`/`>=`：Int-Int 用 i128；其余数字提升 f64；bool 报错；
  - `+ - * / %`：Int-Int 走既有 `checked_*`（保留溢出/除零/取余零错误）；至少一边浮点 → 两边 f64，`/`/`%` 除零报错；
- `eval_expression`：`Float` → `(format!("{f}"), "f64")`；
- 单元测试 `dap::tests::evaluates_float_expressions_and_errors`（19 个成功用例 + 6 个错误用例）；DAP 端到端新测试 `tests/dap.rs::dap_evaluates_float_expressions`（程序含 `f64`/`f32` 局部、`*const f64`、`Vec<*const f64>`；26 个成功用例 + 纯变量原类型 + 4 个错误用例）。

## 3. 回归（dap 32→33；全仓 1324→1325；checks 354 不变）

- `cargo test -p lanc --test dap`：**33 passed**（含新 `dap_evaluates_float_expressions`；既有 32 条全过——`dap_evaluates_pointer_arithmetic_combinations`、`dap_shows_struct_field_slice` 等原样）；`cargo test -p lanc --bin lanc`：55 passed（含新单元测试）；
- `checks` 354 + 1 ignored 不变（本轮未动编译器）；test_cmd 18、conformance 13 不变；诊断码 99 不变。

## 4. 本地门 / 报告 / CI

- **本地门**：exit 0 / **1326** / 93 行 / 诊断码 99 / 全门 **367.3s**（含 Linux musl 交叉 check）；conformance 13 / 62.01s；探针 8 / 2.62s；DAP 33 / 4.30s；test_cmd 18 / 5.58s；checks 354+1 ignored / 159.27s；**门后孤儿 0**；clippy 0；**一次通过（无首次门失败）**。
- **报告**：首跑（`8c246d8`）13 / 61.38s / 探针 2.64s / wall 67.05s；**收口重跑（`2e2b1e2`）13 / 60.94s / 探针 2.62s / wall 65.95s**（以 `conformance-report.json` 为准：commit=`2e2b1e2`）；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`2e2b1e2` → release run `50364080189` **success**（`dev-latest` Linux full **173,573,580 B**，digest `sha256:42bfe892...` 与 `SHA256SUMS-linux` 一致）；CI run `50364080291` **success**（Windows 1326 项全过 + Ubuntu 绿）。

## 5. 仍没做（不假装）

- `*p.f()` 方法调用/函数调用求值、`char` 字面量与 char 运算（`c == 'a'` 仍不支持）、寄存器求值；`Vec` 各层仅前 8 项、payload 仅一层、>32 数组第 32+ 字段展示；词法块隐藏、CFI/多帧、pause、跨平台/裸机；
- 浮点结果统一报 `f64`（`f32` 表达式结果不保留 `f32` 类型；观察用不复制 Man 精确类型规则，混合 int/float 在 Man 里本需显式 `as`）；`%` 对浮点按 Rem 观察求值（Man 浮点取余未定义/未做）；`NaN` 比较按 IEEE（`NaN == NaN` false）；
- `evaluate` 不执行副作用/赋值/下标写；不读内存字节（`readMemory` 未实现）；
- 语言侧：`char` 的 `Hash`/`match`/移位右侧/`as` 互转/迭代；`String` 字符迭代/`find`/`split`/`trim`/`sort`/`min`/`max`；`string_pop`/`remove`/`insert`；`&mut vec[i]` 单元素引用；`drain`/`retain`/`vec_iter`；`lanc test` 剩余；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
