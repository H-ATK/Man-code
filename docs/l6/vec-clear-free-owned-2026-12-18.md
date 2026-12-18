# `vec_clear` / `vec_free` 对 owned 元素逐个析构（2026-12-18，第 226 轮）

> 第 225 轮发现 `Vec` 非 Copy 元素所有权问题并修了 `vec_get`/`vec_set`，但把 `vec_clear`/`vec_free` 暂时**明确拒绝**
>（旧行为：`vec_clear` 只把 len 归零、`vec_free` 只 free 缓冲区，owned 元素全部泄漏）。
> 本轮把这两个内建真正做对：MIR 携带元素类型，先逐个析构元素，再归零/释放。

## 1. 语义（第 226 轮起）

- `vec_clear(v)`：对 `v[0..len]` 每个元素调用其 drop glue（`String`→free、内部 `Vec`→递归、结构体→字段逆序…），然后把 `len` 置 0；**cap/缓冲区保留**（可继续 `vec_push` 复用）；Copy 元素无析构、直接 len 0（行为与之前一致）；v 仍可用；
- `vec_free(v)`（仍须 `unsafe`，D75）：先对 `v[0..len]` 每个元素跑 drop glue，再 `free` 缓冲区；move 检查把 `v` 标为 moved，作用域结束不会再析构（不双 free）；对空 Vec 只是 free 缓冲；
- `vec_get(v, i)`：维持第 225 轮规则——非 Copy 元素明确 `E-UNSUPPORTED`（双 free 风险）；owned 元素用 `vec_pop`（move 出）/`vec_set`（析构旧值+存新值）/`vec_clear`/`vec_free`；
- `vec_set`（225）：非 Copy 元素先析构旧值再存新值；`vec_pop`：move 出；`vec_push`：move 进；
- Copy 元素（`Vec<i64>`/`Vec<&str>` 等）的所有内建行为不变；`Vec` 下标（223/224）不变。

## 2. 实现

- **MIR**（`crates/l-mir/src/mir.rs`）：
  - `VecClear { vec, elem: TyId, ret }`、`VecFree { value, elem: TyId, ret }` —— 携带元素类型（供 codegen 决策析构；其余 crate 的匹配多用 `..`，`verify/dce/print/move_check` 无需改逻辑）；
  - `crates/l-mir/src/lower.rs`：`VecBuiltin::Free`/`Clear` 从 `args[0].ty` 取 `TyData::Vec(elem)` 填入（非 Vec 兜底为 `ty`，checker 已保证是 Vec）；`VecFree` 仍 `moved.insert` 源局部；`VecClear` 仍 lower 地点 `args[0]`。
- **Codegen**（`crates/l-codegen-llvm/src/emit.rs`）：
  - `collect_drop_types`：扫描 `Rvalue::VecSet | VecClear | VecFree` 的 `elem`，确保元素类型 drop helper（如 `__man_drop_<String>`、`__man_drop_<Vec<i64>>`）一定生成；
  - `emit_vec_helpers`：收集 `VecClear`/`VecFree` 的 elem，为**需要析构**的元素生成
    `@__man_vec_drop_elems_<id>(ptr %data, i64 %len)`：`for i in 0..len { drop(data + i*size) }`；
  - `Rvalue::VecClear`：`needs_drop(elem)` 时 load `ptr`/`len` → 调 `@__man_vec_drop_elems_<elem>`；然后 `store i64 0, len`；
  - `Rvalue::VecFree`：extract `ptr`（及 `len`，若 `needs_drop`）→ 调 `@__man_vec_drop_elems_<elem>` → `free(ptr)`；
  - 元素不需析构（Copy）时：`VecClear` 仅置 len 0、`VecFree` 仅 free（与原行为相同，不生成额外 helper）。
- **Checker**（`crates/l-hir/src/check.rs`）：移除 225 轮对 `vec_clear`/`vec_free` 非 Copy 元素的 `E-UNSUPPORTED` 拒绝（`vec_free` 的 `unsafe` 要求不变）；`vec_get` 非 Copy 拒绝保留。
- 文档：13 章 §13.4、手册 `Vec` 速查更新；证据本文件。

