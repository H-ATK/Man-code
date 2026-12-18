# `vec_with_capacity(n) -> Vec<T>`（2026-12-18，第 236 轮）

> 用户 2026-12-18“继续。并每轮结束后自动下一轮。优先修理待修清单任务”；续期 90→100。
> 第 236 轮（项目 94/100；目标 4/10）按待修清单 / 90 轮审计“Vec 后续（`vec_reserve`/`with_capacity`/`shrink_to_fit`）”补
> **`vec_with_capacity`**；第 234 轮已有 `vec_capacity`/`vec_reserve`/`vec_shrink_to_fit`；`try_reserve`/`drain`/`retain`/`iter` 仍未做。

## 1. 语义

- **`vec_with_capacity(n) -> Vec<T>`**：返回 `{ptr, len=0, cap=n}` 的 `Vec<T>`；
  - `T` 由**期望类型**决定（`let v: Vec<i64> = vec_with_capacity(8usize)`；无上下文 → `E-INFER-AMBIGUOUS` “无法推断 `Vec<T>` 的元素类型：需要类型上下文”）；
  - `n` 须 `usize`（类型不符 → `E-TYPE-MISMATCH` “vec_with_capacity 的容量”）；参数个数不是 1 → `E-CALL-ARITY`；
  - `n == 0` → 不分配（`ptr = null, len = 0, cap = 0`，与 `vec_new()` 相同）；
  - `n > 0` → `malloc(n * size)`；`n * size` 溢出（`n > usize::MAX / size`）→ panic；`malloc` 失败 → panic（OOM 策略，与 `vec_push` 一致）；
  - 可能分配 → CS 内报 `E-CS-EFFECT`（点名 `vec_with_capacity`）；不引入新诊断码；
  - 返回的 Vec 与其它 Vec 操作完全兼容：`vec_push` 不再增长直到 `len == cap`；`vec_capacity` 初始为 `n`；`vec_reserve`/`vec_shrink_to_fit`/`vec_len`/`vec_pop`/`vec_clear`/`vec_free` 等正常；Copy/owned 元素均可；
- 与 `vec_new()` 的区别：`vec_new()` 总是 `{null,0,0}`；`vec_with_capacity(n)` 预分配（避免后续 push 首次增长）。

## 2. 实现

- **HIR/check**：`hir.rs` `VecBuiltin::WithCapacity`；`resolve.rs` 名字 `vec_with_capacity`；`check.rs` 臂：
  - arity 1（否则 `E-CALL-ARITY` “`vec_with_capacity` 需要 1 个参数：`vec_with_capacity(n)`”）；
  - 第一参 `infer(Some(usize))` + `expect`（“vec_with_capacity 的容量”）；
  - 结果类型取期望 `expected`（必须 `Vec<T>`；否则 `E-INFER-AMBIGUOUS` + help “写 `let v: Vec<i64> = vec_with_capacity(8usize)`”）；
- **MIR/lower**：`mir.rs` `Rvalue::VecWithCapacity { n, elem, ty }`；`lower.rs` 臂（elem 取结果类型 `ty` 的 `Vec(e)`；`n` 用 lowered 第一参）；
- **verify/dce/print/borrow**：
  - verify：返回类型 `ty`；used locals `n`；CS 效果 `vec_with_capacity` → “`vec_with_capacity` 可能分配”；
  - dce：`n` 读、不纯；
  - print：`vec_with_capacity(n)`；
  - l-borrow check：操作数 `n`；move_check：`check_operand(n)`；
- **codegen（`emit.rs`）**：
  - `emit_vec_helpers` 收集 `with_caps`（按 elem id），生成 `@__man_vec_with_capacity_<id>(i64 %n) -> {ptr,i64,i64}`：
    - `n == 0` → `ret {ptr,i64,i64} zeroinitializer`（不分配）；
    - `n > usize::MAX/size` → panic；否则 `malloc(n*size)`，null → panic；成功 → `insertvalue` 得 `{buf, 0, n}`；
  - `Rvalue::VecWithCapacity`：`emit_operand(n)` + 调 helper，返回类型 `{ ptr, i64, i64 }`。

