# `match` 字面量模式（整数 / `bool` / `char`）（2026-12-18，第 256 轮）

> 用户 2026-12-18“继续。直接开30轮。每轮结束后自动下一轮” → 续期 100→130；第 256 轮 = 114/130；目标 14/30。
> 按待修清单“`char` `Hash`/`match`”与 `match` 现状（此前只能 `_` 与枚举变体）补：支持整数、`bool`、`char` 字面量模式；枚举 `match` 行为不变。

## 1. 语义

- **支持的 scrutinee**：枚举（原有变体模式不变）或**标量**——整数（`i8..i64`/`u8..u64`/`isize`/`usize`）、`bool`、`char`；其它类型（`&str`/结构体/数组等）报 `E-TYPE-MISMATCH`“`match` 的对象必须是枚举，或整数/`bool`/`char`（字面量模式）”；
- **模式**：
  - 整数字面量：`1i64`、`2u8`、`1i32`；**带前导负号**：`-1i64`、`-1i8`；**无后缀**：按 scrutinee 的整数类型落位（`let x = 5i32; match x { 5 => ... }` ✓；`let n = 2i64; match n { 2 => ... }` ✓）；有后缀时须与 scrutinee 类型相同（`1i32` 匹配 `i64` → `E-TYPE-MISMATCH`“模式里的整数字面量需要 `i64`，却得到 `i32`”）；
  - `bool`：`true` / `false`（scrutinee 须 `bool`，否则 `E-TYPE-MISMATCH`“模式里的 `bool` 字面量…”）；
  - `char`：`'a'` 等（scrutinee 须 `char`；否则“模式里的 `char` 字面量…”）；
- **穷尽性**：字面量模式**统一要求 `_ => ...` 兜底**（整数/`char` 无法静态穷尽；`bool` 也先要求 `_`，即便写了 `true`+`false`）；缺少 → `E-MATCH-NON-EXHAUSTIVE`“`match` 的字面量模式必须带 `_ => ...` 兜底…”；枚举 `match` 仍按“覆盖全部变体或 `_`”；
- **范围/符号**：正整数按类型范围检查（`300i8` → `E-LIT-RANGE`“字面量 300 超出 `i8` 的范围”）；负整数：有符号类型按 `-2^(bits-1)` 下限检查（`-129i8` → “字面量 `-129` 超出 `i8` 的范围”），无符号类型直接报 `E-LIT-RANGE`“负数字面量 `-1` 不能匹配无符号类型 `u8`”；
- **重复模式**：重复字面量按不可达处理，不报错（`1i64 => a, 1i64 => b` 第二个分支永不命中；文档如实说明）；
- **枚举/标量混用**：枚举 `match` 里写字面量 → `E-TYPE-MISMATCH`“枚举 `match` 里不能用字面量模式（用变体名或 `_`）”；标量 `match` 里写枚举变体 → `E-TYPE-MISMATCH`“枚举变体模式只能用于枚举类型的 `match`”（prelude 模式 `Result::Ok(x)` 仍按既有“与实际被 match 的类型不符”报错）；
- **降级**：scrutinee 先求值一次进临时（表达式 scrutinee 如 `match 2i64 + 1i64 { ... }` 也支持），再用 `SwitchInt` 按字面量位模式分派（负数按补码、按 scrutinee 位宽截断；`char` 用码位、`bool` 用 0/1）；`_` 进 otherwise；分支体是表达式（与既有 `match` 一致；块体仍不支持，多语句请先写 helper 函数）；
- **运行期验证**（exit 0）：`a=20`（`match 2i64 { 1i64 => 10, 2i64 => 20, _ => 30 }`）、`b=100`（`match -1i64 { -1i64 => 100, 0i64 => 200, _ => 300 }`）、`c=7`（`match 2i64 + 1i64 { 3i64 => 7, _ => 8 }`）、`e=1`（`u8` 变量 + `7u8`）、`f=11`（`i32` 变量 + 无后缀 `5`）、`g=21`（`bool` `true`）、`h=32`（`char` `'b'`）、`i=42`（`match str_find("abcabc","bc") { 0i64 => 41, 1i64 => 42, -1i64 => 43, _ => 44 }`）、`j=51`（`i8` `-1i8`）、`k=61`（`match 'x' { 'x' => 61, _ => 62 }`）、`m=9`（枚举 `match Msg::Go(9)` 回归）；输出 **`a=20 b=100 c=7 e=1 f=11 g=21 h=32 i=42 j=51 k=61 m=9`**。

## 2. 实现

