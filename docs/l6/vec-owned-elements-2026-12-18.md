# `Vec` 非 Copy 元素所有权修补（2026-12-18，第 225 轮）

> 本轮不是新语法，而是**安全修复**：排查 `Vec` 内建对 owned 元素（`String`/`Vec`/含 String 聚合）的处理，
> 发现 `vec_get` 会复制 owned 值导致**双 free**（实测 `Vec<String>` + `vec_get` 退出码 **116** 堆损坏），
> `vec_set` 替换时旧元素泄漏，`vec_clear`/`vec_free` 跳过元素析构。按“安全 > 性能 > 简洁 > 易用”修掉。

## 1. 发现的问题（实测）

| 操作 | 旧行为（`Vec<String>` / owned 元素） | 后果 |
|---|---|---|
| `vec_get(v, i)` | helper `load T` 按值返回；调用方本地与 Vec 都拥有同一 `String` 缓冲 | **双 free**（实测 `C:\tmp\vecstr_get.man` 退出码 116；`Vec<String>` 元素需析构） |
| `vec_set(v, i, new)` | 直接 `store T` 覆盖旧元素，不跑旧值析构 | 旧 `String`/内层 Vec 泄漏 |
| `vec_clear(v)` | 只把 `len` 存 0 | 全部元素泄漏 |
| `vec_free(v)`（unsafe） | 只 `free` 缓冲区 | 元素泄漏（`Vec<String>` 元素缓冲全部泄漏） |
| `vec_pop(v)` | `len-1` 后 `load T` 返回 | 正确（owned 元素 move 给调用方；范围结束由调用方 Drop） |
| `vec_push(v, x)` | move 进 Vec（源不可再用） | 正确 |

- `vec_get` 对 Copy 元素（`Vec<i64>`/`Vec<&str>` 等）按值复制无害，保留；
- `Vec<String>` 的元素只能通过 move 进出：`vec_push` 进、`vec_pop` 出；`vec_set` 消耗新值并析构旧值；`Vec<&T>` 可按 Copy 引用读取。

## 2. 修复

- **`crates/l-hir/src/check.rs`**：
  - `VecBuiltin::Get`：非 Copy 元素 → `E-UNSUPPORTED`“`Vec<…>` 的元素不是 Copy，`vec_get` 会复制 owned 元素（双 free）”，help 指 `vec_pop`/`Vec<&T>`/改 Copy 元素；不再编译出会双 free 的代码（Copy 元素不变）；
  - `VecBuiltin::Clear`：非 Copy 元素 → `E-UNSUPPORTED`“`Vec<…>` 的元素不是 Copy（需要析构），`vec_clear` 暂不支持”，help 指 `while vec_len(v) > 0 { let s = vec_pop(v) }`/`drop(v)`/`Vec<&T>`；
  - `VecBuiltin::Free`：非 Copy 元素 → `E-UNSUPPORTED`“`Vec<…>` 的元素不是 Copy，`vec_free` 只释放缓冲区、不会析构元素”，help 指 `drop(v)`/先 `vec_pop` 取走/`Vec<&T>`；`unsafe` 要求不变；
  - `VecBuiltin::Set`：保持允许 owned 元素（新值 move 进、旧值由 codegen 析构）；`VecBuiltin::Pop`/`Push` 不变。
- **`crates/l-codegen-llvm/src/emit.rs`**：
  - `collect_drop_types`：扫描 `Rvalue::VecSet { elem, .. }` 把元素类型加入 drop helper 需求（否则“只有 vec_set、无显式 Drop”的程序会缺 `__man_drop_<elem>` 符号）；递归逻辑仍覆盖 Struct 字段 / Vec 元素 / Array / Tuple；
  - `__man_vec_set_<id>` helper：若元素 `needs_drop`，在 `%addr` 计算后、`store` 前调用 `@__man_drop_<elem>(ptr %addr)` → **旧元素先析构再覆盖**；Copy 元素路径不变（无 drop 调用）；
  - `vec_get` helper 不变（checker 已保证只对 Copy 元素生成）；`vec_clear`/`vec_free` 不变（checker 已拒绝 owned 元素）。
- 文档：13 章 §13.4 现状、手册 `Vec` 速查补“owned 元素用 `vec_pop`/`vec_set`；`vec_get`/`vec_clear`/`vec_free` 限 Copy 元素”；证据 `docs/l6/vec-owned-elements-2026-12-18.md`。

## 3. 语义（第 225 轮后）

