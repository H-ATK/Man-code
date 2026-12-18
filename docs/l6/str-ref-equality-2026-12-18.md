# `&str`/`&mut str` 按内容 `==`/`!=` + 其它胖引用 `==` 拒绝（2026-12-18，第 239 轮）

> 用户 2026-12-18“继续。并每轮结束后自动下一轮。优先修理待修清单任务”；续期 90→100。
> 第 239 轮（项目 97/100；目标 7/10）修待修清单“`str` 的 `==`/比较”并消除一个**非法 IR 泄漏**：
> 208 轮后 `&str == &str` 仍通过类型检查 → codegen 对 16 字节胖指针发 `icmp` → clang 报
> `icmp requires integer operands`（不是静默错值，但编译失败信息泄漏到 clang，违反强诊断/GAP-25 方向）。

## 1. 复现（修前）

- `let a = "hi"; let b = "hi"; let x = a == b` → `--run` 失败：`out.ll: %t17 = icmp eq { i8*, i64 } %t15, %t16` →
  clang: `error: icmp requires integer operands`；
- `fn f(a: &str, b: &str) i64 { if a == b { ... } }` 同样；`&mut str == &mut str` 同样；
- 原因：208 轮把 `==`/`!=` 允许范围写成“标量/裸指针/引用/函数指针”，`Ref` 不分胖瘦；
  薄引用是 `ptr`（`icmp` 合法），`&str`/`&[T]`/`&dyn` 是 16 字节聚合（`icmp` 非法）。

## 2. 本轮语义

- **`&str`/`&mut str`**：`==`/`!=` **按内容**比较（与 `str_eq` 相同的字节比较 `@__man_str_eq`；长度不同直接不等；`!=` 为相等取反）；
  - 支持字面量 `"hi" == "hi"`、`&str` 形参、`&String` 实参隐式转 `&str`（`same(&x, &y)`）、`&mut str`（经 `&mut String as &mut str`）；
  - 结果 `bool`；可用于 `if`/`print`/`let` 等；不分配、不复制字符串；
- **其它胖引用**（`&[T]`、`&mut [T]`、`&dyn Trait`、`&dyn Fn`）：`==`/`!=` 报
  `E-TYPE-MISMATCH`“`==`/`!=` 不支持胖引用类型 `&[i64]`（`&[T]`/`&dyn` 不能直接按整体比较）”
  （help：`&str` 可直接 `==`（按内容）；切片/`dyn` 请逐元素比较或先用 `str_eq`/string_eq）；**不再生成非法 IR / 泄漏 clang 错误**；
- **薄引用**（`&i64`/`&Point`/`&String`/`&[T;N]`）仍按**地址**比较（既有语义，未改）；`&[T;N]` 是薄指针 → 合法 `icmp`；
- **`String`/聚合/枚举/数组/元组**：仍 `E-TYPE-MISMATCH`（OQ-22 禁止，未改）；`string_eq`/`string_eq_str`/`str_eq` 仍可用；
- **`&String == &String`** 仍按地址比较（薄引用；不是内容比较）——未改，诚实边界；
- 不新增 MIR Rvalue / 诊断码：复用 `Rvalue::StrEq`（内容比较）+ `Rvalue::Binary Ne`（取反）；诊断码 99 不变。

## 3. 实现

- **`crates/l-hir/src/check.rs` `binary()` `Eq|Ne`**：
  - 先判 `Ref{Str}` → 放行（内容比较）；
  - 再判 `Ref{Slice(_)/TraitObject/DynFnObject}` → `E-TYPE-MISMATCH`（胖引用）；
  - 其余薄引用/标量/裸指针/函数指针照旧；聚合/字符串等帮助文案更新（`&str` 可用 `==`）；