## 3. 回归（checks 331→332；全仓 1292→1293）

- `crates/lanc/tests/checks.rs::vec_owned_element_ops_are_sound`（225 测试扩展）：
  - 原 pop/set 路径 base=51（"yo"2*10+"hello"5+len0+"bb"2*10+"longer"6）；
  - 新增：`Vec<String>` "aa"/"bbb" → `vec_clear` → `vec_len`=0 → push "z" → `vec_len`=1 → `vec_pop` → 1；`unsafe { vec_free }`（1 个元素，析构后释放）；`Vec<String>` "qq"/"rrr" → `vec_free`（2 个元素）；`Vec<Vec<i64>>` push `[1]` → `vec_clear` → push `[2]` → `vec_len`=1 → `vec_free`；合计 **63**（exitCode 63），无崩溃/无泄漏；
  - 静态：`vec_get` 非 Copy 仍 `E-UNSUPPORTED`+“会复制 owned 元素”；`Vec<String>` 的 `vec_clear` 与 `Vec<Vec<i64>>` 的 unsafe `vec_free` 通过 `--check`；`Vec<i64>` 四内建仍通过；
- `crates/lanc/tests/checks.rs::vec_owned_clear_and_free_drop_elements`（新）：运行级 `Vec<String>` "aa"/"bbb" → `vec_clear` → len=0 → push "z" → len=1 → `vec_free`；`Vec<Vec<i64>>` push `[7]` → `vec_clear` → len=0 → `vec_free`；`0 + 1*10 + 0*100 = 10`（exitCode 10）；
- 既有 331 checks / 全仓 1292 全过（含 225 `vec_set` 析构旧值、`vec_get` 拒绝、`Vec<i64>` 越界 trap、223/224 下标）；checks 331→**332**、全仓 1292→**1293**；诊断码 99 不变。
- 手工探针（`C:\tmp\vecstr_clearfree.man`）→ exitCode 12（n0=0、n1=1、csl=1、zl=1）。

## 4. 本地门 / 报告 / CI

- **本地门**（最终）：exit 0 / **1293** / 93 result 行 / 诊断码 99 / 全门 **640.1s**（含 Linux musl 交叉 check 通过）；conformance 13 / 122.54s；探针 8 / 11.24s；DAP 27 / 8.48s；test_cmd 14 / 15.98s；checks 332 + 1 ignored / 162.10s；**门后孤儿 0**。（首轮门 clippy `collapsible_match`：`collect_drop_types` 的 `if let` + `match` → 合并模式；修后重跑通过。）
- **报告**：首跑（`fef177d`）13 / 83.35s / 探针 2.47s / wall 88.28s；**收口重跑（`4134c69`）13 / 83.07s / 探针 2.53s / wall 88.31s**；groups 211/211 / ELF true / grammar 4。
- **CI/release**：`4134c69` → release run `50216222304` **success**（`dev-latest` Linux full **173,546,293 B**，digest `sha256:42dd5c74...` 与 `SHA256SUMS-linux` 一致）；CI run `50216222440` **success**（Windows 1293 项全过 + Ubuntu 绿）。

## 5. 仍没做（不假装）

- `vec_get` 对 owned 元素仍未实现（明确拒绝；用 `vec_pop`/`Vec<&T>`）；
- `vec_insert`/`remove`/`iter`、`Vec` 切片 `v[a..b]`、`&&Vec<T>` 下标仍没做；
- `vec_clear`/`vec_free` 对 `Shared`/`CriticalSection`/Cap 等特殊非 Copy 元素的析构语义未专门验证（drop helper 会按其规则跑：`Shared` 无析构、`CriticalSection` 恢复 IF——语义待审）；
- `vec_pop` 返回值被直接丢弃（`let _ = vec_pop(v)`）是否析构未审（可能泄漏、不双 free）；
- `vec_set` 在 `Vec` 缓冲增长/重分配路径未涉及（set 不改 len/cap）；
- 聚合 `==` 语义、`&mut str`、DAP 复合表达式/`Vec` 各层、`lanc test` 参数化/跨文件 fixture、P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