## 3. 回归（checks 339→340；全仓 1305→1306）

- `crates/lanc/tests/checks.rs::vec_with_capacity_runs_and_rules`（新）：
  - Copy：`let mut v: Vec<i64> = vec_with_capacity(8usize)` → cap=8 → push 3 → len=3 → `vec_shrink_to_fit` → cap=3；
  - 空：`vec_with_capacity(0usize)` → cap=0 → push 1 → cap=4（首次增长走正常倍增）；
  - Owned：`let mut s: Vec<String> = vec_with_capacity(4usize)` → push "aa","bbb" → cap=4 → `vec_reserve(s,10)`（need 12 → 16）→ `vec_shrink_to_fit` → cap=2 → pop 两次（"bbb" 3、"aa" 2）；
  - 输出 `copy 8 3 3 | empty 0 4 | owned 4 16 2 3 2`（exit 0，元素内容/析构正确）；
  - `--check`：无期望类型 → `E-INFER-AMBIGUOUS`+`vec_with_capacity`；`vec_with_capacity(8i64)` → `E-TYPE-MISMATCH`+`vec_with_capacity`；`vec_with_capacity()` → `E-CALL-ARITY`+`vec_with_capacity`；CS 内 → `E-CS-EFFECT`+`vec_with_capacity`；
  - 手工探针同；`vec_with_capacity` 初始 cap 8/0/4、reserve→16、shrink→3/2、元素长度 3/2 均符合；
- 既有 339 checks / 全仓 1305 全过；checks 339→**340**、全仓 1305→**1306**；诊断码 99 不变。

## 4. 本地门 / 报告 / CI

- **本地门**（最终）：exit 0 / **1306** / 93 result 行 / 诊断码 99 / 全门 **644.5s**（含 Linux musl 交叉 check 通过）；conformance 13 / 99.50s；探针 8 / 2.88s；DAP 30 / 10.46s；test_cmd 16 / 5.64s；checks 340 + 1 ignored / 163.63s；**门后孤儿 0**；clippy 0。
- **报告**：首跑（`379b880`）13 / 99.76s / 探针 2.90s / wall 106.5s；**收口重跑（`2e21e32`）13 / 94.19s / 探针 2.84s / wall 99.47s**；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`2e21e32` → release run `50277516432` **success**（`dev-latest` Linux full **173,547,054 B**，digest `sha256:1edaf211...` 与 `SHA256SUMS-linux` 一致）；CI run `50277516290` **success**（Windows 1306 项全过 + Ubuntu 绿）。

## 5. 仍没做（不假装）

- `try_reserve`（`Result` 语义的 OOM）、`drain`/`retain`/`iter`、`Vec` 切片 `v[a..b]`、`&&Vec<T>` 下标、`&mut Vec<T>` 内建自动解引用、`vec_get` owned 设计、`with_capacity` 的 `Vec::with_capacity` 方法形式（当前是自由函数 `vec_with_capacity`）；
- `n*size` 溢出用 `usize::MAX/size` 静态界检查（64 位目标；32 位目标仍按 i64/64 位容量语义，未做 32 位专项）；OOM 为 panic（非 `try_`）；
- `vec_clear`/`vec_free` 特殊元素（`Shared`/`CriticalSection`/Cap）析构语义未专门验证；
- DAP 剩余（`*p.f()`/方法调用、`(*p + 1)`、`*p + 1 + *q`、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、跨平台/裸机、`&mut str` 显示、`Vec<*const T>` 元素自动解引用）；`lanc test` 字符串/聚合比较断言、断言宏/格式化消息、参数化、跨文件 fixture；`str` 写入/比较；聚合 `==`；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
