# `&str`/`&mut str` 排序比较 `<`/`<=`/`>`/`>=`（2026-12-18，第 246 轮）

> 用户 2026-12-18“继续。直接开30轮。每轮结束后自动下一轮” → 续期 100→130；第 246 轮 = 104/130；目标 4/30。
> 按待修清单 / 100 轮审计 §6“str 排序比较/切片”补：**`&str` 排序比较**（244 已补 `&str` 切片；239 已补内容 `==`/`!=`）。

## 1. 语义

- `a < b` / `a <= b` / `a > b` / `a >= b`，两侧须**同型**且同为 `&str` 或同为 `&mut str`（`Ref{Str}`）→ `bool`；
- **按内容字典序**（不是地址）：
  - 逐字节做**无符号**比较，首个不同字节决定顺序；
  - 若共同前缀全同，则**长度短者小**（`"app" < "apple"`）；
  - 空串最小（`"" < "a"`）；相等串：`<=`/`>=` 为真，`<`/`>` 为假；
  - UTF-8 多字节按**字节序**（即码点序）：`"é" > "z"`（`C3 A9` > `7A`）、`"Z" < "a"`（`5A` < `61`）；
- `&str` 与 `&mut str` **混合**比较仍 `E-TYPE-MISMATCH`“比较两侧需要 …，却得到 …”（`==` 同规则；需要时先把 `&mut str` 转 `&str` 再比，或两侧都 `&mut str`）；
- 不支持的排序类型：`String` 值、`&String`/`&mut String`、`&[T]`/`&mut [T]`、`&dyn`、结构体、枚举、数组、`char`（char 排序仍按 06 为未实现）、`bool` 等 → `E-TYPE-MISMATCH`“`<`/`>` 比较不支持类型 `X`（只支持整数、浮点与 `&str`/`&mut str` 按内容比较）”（help：`&str` 可直接 `<`…；`String` 先转 `&str`；结构体/枚举/切片逐字段/逐元素比较）；两侧不同型（如 `"a" < 1i64`、`&str < &mut str`）→ “比较两侧”；
- 结果 `bool`（`if a < b { }`、`let lt = a < b`、`assert(a < b)` 均可）；整数/浮点排序语义不变（有序谓词）；`==`/`!=` 语义不变（239：`&str` 内容相等、其它胖引用拒绝、薄引用按地址）；`str_eq`/`string_eq` 仍可用；
- 借用：两侧均为**读**操作数（不移动/不借用出）；`&mut str` 比较只读其内容。

## 2. 实现

- **`crates/l-hir/src/check.rs`**：`binary()` 的 `Lt | Le | Gt | Ge` 臂——先要求 `l == r`；`Ref{Str}`（`&str`/`&mut str`）放行返回 `bool`；整数/浮点放行；其余给出明确 `E-TYPE-MISMATCH`“`<`/`>` 比较不支持类型…”（此前对 `String < String` 会落 `mismatch(l,l)` 报“需要 String，却得到 String”的费解消息，本轮改清楚）；
- **`crates/l-mir/src/mir.rs`**：新增 `Rvalue::StrCmp { a: Operand, b: Operand, op: BinOp, ret: TyId }`（`op ∈ {Lt,Le,Gt,Ge}`）；
- **`crates/l-mir/src/lower.rs`**：`HirExprKind::Binary` 的 `&str` 特例区新增排序分支（与 239 的 `Eq|Ne` 分支并列）：`lhs_ty`/`rhs.ty` 均为 `Ref{Str}` 且 `op` 为排序 → `Rvalue::StrCmp { a, b, op: Lt/Le/Gt/Ge, ret: bool_ty }`（不落到通用 `icmp`——否则对 16 字节胖指针生成非法 IR）；
- **`crates/l-codegen-llvm/src/emit.rs`**：
  - `emit_string_helpers` 增 `need_str_cmp`（扫到 `Rvalue::StrCmp` 才发 helper，freestanding 不多发）；
  - 新 helper `@__man_str_cmp(ptr %a, i64 %alen, ptr %b, i64 %blen) -> i32`：`min = min(alen, blen)`；循环 `i<min` 逐字节 load，`%diff` 时返回 `-1`（`ult i8`）或 `1`；全同则按 `alen` vs `blen` 返回 `-1/0/1`；
  - `Rvalue::StrCmp` emit：取两侧 `{i8*, i64}` 的 ptr/len → `call i32 @__man_str_cmp` → 按 `op` 做 `icmp slt/sle/sgt/sge i32 %c, 0` → `zext i1 to i8`（bool 约定）；
