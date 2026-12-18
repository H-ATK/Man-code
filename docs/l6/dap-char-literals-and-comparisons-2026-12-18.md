# DAP `evaluate`：char 字面量 / char 变量 / char 比较（2026-12-18，第 262 轮）

> 用户 2026-12-18“继续。直接开30轮。每轮结束后自动下一轮” → 续期 100→130；第 262 轮 = 120/130；目标 20/30。
> 按待修清单 §“`lanc dap` 当前剩余边界”/ GAP-24：“函数调用/浮点/char/寄存器求值”中的 **char** 部分：`evaluate` 支持 char 字面量（含转义与 `\u{...}`）、char 局部/解引用值、char 比较（`==`/`!=`/`<`/`<=`/`>`/`>=`）；全局观层面 Locals 的 char 显示原本已是 `'A'`/`'\u{a}'`（第 181 轮 `format_scalar`），本轮打通“显示值 ↔ 求值”。

## 1. 语义

- **char 字面量**：`'A'`、`'é'`、`'😀'`（直接 UTF-8 单字符）；转义 `'\n'`、`'\t'`、`'\r'`、`'\0'`、`'\\'`、`'\''`、`'"'`、`'\u{1F600}'`；非法/未闭合/多字符明确报错（“char 字面量只能含一个字符，且必须以 `'` 结束”“char 字面量未闭合（缺少 `'`）”“不支持的 char 转义：`\q`”“无效的 char 码位：`\u{ZZ}`”）；
- **求值**：char 字面量 → `(值, 类型 "char")`；`'A'` 显示 `'A'`，`'é'` 显示 `'é'`，`'\n'` 显示 `'\u{a}'`（与 Locals 面板 `format_scalar("char", ..)` 完全一致）；`'\u{1F600}'` 显示 `'😀'`；
- **char 变量/解引用**：`let a = 'A'` → `a` 求值为 `('A', "char")`；`let pc: *const char = &c as *const char` → `*pc` 求值为 `('A', "char")`；控制字符局部（`let n = '\n'`）面板显示 `'\u{a}'`，`n` 求值为 `('\u{a}', "char")`（`eval_operand` 解析显示值，含 `\u{...}` 回读）；
- **比较**：`==`/`!=`/`<`/`<=`/`>`/`>=` 两侧同为 char 时按 **Unicode 码位**（`'A' == 'A'`、`a < b`、`'é' > 'z'`、`'😀' > 'é'`）；char 与整数混用报类型错（`a == 1` → “两边类型需一致（整数、浮点、bool 或 char）”；`a < 1` → “两边必须是整数、浮点或 char”）；
- **不支持的 char 运算**：`'a' + 1` → “两边必须是数字（整数/浮点）”；`-a`/`+a` → “需要整数或浮点”；`!a` → “两边必须是 bool”（不复制 Man 的 `char as i64` 转换；DAP 观察求值不做 `as` / 算术 on char）；
- **运行期验证**（DAP 端到端，`tests/dap.rs::dap_evaluates_char_literals_and_comparisons`）：断点停在第 15 行（所有 char 局部/指针已初始化）→ 21 个正例全部 `success:true` 且 `type`/`result` 匹配：
  - `'A'`→char `'A'`；`'é'`→char `'é'`；`a`/`b`/`e`/`z`→各自 char；
  - `a == 'A'` true；`a != 'B'` true；`a == 'B'` false；`a < b` true；`b <= 'B'` true；`'é' > 'z'` true；`'z' < 'é'` true；`a == 'A' && b != 'A'` true；
  - `*pc`→char `'A'`；`*pc == 'A'` true；`*pc < b` true；
  - `n`→char `'\u{a}'`；`n == '\n'` true；
  - `'\u{1F600}'`→char `'😀'`；`'😀' > 'é'` true；
  - 负例 9 个：类型混用 2、char 算术 3（`'a'+1`、`!a`、`-a`）、非法字面量/转义 4（`'ab'`、未闭合 `'a`、`'\q'`、`'\u{ZZ}'`）。

## 2. 实现（`crates/lanc/src/dap.rs`）

- `EvalExpr` 加 `Char(char)`；`EvalTok` 加 `Char(char)`；`EvalValue` 加 `Char(char)`；
- `tokenize_eval`：在数字/标识符前处理 `'`：
  - 取 `'` 后首个字符；`\\` 开头走转义：`n`/`t`/`r`/`0`/`\\`/`'`/`"`（各消费 2 字节）或 `u` + `{hex}`（`4 + hex_len` 字节，`from_str_radix` + `char::from_u32` 校验，错误带 `\u{...}` 原文）；普通字符消费 `len_utf8()` 字节（支持多字节 UTF-8）；
  - 结束引号必须紧跟（`expr.as_bytes().get(close_at) == Some(&b'\'')`），否则报“char 字面量只能含一个字符，且必须以 `'` 结束”；`i = close_at + 1`；