- **`crates/l-mir/src/lower.rs` `HirExprKind::Binary`**（指针算术之后、短路逻辑之前）：
  - 两侧类型均为 `Ref{Str}`（`&str`/`&mut str`）且 `op` 为 `Eq`/`Ne`：`lower_operand` 两侧 → `Assign eq_tmp = Rvalue::StrEq { a, b, ret: bool }`；
    `Ne` 再 `Assign ne_tmp = Rvalue::Binary { op: Ne, lhs: Copy(eq_tmp), rhs: Constant(Bool(true)), ty: bool }`；返回 `Use(eq_tmp/ne_tmp)`；
  - 复用既有 `StrEq` 的 verify/dce/print/borrow/move/codegen 路径（`@__man_str_eq` 返回 i1；`store i1` 到 bool 槽为 1 字节，后续 `bool_to_i1`/`icmp` 读取一致）；
- **文档**：06 章 §4.2 表 + 第 239 轮说明；08 章 §二元检查行；手册 §2.3.3；21 §225、本证据；22 章 GAP-24/25 不改（非新缺口）。

## 4. 回归（checks 341→342；全仓 1308→1309）

- `crates/lanc/tests/checks.rs::str_reference_equality_by_content_and_fat_refs`（新）：
  - 运行：`a="hi"`、`b="hi"`、`c="yo"`；`a==b`=true、`a!=b`=false、`a==c`=false、`a!=c`=true；`same(&x,&y)`=1、`same(&x,&z)`=0（`&String` 实参→`&str` 形参）；`&mut str` 两个 `"ab"` `==`=true；输出 `true false false true 1 0 true true`（exit 0）；
  - 负例：`&[i64] == &[i64]` → `E-TYPE-MISMATCH`+“胖引用”+“&[i64]”；`&dyn T == &dyn T` → `E-TYPE-MISMATCH`+“胖引用”+“&dyn T”；`String == String` → 仍 `E-TYPE-MISMATCH`+“String”；
  - 手工探针：`r1: &[i64;2]` 两份 `==` → 运行 true（薄引用地址比较）；`str_eq` 内置仍输出 `true false`；
- 既有 341 checks / 全仓 1308 全过（含 208 轮 `equality-types` 负例）；checks 341→**342**、全仓 1308→**1309**；dap 31、test_cmd 16、conformance 13 不变；诊断码 99 不变。

## 5. 本地门 / 报告 / CI

- **本地门**：exit 0 / **1309** / 93 result 行 / 诊断码 99 / 全门 **600.1s**（含 Linux musl 交叉 check）；conformance 13 / 93.57s；探针 8 / 3.11s；DAP 31 / 10.05s；test_cmd 16 / 5.62s；checks 342 + 1 ignored / 161.83s；**门后孤儿 0**；clippy 0；无门失败。
- **报告**：首跑（`7bd8c4e`）13 / 109.91s / 探针 3.11s / wall 116.63s；**收口重跑（`bc6ae4d`）13 / 101.28s / 探针 3.14s / wall 107.57s**；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`bc6ae4d` → release run `50293108032` **success**（`dev-latest` Linux full **173,550,017 B**，digest `sha256:a71a1072...` 与 `SHA256SUMS-linux` 一致）；CI run `50293108270` **success**（Windows 1309 项全过 + Ubuntu 绿）。

## 6. 仍没做（不假装）

- `String == String`/`String == &str`（OQ-22 聚合 `==` 禁止；用 `string_eq`/`string_eq_str`/`str_eq`）；`&String == &String` 仍地址比较（薄引用；不是内容）；
- `&[T]`/`&dyn` 内容比较未做（明确报错）；`str` 的 `<`/`<=`/`>`/`>=` 排序比较未做；`str` 切片未做；
- `Hash`/`match` on `&str` 未做；
- 其它待修：`&Vec`/`&mut Vec`/数组/`&[T]` 切片、`&mut [T]` 可变切片/写穿、非 Copy 元素切片；`try_reserve`/`drain`/`retain`/`iter`、`&&Vec<T>` 下标；DAP 剩余（`Vec<*const *const T>`、`*p.f()`、`(*p + 1)`、`*p + 1 + *q`、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、跨平台/裸机）；`lanc test` 字符串/聚合比较断言、断言宏/参数化/跨文件 fixture；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
