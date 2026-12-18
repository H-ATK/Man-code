# `vec_insert` / `vec_remove`（2026-12-18，第 227 轮）

> 待修清单“Vec 其余内建”里的 `vec_insert`/`vec_remove`。本轮实现：
> `vec_insert(v, index, value)`（`0 <= index <= len`，可插到末尾；可能增长）；`vec_remove(v, index) -> T`（`index < len`，返回被移除元素）。
> owned 元素全程按 move 语义（memmove 移位、不复制/不双 free）。

## 1. 语义

- `vec_insert(v, index, value)`：
  - `v` 必须是可变地点（`let mut v` / `&mut Vec<T>` 的自动解引用？本轮按现有内建规则：直接 `Vec<T>` 可变地点）；
  - `index` 必须 `usize`；**运行期 `index <= len`**（`index == len` 等价 append；`index > len` → trap/panic；与 Rust 一致）；
  - `value` 类型必须 `T`（与 `vec_push`/`vec_set` 一致做 `&String`/`&mut String`→`&str` 隐式强转）；**owned 值是 move 进 Vec**（插入后源不可再用，`E-USE-AFTER-MOVE`）；
  - 容量不足时按 push 同规则倍增（`cap*2`，最小 4）；`malloc` 失败 → panic（有定义失败，不静默丢元素）；增长在移位前完成（失败不破坏原 Vec）；
  - 把 `[index..len)` 右移一位（`llvm.memmove`，对 owned 元素只移动字节、不复制所有权），在 `index` 处存入 `value`，`len+1`；cap/缓冲保留；
- `vec_remove(v, index) -> T`：
  - `v` 可变地点；`index` 必须 `usize`；**运行期 `index < len`**（`index >= len` → trap/panic；空 Vec 必 trap）；
  - 取出 `index` 处元素返回（owned 元素 = **move 给调用方**；Copy 元素 = 复制）；`[index+1..len)` 左移一位（`llvm.memmove`）；`len-1`；不缩小容量/缓冲；
- CS（临界区）效果：`vec_insert` 可能增长分配 → `E-CS-EFFECT`（“`vec_insert` 可能分配”，与 `vec_push` 同类）；`vec_remove` 只做 memmove、不分配 → CS 内允许（与 `vec_pop` 同类）；
- 与既有内建关系：`vec_push`（尾插）、`vec_pop`（尾删）、`vec_set`（覆盖+析构旧值）、`vec_clear`/`vec_free`（226 逐个析构）；`vec_get` 非 Copy 仍 `E-UNSUPPORTED`（225）；
- Copy 元素（`Vec<i64>`/`Vec<&str>` 等）与 owned 元素（`Vec<String>`/`Vec<Vec<T>>`）都支持；`Vec` 下标（223/224）不变。

## 2. 实现

- **HIR**（`crates/l-hir/src/hir.rs`、`resolve.rs`）：`VecBuiltin::{Insert, Remove}`；`"vec_insert"`/`"vec_remove"` 名字映射（`Callee::Vec`）；
- **Checker**（`crates/l-hir/src/check.rs`）：
  - `Insert`：3 参；第一参 `Vec<T>` 且可变地点；下标 `usize`；值期望 `T`（含 `&String`→`&str` 隐式强转）；返回 unit；
  - `Remove`：2 参；第一参 `Vec<T>` 且可变地点；下标 `usize`；返回 `T`；
  - 诊断沿用 `E-WRONG-ARITY`/`E-TYPE-MISMATCH`（“vec_insert 需要 3 个参数…”“第一参必须是可变地点…”“vec_insert 的下标”等）。
- **MIR**（`crates/l-mir/src/mir.rs`、`lower.rs`）：`Rvalue::VecInsert { vec, index, value, elem, ret }`、`Rvalue::VecRemove { vec, index, elem, ret }`；`lower.rs` 从 `args[0].ty` 取 `TyData::Vec(elem)`；`VecInsert` 对值调 `mark_operand_moved`（owned 值 move 进）；`VecRemove` 返回类型 = elem；
- **DCE/print/verify**（`crates/l-mir/src/dce.rs`/`print.rs`/`verify.rs`）：标记 `vec/index/value` 读与 `vec` 写；打印 `vec_insert(...)`/`vec_remove(...)`；返回类型、used locals 收集；CS 效果仅 `VecInsert` 报“可能分配”；
- **借用/移动**（`crates/l-borrow/src/check.rs`、`move_check.rs`）：操作数收集（`index`/`value`）；`VecInsert` 的 owned `value` 标 moved（与 `VecSet`/`VecPush` 同规则）；`VecRemove` 不标 Vec moved（Vec 仍可用）；
- **Codegen**（`crates/l-codegen-llvm/src/emit.rs`）：
  - `emit_vec_helpers` 收集 `VecInsert`/`VecRemove` 的元素类型，按元素生成
    `@__man_vec_insert_<id>(ptr %v, i64 %idx, T %val)` 与 `@__man_vec_remove_<id>(ptr %v, i64 %idx) -> T`；
  - insert helper：`idx > len` → trap；`len >= cap` 时倍增（`malloc` + `memcpy` + `free`，失败 panic）；`memmove` 右移 `[idx..len)`；`store val`；`len+1`；
  - remove helper：`idx >= len` → trap；`load val`；`memmove` 左移 `[idx+1..len)`；`len-1`；返回 `val`；
  - `Rvalue::VecInsert`/`VecRemove` 调用 helper（`place_addr` 取 Vec 地址、`emit_operand` 取 index/value）。