- `Vec<T>`（`T` 非 Copy，如 `String`/`Vec<...>`/含 String 结构体）：
  - `vec_push(v, x)` move 进；`vec_pop(v)` move 出（空 Vec panic）；`vec_set(v, i, x)` 析构旧元素 + 存入新值（越界 panic）；`vec_len`；`drop(v)` 作用域结束逐个析构并释放缓冲；
  - `vec_get`/`vec_clear`/`vec_free` 对非 Copy 元素 → `E-UNSUPPORTED`（明确拒绝，不静默泄漏/不双 free）；
  - 只读访问用 `Vec<&T>`（Copy 引用）或 `vec_pop` 取走；
- `Vec<T>`（`T` Copy：i64/&str/&Point/全 Copy 结构体等）：`vec_get`/`vec_set`/`vec_clear`/`vec_free` 全部照旧；`v[i]`（223）/`&Vec`/`&mut Vec` 下标（224）照旧；
- `Vec<Vec<i64>>` 等嵌套 owned 元素：`vec_set` 旧内层 Vec 由 `__man_drop_<vec>` 递归析构（手工探针：push `[1]` → set 成 `[2]` → pop → `vec_get`=2 + len=1 → 退出码 **3**）。

## 4. 回归（checks 330→331；全仓 1291→1292）

- `crates/lanc/tests/checks.rs::vec_owned_element_ops_are_sound`（新）：
  - 运行级（exitCode **51**）：`Vec<String>` push "hello"/"yo" → `vec_pop` 两次（"yo"2、"hello"5、len 0）→ `vec_set(w, 0, "longer")` 替换 "aaa" 后 `vec_pop` 两次（"bb"2、"longer"6）→ `2*10+5+0+2*10+6 = 51`；旧值 "aaa" 在 `vec_set` 中析构、进程无崩溃；
  - 静态：`Vec<String>` 的 `vec_get` → `E-UNSUPPORTED`+“会复制 owned 元素”；`vec_clear` → `E-UNSUPPORTED`+“需要析构”；`vec_free`（unsafe）→ `E-UNSUPPORTED`+“不会析构元素”；
  - Copy 元素正例：`Vec<i64>` 的 `vec_get`/`vec_set`/`vec_clear`/`vec_free` 仍通过 `--check`；
- 既有 330 checks / 全仓 1291 全过（含 `vec_get` 越界 trap、`vec_push`/`vec_pop`、`Vec<String>` push move、`Vec<&str>` 隐式强转、223/224 下标）；checks 330→**331**、全仓 1291→**1292**；诊断码 99 不变（未新增诊断码，用既有 `E-UNSUPPORTED`）。
- 手工探针：旧崩溃程序（`Vec<String>` + `vec_get`）现在 `--check` 报 `E-UNSUPPORTED`；`Vec<Vec<i64>>` `vec_set` → exitCode 3。

## 5. 本地门 / 报告 / CI

- **本地门**（最终）：exit 0 / **1292** / 93 result 行 / 诊断码 99 / 全门 **534.3s**（含 Linux musl 交叉 check 通过）；conformance 13 / 88.25s；探针 8 / 2.44s；DAP 27 / 10.04s；test_cmd 14 / 3.93s；checks 331 + 1 ignored / 161.37s；**门后孤儿 0**。（首轮门 clippy `collapsible_if`：`collect_drop_types` 嵌套 `if let` → 合并模式；修后重跑通过。）
- **报告**：首跑（`39640e5`）13 / 88.36s / 探针 2.86s / wall 93.4s；**收口重跑（`8163996`）13 / 91.17s / 探针 3.25s / wall 97.48s**；groups 211/211 / ELF true / grammar 4。
- **CI/release**：`8163996` → release run `50197536081` **success**（`dev-latest` Linux full **173,535,072 B**，digest `sha256:66b8a7b6...` 与 `SHA256SUMS-linux` 一致）；CI run `50197536211` **success**（Windows 1292 项全过 + Ubuntu 绿）。

## 6. 仍没做（不假装）

- `vec_clear`/`vec_free` 对 owned 元素**未实现**（明确拒绝，不是已支持）；若要支持需 MIR `VecClear`/`VecFree` 携带元素类型并生成析构循环（后续轮）；
- `vec_get` 对 owned 元素未实现（不做“复制/搬出”语义；用 `vec_pop`/`Vec<&T>`）；
- `vec_insert`/`remove`/`iter`、`Vec` 切片 `v[a..b]`、`&&Vec<T>` 下标仍没做；
- `set` 对 `Vec<Shared<T>>`/`Vec<CriticalSection>` 等特殊非 Copy 元素的析构语义未专门验证（drop helper 会按其规则跑；`Shared` 无析构、`CriticalSection` 析构恢复 IF——语义待审）；
- `vec_pop` 返回 owned 值若被丢弃（如 `let _ = vec_pop(v)`）是否析构未审（可能泄漏，不双 free）；
- 聚合 `==` 语义、`&mut str`、DAP 复合表达式/`Vec` 各层、`lanc test` 参数化/跨文件 fixture、P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
