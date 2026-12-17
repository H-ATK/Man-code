# 显式 `&String` / `&mut String as &str` unsizing 强转（2026-12-17，第 207 轮）

> 第 202 轮修了显式 `&[T;N] as &[T]`（`SliceFromArray`）与胖引用强转 `E-CAST-INVALID`；
> 当时 `&String as &str` 等仍明确 `E-CAST-INVALID`。本轮补 **`&String`/`&mut String as &str`**：
> 读 String 的 ptr/len 构造 `{ptr,len}`（不分配）；`&mut str` 目标仍不支持。

## 1. 语义

- `let a: &str = &s as &str`（`s: String`）与 `let a: &str = &mut s as &str`（`s: String`，可变）可用；
- 结果 `&str` 与 `s` 当前内容一致（ptr = `s.ptr`，len = `s.len`）；**不分配、不复制字节**；
- 显式强转（`as`）才做；**函数实参隐式 `&String` → `&str` 仍未做**（传参仍需显式 `as`）；
- 目标只能是不可变 `&str`：`&mut String as &mut str`、`&i64 as &str` 等 → `E-CAST-INVALID`（语义层，不进 codegen）；
- 生命周期/借用仍按普通引用：`&s as &str` 期间不可移动/可变借用 `s`（借用检查器负责；本轮未改借用规则）；
- `s.len` 改变（如 `string_push_str`）后旧 `&str` 仍指向原 ptr/旧 len（指针+长度快照）；String 重新分配后旧 `&str` 悬垂属既有借用/生命周期边界（未声明为安全）。

## 2. 实现

- `crates/l-hir/src/hir.rs`：新内部节点 `StrFromString { string, ty }`（checker 插入，用户写不出）。
- `crates/l-hir/src/check.rs`：
  - `Cast` 分支在 `coerce_ref_array_to_slice` 之后调用 `coerce_ref_string_to_str`（含 `&mut String` 源；目标必须 `&str` 不可变）；
  - `coerce_ref_string_to_str`：把 `&String` 表达式替换成 `StrFromString`，`ty = &str`；
  - `infer` 对新节点自检（源为 `&String`/`&mut String`、目标为 `&str`）；
  - `cast_allowed` 仍拒非法胖引用/非法格（`E-CAST-INVALID`）。
- `crates/l-mir/src/mir.rs`：新 `Rvalue::StrFromString { string: Operand, ret: TyId }`（`string` 是 `&String` 指针）。
- `crates/l-mir/src/lower.rs`：`HirExprKind::StrFromString` → `lower_operand(&String)` + `Rvalue::StrFromString`。
- `crates/l-codegen-llvm/src/emit.rs`：`load { i8*, i64, i64 }, ptr %s` → `extractvalue` 0/1 → `insertvalue { i8*, i64 }`（不调用分配器/辅助函数）。
- `verify.rs`（返回值类型/操作数收集）、`dce.rs`（读操作数、纯函数判断）、`print.rs`（`string_as_str(%s)`）、`l-borrow`（读集合/引用收集/move 检查）、`lanc/src/audit.rs`（HIR 遍历）同步新节点/新 Rvalue。

## 3. 回归（checks 319→320 + 1 ignored；全仓 1271→1272）

- `crates/lanc/tests/checks.rs::string_ref_cast_to_str_reads_ptr_and_len`：
  - `let s = string_from("hello")`；`let a: &str = &s as &str`；`strlen(a)` = 5；`string_eq_str(string_from("hello"), a)` = true（内容比较）；
  - `let mut m = string_from("hi")`；`let b: &str = &mut m as &str`；`strlen(b)` = 2；
  - 返回 `n + k` = **7**（`--run` 退出 7；证明 ptr/len 与内容正确，非假值）；
  - 负例 `&mut s as &mut str`、`&x as &str`（`x: i64`）→ `--check` 退出 1 且含 `E-CAST-INVALID`。
- 既有 `&[T;N] as &[T]`、胖引用负例、DAP 字段切片测试保持通过；全仓 1271→**1272**；诊断码 99 不变。
- 首次运行 `E-MISSING-RETURN`：Man 的 if/else 内 `return` 不视为函数末尾返回；改 `let mut r = 99; if eq { r = n+k }; return r` 后通过（实现无改动）。
- 验证命令：`cargo test -p lanc --test checks string_ref_cast_to_str_reads_ptr_and_len`（通过）、`cargo clippy --workspace --all-targets -- -D warnings`（通过）；全量门/报告/CI/release 见 21 §193 与 `status/manifest.json`。

## 4. 规范/文档

- 06 章：C6-4 注明显式 unsizing（`SliceFromArray`/`StrFromString`）；`str` 布局行、§3.6.1 转换表、§3.6.5 合法性说明补 `&String`/`&mut String as &str` 与胖引用限制。
- 08 章：HIR 变体增长说明加 `StrFromString`；`as` 推断行补显式 unsizing 节点。
- 17/21/待修/HANDOFF/manifest/AGENTS/滚动交接（本轮收口）。

## 5. 仍没做（不假装）

- 函数实参隐式 `&String` → `&str`（与切片实参强转不同，本轮只做显式 `as`）；
- `&mut String as &mut str`（无 `&mut str` 目标）；
- `&String as &dyn Trait`/`&String as &[u8]` 等其它胖引用转换仍 `E-CAST-INVALID`；
- 其它 `&T` → `&dyn`/unsizing 组合、`Box<str>`/`String` 切片等未做；
- 借用检查未因 `StrFromString` 增加新规则（依赖既有引用借用）。