- 文档：13 章 §13.4、手册 `Vec` 速查补 `vec_insert`/`vec_remove`；证据本文件。

## 3. 回归（checks 332→334；全仓 1293→1295）

- `crates/lanc/tests/checks.rs::vec_insert_and_remove_runs`（新）：
  - Copy：`Vec<i64>` push 1,3 → `vec_insert(v,1,2)` → `vec_remove(v,1)`=2 → `vec_remove(v,0)`=1 → `vec_get(v,0)`=3、len=1 → `2+1*10+3*100+1*1000=1312` → exitCode **32**（1312 % 256）；
  - Owned：`Vec<String>` push "bb","dd" → `vec_insert(s,1,"cc")` → `vec_remove(s,0)`="bb" → `vec_remove(s,0)`="cc" → `vec_remove(s,0)`="dd" → len=0 → `2+2*10+2*100+0=222` → exitCode **222**；无崩溃/无 leak/无 double free；
- `crates/lanc/tests/checks.rs::vec_insert_remove_rules_and_traps`（新）：
  - 不可变 Vec `vec_insert`/`vec_remove` → `E-TYPE-MISMATCH`+“可变地点”；
  - i64 下标 → `E-TYPE-MISMATCH`+“vec_insert 的下标”；
  - `vec_insert(v, 0, s)` 后 `let x = s` → `E-USE-AFTER-MOVE`（owned 值 move）；
  - CS 内 `vec_insert` → `E-CS-EFFECT`+“vec_insert”；
  - 越界 trap：`vec_insert(v, 5usize, 7)`（len 1）→ 2 秒不退出（trap）；`vec_remove(v, 5usize)`（len 1）→ 2 秒不退出（trap）；各整树 kill；
- 手工探针：insert/remove 组合（copy+owned）→ 退出码 0（2,221,312 % 256 = 0）；`Vec<i64>` 单独 → 32；`Vec<String>` 单独 → 222；
- 既有 332 checks / 全仓 1293 全过；checks 332→**334**、全仓 1293→**1295**；诊断码 99 不变（复用既有码）。

## 4. 本地门 / 报告 / CI

- **本地门**（最终）：exit 0 / **1295** / 93 result 行 / 诊断码 99 / 全门 **599.3s**（含 Linux musl 交叉 check 通过）；conformance 13 / 79.44s；探针 8 / 2.43s；DAP 27 / 9.34s；test_cmd 14 / 4.09s；checks 334 + 1 ignored / 161.62s；**门后孤儿 0**。
- **报告**：首跑（`dd152d3`）13 / 78.1s / 探针 2.46s / wall 83.07s；**收口重跑（`ba54f9e`）13 / 78.64s / 探针 2.64s / wall 84.12s**；groups 211/211 / ELF true / grammar 4。
- **CI/release**：`ba54f9e` → release run `50219317461` **success**（`dev-latest` Linux full **173,539,190 B**，digest `sha256:dfe77be0...` 与 `SHA256SUMS-linux` 一致）；CI run `50219317381` **success**（Windows 1295 项全过 + Ubuntu 绿）。

## 5. 仍没做（不假装）

- `vec_insert`/`vec_remove` 只接受直接 `Vec<T>` 可变地点；`&mut Vec<T>` 作为参数时 `v` 是 `&mut Vec`（自动解引用未做）——与 `vec_push`/`vec_set` 一致的限制；
- 无 `vec_insert` 的 `&mut Vec` 隐式解引用、无 `vec_reserve`/`with_capacity`/`shrink_to_fit`；
- `vec_remove` 不缩小容量（与 Rust `Vec::remove` 相同保留 cap）；`vec_insert` 不提供 `try_insert`（OOM=panic）；
- 越界 panic 无索引/长度消息（trap，与 vec_get/push 一致）；`vec_insert` 不检查常量越界（运行期才知道 len）；
- `vec_get` owned 仍拒绝；`Vec` 切片 `v[a..b]`、`&&Vec<T>`、`vec_iter` 等仍未做；`vec_clear`/`vec_free` 特殊元素（`Shared`/`CriticalSection`/Cap）析构语义未专门验证；`vec_pop`/`vec_remove` 返回值被直接丢弃是否析构未审；
- 聚合 `==` 语义、`&mut str`、DAP 复合表达式/`Vec` 各层、`lanc test` 参数化/跨文件 fixture、P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