- **`print.rs`**：`str_cmp(a, b)`；**`verify.rs`**：返回值类型 + 操作数收集（非分配，不进 CS 分配表）；**`dce.rs`**：读 a/b、纯表达式；**`move_check.rs`/`l-borrow/check.rs`**：a/b 作为读操作数/借用 refs 收集（与 `StrEq` 同臂）；
- 文档：06 章类型×运算矩阵（指针/引用行 `< <= > >=` 列改为 `&str`/`&mut str` 内容字典序）+ 新增 246 段；08 章检查规则表；13 章 §13.4 现状；手册 `&str` 节；21 §232、本证据。

## 3. 回归（checks 347→348；全仓 1315→1316）

- `crates/lanc/tests/checks.rs::str_ordering_compares_lexicographically`（新）：
  - 运行：`a="apple"`, `b="banana"`, `c="app"`, `d="apple"`；逐项：`a<b`(1)、`a<=d`(10)、`a<d`(0)、`a>c`(1000)、`c<a`(10000)、`"ab"<"abc"`(100000)、`""<"a"`(1000000)、`"a">="a"`(10000000)、`"é">"z"`(100000000)、`"Z"<"a"`(1000000000) → `n=1111111011`；`&mut str` 两侧：`r1="b"`、`r2="a"` → `r1>r2`、`r2<=r1` → `acc=3`；切片结果 `t=s[1..4]="ell"`：`t<"f"`、`!(t<"e")`、`let lt=t<"f"` → `k=101`；输出 **`1111111011 3 101`**（exit 0）；
  - 负例：`String < String`、`&[i64] < &[i64]`、`P < P`（结构体）→ `E-TYPE-MISMATCH`+“只支持整数、浮点与 `&str`/`&mut str`”；`&str < i64`、`&mut str < &str` → `E-TYPE-MISMATCH`+“比较两侧”；
- 既有 347 checks 全过（整数/浮点排序、239/244/245 相关测试不变）；checks 347→**348**、全仓 1315→**1316**；test_cmd 17、dap 31、conformance 13 不变；诊断码 99 不变。

## 4. 本地门 / 报告 / CI

- **本地门**：exit 0 / **1316** / 93 行 / 诊断码 99 / 全门 **430.7s**（含 Linux musl 交叉 check）；conformance 13 / 105.23s；探针 8 / 5.62s；DAP 31 / 5.30s；test_cmd 17 / 4.49s；checks 348+1 ignored / 159.07s；**门后孤儿 0**；clippy 0；**一次通过（无首次门失败）**。
- **报告**：首跑（`3bd76e1`）13 / 105.23s / 探针 5.62s / wall 113.12s；**收口重跑（`f32d771`）13 / 56.00s / 探针 2.51s / wall 60.90s**（以 `conformance-report.json` 为准：commit=`f32d771`）；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`f32d771` → release run `50324512146` **success**（`dev-latest` Linux full **173,561,051 B**，digest `sha256:7bcfe7c7...` 与 `SHA256SUMS-linux` 一致）；CI run `50324512606` **success**（Windows 1316 项全过 + Ubuntu 绿）。

## 5. 仍没做（不假装）

- `String` 排序比较（先转 `&str`）；`&[T]`/`&mut [T]` 字典序；`char` 排序（06 仍标未实现）；`bool`/枚举/结构体排序；
- `&String`/`&mut String` 按内容排序（未做；仍类型不匹配）；`&str` 与 `&mut str` 混合排序（需显式转 `&str`）；
- `str` 的 `Hash`/`match`、按字符迭代/`find`/`split`/`trim`；`sort`/`min`/`max` 等库函数（无泛型/`Ord`）；`str` 排序仅运算符级；
- `&mut [T]` 可变切片/写穿；`String` 直接切片；`drain`/`retain`/`vec_iter`；`lanc test` 剩余（`String`/聚合断言、断言宏、参数化、跨文件 fixture、`--fail-fast`）；DAP 剩余（`Vec<*const *const T>`、`*p.f()`、`(*p + 1)`、`*p + 1 + *q`、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、跨平台/裸机）；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