- `EvalParser::parse_primary` 加 `EvalTok::Char(c)` → `EvalExpr::Char(c)`；
- `eval_ast`：`EvalExpr::Char(c)` → `EvalValue::Char(c)`；一元 `-`/`+` 的 `Char` 拒绝；`==`/`!=` 加 `(Char, Char)` 分支；排序加 `(Char, Char)`（码位比较）且 bool/char 与其它类型混用报“两边必须是整数、浮点或 char”；`eval_bool`/`eval_num_f64` 的 `Char` 分支给出“两边必须是 bool / 数字（整数/浮点）”；
- `eval_operand`：`"char"` → `parse_char_display(value)`（去引号；`\u{hex}` 解码；否则单字符）；错误消息更新为“（仅整数/浮点/bool/char；聚合/指针未做）”；
- `eval_expression`：`EvalValue::Char(c)` → `(format_eval_char(c), "char")`；
- 新 helper：`format_eval_char(c)`（与 `format_scalar("char", ..)` 同格式：控制字符 `'\u{x}'`、其余 `'{c}'`）、`parse_char_display(value)`（`'A'`/`'é'`/`'\u{a}'` 回读）；
- 文档头注释更新（第 193 行/第 62 行：char 已做，剩函数调用/聚合/寄存器）；
- 规范/手册：14 章 `lanc dap` 行（加 char 字面量与比较、tests 33→34、去掉缺失列表里的 char 字面量）、手册 DAP 行（第 262 轮说明）；**无新诊断码、无 EBNF 变更**。

## 3. 回归（dap 33→34；全仓 1334→1335）

- 新 `crates/lanc/tests/dap.rs::dap_evaluates_char_literals_and_comparisons`：真 stdio DAP 帧驱动（`initialize`→`launch`→`setBreakpoints` 第 15 行→`configurationDone`→`stopped`→`evaluate`）；21 正例 + 9 负例（见 §1）；
- 既有 dap 33 全过；dap 33→**34**；checks 362 不变；全仓 1334→**1335**；bin 单测 55、test_cmd 18、conformance 13 不变；诊断码 99 不变。

## 4. 本地门 / 报告 / CI

- **本地门**：**一次通过** exit 0 / **1335** / 93 行 / 诊断码 99 / 全门 **353.7s**（含 Linux musl 交叉 check）；conformance 13 / 69.63s（偏慢）；探针 8 / 4.06s；DAP 34 / 2.94s；test_cmd 18 / 5.00s；checks 362+1 ignored / 159.06s；**门后孤儿 0**；clippy 0。
- **报告**：首跑（`a3d7e08`）13 / 54.20s / 探针 2.60s / wall 58.84s；**收口重跑（`3ee5a96`）13 / 55.48s / 探针 2.61s / wall 60.97s**；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`3ee5a96` → CI run `50411809556` **success**（Windows 1335 项全过 + Ubuntu 绿；Windows 23:38:09→23:45:38Z，约 7m29s）；release run `50411810332` **success**（`dev-latest` Linux full **173,601,768 B**，digest `sha256:067ad44f...` 与 `SHA256SUMS-linux` 一致）；`a3d7e08` CI `50408827210` **success**；见 21 §248 / ci-runs §3.72/§4（无 EBNF 变更）。

## 5. 仍没做（不假装）

- DAP `evaluate` 仍不支持：**函数调用/方法调用**（`f(1)`、`*p.f()`）、**寄存器求值**（`$rax` 等）、`as` 转换（`c as i64` 不在 DAP 求值里）、char 算术/位运算、聚合/字符串/切片表达式、`Vec<*const *const T>` 元素、更复杂混合（`*p + 1 + *q` 仍不支持）；char 比较仅 char↔char（不与整数混比，符合 Man 类型规则）；DAP 仍只 Windows x64、单帧、无 CFI/多帧、无运行中 `pause`、无词法块隐藏；`Vec` 各层展开仅前 8、>32 数组后段、payload 多层；
- 仍未做：`match` 块体/守卫/择一/区间/嵌套/字符串/浮点模式与可达性；`char` `Hash`/移位右侧/`i as char`；`vec_iter`/`vec_contains`、`str_split`/`replace`/按字符迭代、`String` 其余 API；`lanc test` 剩余（`String`/聚合断言、断言宏、参数化、跨文件 fixture、`--retry`、用户自写 `loop {}` 仍等超时）；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
