# `@{}` 插值接受 `&str`/`&mut str`（2026-12-18，第 247 轮）

> 用户 2026-12-18“继续。直接开30轮。每轮结束后自动下一轮” → 续期 100→130；第 247 轮 = 105/130；目标 5/30。
> 按待修清单 / 100 轮审计 §6“`&str` 变量 `@{}` 插值（当前 `@{}` 不接受 `&str` 变量，只接受字面量/`str`）”补：
> `@{}` 插值现接受 **`&str`/`&mut str`**（变量、切片结果、任意表达式），`print`/`format`/`format_into`/`kprint` 共用。

## 1. 语义

- `@{expr}` 现支持：整数 / 浮点 / `bool` / `str`（字面量既有）/ **`&str` / `&mut str`**（第 247 轮）；`@name` 简写（`"s=@s"`，其中 `s: &str` 局部/字段）同样可用（`@name` 与 `@{}` 共用同一 `Format` 类型检查；实测 `let s = "hello"; print("s=@s")` → `s=hello`）；
- 例：`let s = "hello"; print("s=@{s}")` → `s=hello`；`let t = s[1..4]; print("t=@{t}")` → `t=ell`；表达式 `@{s[2..5]}` → `llo`；`&mut str` 变量（`let rr: &mut str = (&mut m) as &mut str; print("r=@{rr}")`）→ 内容；`format("@{t}")` 得正确 `String`；`format_into(&mut buf, "@{t}!")` 写入 `ell!` 字节；
- 仍拒绝（`E-FORMAT-TYPE`）：`String` 值（先转 `&str`）、`&String`/`&mut String`、`&[T]`、`&&str`、`char`、结构体/数组等；错误文案更新为“`@{...}` 里只能是整数 / 浮点 / `str` / `&str` / `bool`”，help 提示 “`String` 先转 `&str`”；
- 无隐藏分配变化：`print`/`format_into`/`kprint` 仍走既有 sink；`format` 仍才分配 `String`；`@{}` 求值一次；`&str`/`&mut str` 只读其 ptr+len（不移动/不写穿）。

## 2. 实现（改动很小，因为 MIR/codegen 早就支持运行时字符串片段）

- **`crates/l-hir/src/check.rs`**：`HirExprKind::Format` 的类型检查——在既有 `is_integer || is_float || Bool | Str` 之外，新增 `Ref { inner: Str, .. }`（`&str`/`&mut str`）放行；错误文案/help 更新；
- **为什么 lower/emit 不用改**：`lower_format_parts` 对非整数/浮点/bool 的插值本来就生成 `FormatPart::Str(Operand)`；`emit_format_buffer`（`print`/`format`/`format_into`）与 `kprint` 对 `FormatPart::Str` 从操作数 `extractvalue { i8*, i64 }` 取 ptr/len 再 `__man_string_push_str` / `__man_kprint_bytes`——此前只有 `assert_eq`/`assert_ne` 的 `&str` 失败消息在用这条路径；`&str` 变量/切片的操作数正是 `{i8*, i64}`，所以只需放开类型检查；
- 文档：13 章 §13.3.7 验收表（新增 `@{&str 变量/切片/表达式}` 行）+ 第 247 轮说明；03 章 BI-21 行（`@{}` 类型含 `&str`/`&mut str`）；手册 §格式化（`String` 不接受 → 先转 `&str`；`&str` 可插值）与 `str` 现状；21 §233、本证据。

## 3. 回归（checks 348→349；全仓 1316→1317）

- `crates/lanc/tests/checks.rs::at_brace_accepts_str_values`（新）：
  - 运行（单行输出）：`let s="hello"`；`let t=s[1..4]`；`let mut m=string_from("world")`；`if true { let rr: &mut str = (&mut m) as &mut str; let f=format("t=@{t}") → string_eq_str(f,"t=ell") → ok=1; let mut buf:[u8;8]=[0u8;8]; let _res: Result<usize,usize> = format_into(&mut buf,"@{t}!"); if buf[0..3]==(101,108,108) && buf[3]==33 → fi=1; if true { let st="budget"; let q=format("@{st}!"); if string_eq_str(q,"budget!") → budget=1 }; print("r=@{rr} s=@{s} t=@{t} slice=@{s[2..5]} ok=@{ok} fi=@{fi} budget=@{budget}") }` → 输出 **`r=world s=hello t=ell slice=llo ok=1 fi=1 budget=1`**（exit 0）；
  - 负例（`E-FORMAT-TYPE` + “整数 / 浮点 / `str` / `&str` / `bool`”）：`String` 值、`&String`、`&[i64]`、`&&str`、`char`；
- 既有 348 checks 全过（`at_brace_with_unsupported_type_is_rejected` 数组负例、conformance `format_string_type`/`format_char_type` 负例不变）；checks 348→**349**、全仓 1316→**1317**；test_cmd 17、dap 31、conformance 13 不变；诊断码 99 不变。

## 4. 本地门 / 报告 / CI

- **本地门**：exit 0 / **1317** / 93 行 / 诊断码 99 / 全门 **416.5s**（含 Linux musl 交叉 check）；conformance 13 / 56.91s；探针 8 / 2.52s；DAP 31 / 5.81s；test_cmd 17 / 4.51s；checks 349+1 ignored / 159.07s；**门后孤儿 0**；clippy 0；**一次通过（无首次门失败）**。
- **报告**：首跑（`ba05c3b`）13 / 57.36s / 探针 2.54s / wall 62.84s；**收口重跑（`5788ec3`）13 / 55.44s / 探针 2.55s / wall 60.90s**（以 `conformance-report.json` 为准：commit=`5788ec3`）；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`5788ec3` → release run `50328330120` **success**（`dev-latest` Linux full **173,560,840 B**，digest `sha256:f8d3eff2...` 与 `SHA256SUMS-linux` 一致）；CI run `50328330211` **success**（Windows 1317 项全过 + Ubuntu 绿）。

## 5. 仍没做（不假装）

- `@{}` 仍不接受 `String` 值（先转 `&str`）、`&String`/`&mut String`、`&&str`、`&[T]`、`char`；`@name` 简写对 `&str` 局部可用（实测），但字段/表达式的 `@name` 仍受既有名字解析规则限制；
- 格式说明符（宽度/精度/对齐/十六进制）仍缺（GAP-19）；`@{}` 对 `String` 的“统一格式化”仍等 GL-11c/GL-04；
- `str` 的 `Hash`/`match`、按字符迭代/`find`/`split`/`trim`、`sort`/`min`/`max`；`String` 排序（先转 `&str`）、`&[T]`/`char`/结构体排序；`&mut [T]` 可变切片/写穿；`String` 直接切片；`drain`/`retain`/`vec_iter`；`lanc test` 剩余（`String`/聚合断言、断言宏、参数化、跨文件 fixture、`--fail-fast`）；DAP 剩余（`Vec<*const *const T>`、`*p.f()`、`(*p + 1)`、`*p + 1 + *q`、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、跨平台/裸机）；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