- **AST（`crates/l-frontend/src/ast.rs`）**：`MatchPat` 加 `Int { value: u64, suffix: Option<String>, negative: bool, span }`、`Bool { value: bool, span }`、`Char { value: char, span }`；
- **parser（`crates/l-frontend/src/parser.rs`）**：`parse_match_pat` 开头识别 `Int`（含可选后缀）、`Minus` + `Int`（负号后非整数 → `E-PARSE-TOKEN`“`-` 后面需要整数字面量模式（如 `-1i64`）”）、`True`/`False`、`Char`；其余仍走变体路径（`_` 仍按 `Ident("_")` 特判）；
- **dump（`dump.rs::pat_text`）**：新增三种字面量模式打印；
- **HIR（`crates/l-hir/src/hir.rs`，`lib.rs` 导出）**：`HirArmPat` 加 `Lit { kind: HirArmLit, ty: TyId, value: u64 }`；`HirArmLit { Int { value, suffix, negative }, Bool(bool), Char(char) }`；`resolve.rs::resolve_arm_pat` 映射为 `Lit`（`ty` 占位 `u32::MAX`、`value` 占位 0，待 checker 填）；
- **check（`crates/l-hir/src/check.rs` `HirExprKind::Match` 重写）**：scrutinee 可为枚举或整数/`bool`/`char`；枚举分支保持原逻辑（变体覆盖/绑定/穷尽/prelude 解析）；字面量分支：按后缀/scrutinee 决定目标类型（无后缀落位 scrutinee；有后缀用 `scalar_from_suffix` 比较）、`check_literal_range` 或负数范围检查（`LITERAL_RANGE`）、按 `bits` 计算位模式（`mask`、`0u64.wrapping_sub`）、`bool`/`char` 类型校验；`HirArmPat::Lit` 在枚举 match 里报类型错；`Variant` 在标量 match 里报类型错；字面量 match 缺 `_` → `MATCH_NON_EXHAUSTIVE`；
- **lower（`crates/l-mir/src/lower.rs`）**：`lower_match` 非枚举标量分派到新 `lower_match_literals`：`lower_operand(scrutinee)` → 临时局部（`rvalue_of_operand`）→ `SwitchInt { discriminant: Copy(tmp), targets: Lit.value, otherwise: 野生块 }`；分支体写 result 临时后 `Goto(join)`；无 `_` 时 wildcard 块 `Unreachable`；枚举路径加 `HirArmPat::Lit => {}` 兜底（checker 已拒绝）；
- **verify（`crates/l-mir/src/verify.rs`）**：`SwitchInt` 判别式允许 `TyData::Char`（`char` 在 IR 里是 i32；此前只允许 `Int`/`Bool`，否则 `E-MIR-SWITCH-NOT-INT`）；
- **语法文档（必须同步）**：`docs/spec/man-grammar.ebnf` 的 `MatchPat` 规则、05 章 §4.1.1 逐字镜像（`grammar_contract` 校验）、05 §4.1 历史阅读版、§3.10 文法/规则/说明、§4.7 AST 表（`MatchPat::Int/Bool/Char` 三行）、03 章 `match` 行、手册 §4.5；**规则总数保持 64（未增删规则名）**；`workspace/` 镜像同步后 `grammar_contract` 4/4 通过。

## 3. 回归（checks 355→356；全仓 1327→1328）

- 新 `checks.rs::match_literal_patterns_run_and_check`：
  - 运行程序 → **`a=20 b=100 c=7 e=1 f=11 g=21 h=32 i=42 j=51 k=61 m=9`**（exit 0；整数/负数/无后缀落位/表达式 scrutinee/`u8`/`i32`/`bool`/`char`/`str_find` 结果/`i8`/枚举回归）；
  - 负例 12 例：缺 `_`（整数、`bool` 两例，`E-MATCH-NON-EXHAUSTIVE`）；后缀类型不匹配、`bool`/`char` 模式配整数（`E-TYPE-MISMATCH`）；枚举 match 用字面量、标量 match 用变体（`E-TYPE-MISMATCH`）；`300i8`、`-1u8`、`-129i8`（`E-LIT-RANGE`）；`&str` scrutinee（`E-TYPE-MISMATCH`）；`-x` 模式（`E-PARSE-TOKEN`“`-` 后面需要整数字面量模式”）；
