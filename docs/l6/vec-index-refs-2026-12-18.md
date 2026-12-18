# `&Vec<T>` / `&mut Vec<T>` 下标（2026-12-18，第 224 轮）

> 第 223 轮让值 `Vec<T>` 支持 `v[i]` / `v[i] = x`；但函数参数通常是 `v: &Vec<T>`（只读）或 `v: &mut Vec<T>`（读写），
> 这两种下标仍报“只有数组、切片和 `Vec` 能下标访问”。本轮把 `&Vec<T>`/`&mut Vec<T>` 下标接到同一套规则。

## 1. 语义

- `fn sum(v: &Vec<i64>)` 里 `v[i]` 可读（Copy 元素）；`fn bump(v: &mut Vec<i64>)` 里 `v[i] = x` / `v[i] += x` 可写；
- 下标须 `usize`；运行期查 `len`（先解引用到 Vec 结构体再取 `len`），越界 trap（panic）；
- **仅 Copy 元素**（与第 223 轮一致；`&Vec<String>` 的 `v[0]` 也报 `E-UNSUPPORTED`“不是 Copy…”）；
- 可变性来自类型：`&Vec<T>` 写元素 → `E-ASSIGN-IMMUTABLE`（“不能通过 `&T` 写”）；`&mut Vec<T>` 写允许；
- `&Vec<T>` 只读下标不搬走 / 不消费 Vec；`&mut Vec<T>` 写后调用方可见（同一次运行验证：bump 后 `v[0]+v[1]` 读到新值）；
- `Vec<T>` 值下标（223）、切片 `&[T]` 下标、数组 `[T;N]` 下标行为不变；`&&Vec<T>` 双层引用下标未做。

## 2. 实现

- `crates/l-hir/src/check.rs`（`HirExprKind::Index`）：
  - `base_slice_for_idx` 与 `base_is_slice` 的 `Ref { inner }` 分支由“仅 `Slice`”扩为 `Slice | Vec` → `&Vec`/`&mut Vec` 下标同样期望 `usize`（非 usize → `E-UNSUPPORTED`“切片/Vec 下标必须是 `usize`”）；
  - 返回分支新增 `Ref { inner: Vec(elem) }`：Copy 元素 → `Some(*elem)`；非 Copy → `E-UNSUPPORTED`（同 223 提示）；不支持基类型诊断 help 更新为 `[T; N]`、`&[T]`、`Vec<T>` 或 `&Vec<T>`；
  - 不可变写由既有 `place_mutability`（Index→base；`&T` → No“不能通过 `&T` 写”，`&mut T` → Yes）→ `E-ASSIGN-IMMUTABLE`。
- `crates/l-mir/src/lower.rs`（`lower_expr` 与 `try_place` 两处 Index）：
  - 序列识别扩为 `(seq, vec_deref)`：`Ref{Slice}`/`Slice` → `len_off=size/2`、无解引用；`Ref{Vec}` → `len_off=pointer_bytes` 且 `vec_deref=Some(Vec 类型)`；`Vec` → 直接 `len_off=pointer_bytes`；
  - 读 `len`：`lower_place(base)` 后（`&Vec` 先 `Projection::Deref{ty: Vec}`）再 `Field{len}`；元素地点同理先 Deref 再 `Field{ptr}`→`Deref{elem}`→`Index`；
  - `try_place` 路径用 `try_place(base)`（base 是 `&Vec`/`&mut Vec` 局部/地点）并加同一 `Deref`；下标只求值一次；越界跳共享 trap 块。
- 文档：13 章 §13.4 现状、手册 `Vec` 速查补 `&Vec`/`&mut Vec`；证据 `docs/l6/vec-index-refs-2026-12-18.md`。

## 3. 回归（checks 329→330；全仓 1290→1291）

- `crates/lanc/tests/checks.rs::vec_index_through_refs_and_rules`（新）：
  - 端到端：`sum(v: &Vec<i64>)` 读 `v[0]+v[1]`=3；`bump(v: &mut Vec<i64>)` 写 `v[0]=10`、`v[1]+=5` → `v[0]+v[1]`=17；`total(w: &Vec<&str>)` 读 `w[0].len`5+`w[1].len`2=7；合计 3+17+7=**27**（exitCode 27）；
  - `&Vec` 越界：`fn at(v: &Vec<i64>, i: usize) i64 { return v[i] }` 传 `5usize` → `spawn_run` 2 秒不退出（trap）+ 整树 kill；
  - `fn f(v: &Vec<i64>) { v[0] = 1i64 }` → `E-ASSIGN-IMMUTABLE`；
  - `fn f(v: &Vec<String>) { let x = v[0] }` → `E-UNSUPPORTED` + “不是 Copy”；
- 既有 329 checks / 全仓 1290 全过（含 223 `Vec` 值下标、切片下标、数组 P0 回归）；checks 329→**330**、全仓 1290→**1291**；诊断码 99 不变。

## 4. 本地门 / 报告 / CI

- **本地门**（最终）：exit 0 / **1291** / 93 result 行 / 诊断码 99 / 全门 **450.8s**（含 Linux musl 交叉 check 通过）；conformance 13 / 55.60s；探针 8 / 3.23s；DAP 27 / 3.15s；test_cmd 14 / 5.01s；checks 330 + 1 ignored / 159.65s；**门后孤儿 0**。
- **报告**：首跑（`23a00dc`）13 / 53.69s / 探针 2.84s / wall 59.09s；**收口重跑（`b337dfd`）13 / 53.6s / 探针 2.87s / wall 60.03s**；groups 211/211 / ELF true / grammar 4。
- **CI/release**：`b337dfd` → release run `50192801113` **success**（`dev-latest` Linux full **173,533,804 B**，digest `sha256:288b8ec6...` 与 `SHA256SUMS-linux` 一致）；CI run `50192801109` **success**（Windows 1291 项全过 + Ubuntu 绿）。

## 5. 仍没做（不假装）

- 非 Copy 元素下标（`Vec<String>`/`&Vec<String>` 等；用 `vec_get`/`vec_set` 或 `Vec<&T>`）；
- `&&Vec<T>`/`&&mut Vec<T>` 多层引用下标；`Vec` 切片 `v[a..b]`、`vec_insert`/`remove`/`iter`；`vec_get` 非 Copy move 语义待审；
- 常量下标不做编译期越界判断（Vec 长度运行期）；越界错误不带索引值/长度；
- 聚合 `==` 语义、`&mut str`、DAP 复合表达式/`Vec` 各层、`lanc test` 参数化/跨文件 fixture、P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
