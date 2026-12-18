# `&mut String as &mut str`（`&mut str` 目标）（2026-12-18，第 232 轮）

> 待修清单剩余项“`&mut str` 目标”。第 207 轮起 `&String`/`&mut String as &str` 显式 unsizing 可用，
> 但目标 `&mut str` 仍报 `E-CAST-INVALID`；第 210/212/213 轮隐式 `&String`/`&mut String`→`&str` 也只到不可变目标。
> 本轮把 `&mut str` 目标接上同一 `StrFromString` 路径。

## 1. 语义

- **显式**：`&mut String as &mut str` 允许（读 String 的 ptr/len 构造 `{ptr,len}` 胖引用；不分配、不复制字节）；
  - `&String as &mut str` 仍 **拒绝**（`E-CAST-INVALID`：不可变来源没有可变权限）；
  - `&mut String as &str`、`&String as &str` 保持原行为（第 207 轮）。
- **隐式实参**：`fn f(x: &mut str)` 传 `&mut s`（`s: String`）→ 自动 `StrFromString` 转 `&mut str`；传 `&s`（不可变）→ `E-TYPE-MISMATCH`（实参需要 `&mut str`，却得到 `&String`）。
- **可用操作（本轮）**：`&mut str` 可作参数类型/局部类型/结构体字段类型（类型系统已有）；可读 `.len`（经 `str` 的 len 或 `&mut str` 自动解）；可打印/插值（按字符串内容）；可再传出给 `&mut str` 形参。**不提供**对 `str` 的写入/下标赋值/切片（语言尚无 `str` 可变操作——`&mut str` 当前是“带可变权限标记但只读的视图”，诚实边界见 §5）。
- **生命周期/v1 安全**：`&mut String` 的借用仍走既有借用检查；返回指向局部 String 的 `&mut str` 仍被 `E-BORROW-ESCAPE` 拒绝（`StrFromString` 结果的类型是 `Ref`，逃逸检查照常）；`Vec`/聚合 move/借用规则不变。
- 实现复用 `coerce_ref_string_to_str`：目标 `Ref{mutable, Str}` 都进入；要求源是 `Ref{_, String}`；目标 mutable 时要求源 mutable；否则返回 false → 调用方按原路径报 `E-CAST-INVALID`/`E-TYPE-MISMATCH`。

## 2. 实现（`crates/l-hir/src/check.rs`）

- `coerce_ref_string_to_str`：`want_str` 判断去掉 `!*mutable`，改为 `(want_str, want_mut)`；源判断记录 `src_mut`；新增 `if want_mut && !src_mut { return false; }`；
- 显式 cast 注释更新（第 207 轮文字 + 第 232 轮说明）；
- 既有测试 `checks.rs::string_ref_cast_to_str_reads_ptr_and_len` 的 `bad_mut` 用例改为 `&String as &mut str`（原“`&mut String as &mut str` 必须报错”已过时）；
- 文档：03 章/手册如涉及 `&mut str` 限制处更新（见 §3 证据与 21 §218）；22 章 GAP 相关行（`&mut str` 目标）更新。

## 3. 回归（checks 336→337；全仓 1300→1301）

- `crates/lanc/tests/checks.rs::mut_str_target_unsizing`（新）：
  - 运行时：`s="hello"`、`t="abcd"`；`let r: &mut str = (&mut s) as &mut str`；`r.len`=5；`fn slen(x: &mut str) i64` 调用 `slen(&mut s)`=5；`let rm: &mut String = &mut t; let rr: &mut str = rm as &mut str; rr.len`=4；`print("@{a} @{b} @{c}")` → `5 5 4`（exit 0）；
  - `--check`：`&String as &mut str` → `E-CAST-INVALID`+`&mut str`；`take(&s)` 传给 `&mut str` 形参 → `E-TYPE-MISMATCH`+`&mut str`；`fn leak() &mut str { let mut s=...; return (&mut s) as &mut str }` → `E-BORROW-ESCAPE`；
- `string_ref_cast_to_str_reads_ptr_and_len` 更新后仍过（`&String as &mut str` 拒绝，`&mut String as &str` 仍可）；
- 手工探针：`&mut s as &mut str` + `.len`/形参/变量强转 → `5 5 4`（exit 0）；`&s as &mut str` → `E-CAST-INVALID`；`take(&s)` → `E-TYPE-MISMATCH`；返回局部 `&mut str` → `E-BORROW-ESCAPE`；
- 既有 336 checks / 全仓 1300 全过；checks 336→**337**、全仓 1300→**1301**；诊断码 99 不变（复用既有码）。

## 4. 本地门 / 报告 / CI

- **本地门**（最终）：exit 0 / **1301** / 93 result 行 / 诊断码 99 / 全门 **589.2s**（含 Linux musl 交叉 check 通过）；conformance 13 / 97.99s；探针 8 / 3.11s；DAP 29 / 9.47s；test_cmd 15 / 8.63s；checks 337 + 1 ignored / 161.96s；**门后孤儿 0**。
- **报告**：首跑（`95d9475`）13 / 105.9s / 探针 3.49s / wall 111.78s；**收口重跑（`85c9fa6`）13 / 98.33s / 探针 2.87s / wall 103.7s**；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`85c9fa6` → release run `50235542249` **success**（`dev-latest` Linux full **173,540,552 B**，digest `sha256:df323daa...` 与 `SHA256SUMS-linux` 一致）；CI run `50235542266` **success**（Windows 1301 项全过 + Ubuntu 绿）。

## 5. 仍没做（不假装）

- `str` 的写入/可变操作（下标赋值、`&mut str` 切片、`str` 逐字节改）未实现；`&mut str` 当前只是带可变标记的只读 Fat 引用；`str` 的 `==`/比较仍不支持（`==` 仅标量/指针/引用/函数指针；字符串比较走 `str_eq`/`string_eq_str`）；
- `&mut str` 的 DAP 类型名/内容显示未专门验证（`debug_type_name` 对 `Ref{Str, mutable:true}` 可能显示 `str *`，与 `&str` 的 `&str` 展示不同——未列入本轮验收）；`&mut str` 作结构体字段/`Vec` 元素的 DAP 未验证；
- `&mut [T]`/`&mut slice` 的类似 unsizing 未审；其它胖引用转换（`&String as &dyn Trait`/`&[u8]` 等）仍 `E-CAST-INVALID`；
- `assert_ne`、字符串/聚合比较断言、断言宏；`lanc test` 参数化/跨文件 fixture；`Vec` 切片/`vec_iter`/`&&Vec<T>`/`vec_reserve`/`vec_get` owned；DAP 剩余（`(*pp).x + 1`/`*p + *q`/`Vec` 各层/CFI/多帧/pause）；聚合 `==`；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