- `cargo test -p l-frontend --test grammar_contract` 4/4 过（EBNF 与 05 §4.1.1 逐字同步）；既有 355 checks 全过；checks 355→**356**、全仓 1327→**1328**；dap 33、bin 单测 55、test_cmd 18、conformance 13 不变；诊断码 99 不变（未加新诊断码；复用 `E-MATCH-NON-EXHAUSTIVE`/`E-TYPE-MISMATCH`/`E-LIT-RANGE`/`E-PARSE-TOKEN`）。

## 4. 本地门 / 报告 / CI

- **CI 教训（P-17）**：本地绿 ≠ CI 绿——`grammar_contract` 读仓库内 `workspace/` 镜像，改 EBNF 必须把镜像同 commit 提交（或推送前在干净 HEAD 上验证）。
- **本地门（首次失败 → 修复后通过）**：首次 `check.cmd` 失败于 31.5s（25 行）：旧测试 `l-hir/tests/match_expr.rs::matching_a_non_enum_is_rejected` 期望“i64 的 match 报 E-TYPE-MISMATCH”，与第 256 轮新语义冲突 → 更新该测试（标量 `1i64` 匹配可用；`&str` scrutinee 仍拒）；重跑 **exit 0 / 1328 / 93 行 / 诊断码 99 / 全门 409.4s**（含 Linux musl 交叉 check）；conformance 13 / 56.66s；探针 8 / 2.68s；DAP 33 / 2.99s；test_cmd 18 / 4.74s；checks 356+1 ignored / 159.07s；**门后孤儿 0**；clippy 0；`grammar_contract` 4/4（EBNF 与 05 §4.1.1 逐字同步）。
- **报告**：首跑（`f97d850`）13 / 55.73s / 探针 2.61s / wall 60.85s；**收口重跑（`d487243`）13 / 55.81s / 探针 2.72s / wall 60.88s**；groups 226/226 / ELF true / grammar 4（rules 64/decisions 12/samples 26）。
- **CI/release**：`d487243` → release run `50374244280` **success**（`dev-latest` Linux full **173,580,059 B**，digest `sha256:1acf5a16...` 与 `SHA256SUMS-linux` 一致）；CI run `50374244323` **Windows Tests 失败**：`grammar_doc_copy_is_in_sync_with_machine_readable_copy`（EBNF 与 05 §4.1.1 不一致）——**根因**：EBNF 在代码提交 `d487243` 里更新了，但 `workspace/design/language/05-…md` 镜像只在本机同步未提交（CI 读仓库内镜像）；**修法**：把 `workspace/` 镜像并入文档提交 `30beb68` → CI run `50375922990` **success**（Windows 1328 项全过 + Ubuntu 绿；Tests 步骤 5m49s）；`6ba9940`（规则同步提交，位于 EBNF 与镜像之间）CI `50374969961` 同因失败；`f1f9b07`（docs_commit 指针提交）CI `50378441802` 失败于步骤 6 LLVM 下载（`LLVM download failed: 7` / github 连接失败；基础设施网络抖动，Tests 未运行）→ 重跑；已登记 `KNOWN_PITFALLS.md` P-17；release workflow 仅代码提交触发（`30beb68`/`f1f9b07` 仅 CI）。

## 5. 仍没做（不假装）

- `match` 分支体仍是表达式（`{ ... }` 块体 / 多语句体仍未支持——需先写 helper 函数）；守卫 `if`、择一 `|`、区间 `..=`、嵌套模式、字符串/浮点字面量模式、`&str`/数组/结构体模式未做；`bool` 的 `true`+`false` 全覆盖仍要求 `_`；重复字面量按不可达处理、不报错；
- `match` 仍要求在 scrutinee 类型内完全匹配：`char` 字面量只匹配 `char`（不能 `match c { 97 => ... }` 或 `match n { 'a' => ... }`）；
- `char` 的 `Hash`/移位右侧/`i as char`（`c as i64` 已可用）；`str` 的 `Hash`/`match`（`match "abc" { ... }` 还不支持，见上）、`str_split`/`str_trim`/`str_rfind`/按字符迭代、`str` `sort`/`min`/`max`、`&mut str` 读重借；`string_pop`/`remove`/`insert`；`&mut String` 写穿；`String` 排序、`&[T]`/结构体排序；`&mut vec[i]` 单元素引用；`drain`/`retain`/`vec_iter`；`Vec`/`String` 真实 OOM 注入；`lanc test` 剩余（`String`/聚合断言、断言宏、参数化、跨文件 fixture、`--retry`、`--fail-fast` 并行不取消在跑）；DAP 剩余（`*p.f()`、`char` 字面量/运算、寄存器、函数调用、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、词法块隐藏、跨平台/裸机）；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
