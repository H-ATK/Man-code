# GL-07 / R-04 BI 内建名契约对照报告（自动生成：gl-07-bi-contract-2026-12-22）

> 生成时间：2026-12-22T13:48:02.9899542+08:00；基线 git HEAD：`8951e5c3`（工作树含并行 AI 文件；非发布/Gate 声明）。
> 由 `scripts/contract-bi.ps1` **只读**生成（不写 03/18/源码）；是**对照/清单**，不是单一源生成器。

## 1. 计数与 BI 编号

| 项 | 值 |
|---|---|
| 03 表 BI 行数 | 32 |
| 03 标题计数声明 | 32 |
| 18 §7 标题计数 | 32 条 / BI-01..BI-32 |
| 18 §1 计数声明 | 25 |
| 18 §7 引用 BI 编号 | 32 个 |
| 源码内建函数（resolve match + Box::new + layout） | 121 |
| 源码内建类型（scalar/generic/parser/resolve/types） | 31 |
| 源码内建形式（语法级） | ?、@、asm |

## 2. 发现（fail / warn / info）

| 级别 | id | 说明 |
|---|---|---|
| info | `bi03_row_cells` | 03 BI rows without 5 cells (编号\|名称\|类别\|规则\|状态): BI-30(4 cells) |
| fail | `bi18_sec1_vs_sec7` | 18 §1 says 内建名索引（25） but §7 says 32 条（BI-01..BI-32） |
| warn | `names_only_in_03` | names in 03 BI table but not in 18 §7: user_ptr_addr, user_ptr_from, user_read_bytes_checked, user_slice_addr, user_slice_from, user_write_bytes_checked |
| info | `names_not_found_in_source` | 03 BI names not found by the parsed source sets (planned / not implemented / or extraction gap): Arc, Cell, CStr, c-str, fmt::write, log, MaybeUninit, Rc, RefCell |
| info | `source_only_functions` | builtin function names in resolve.rs/parser not listed in 03 BI table (BI is a 32-item concept index, not a full function list): alloc, atomic_cmpxchg_u32, atomic_cmpxchg_u64, atomic_fetch_add_u32, atomic_fetch_add_u64, atomic_load_u32, atomic_load_u64, atomic_store_u32, atomic_store_u64, atomic_xchg_u32, atomic_xchg_u64, cap_derive, cap_revoke, cap_valid, drop, fence, free, kprint, mmio_new, mmio_read, mmio_write, str_contains, str_ends_with, str_eq, str_find, str_rfind, str_starts_with, str_trim, string_capacity, string_clear, string_eq, string_eq_str, string_free, string_from, string_insert, string_len, string_new, string_pop, string_push_char, string_push_str, string_remove, string_reserve, string_shrink_to_fit, string_truncate, string_try_reserve, user_copy_in, user_copy_in_checked, user_copy_out, user_copy_out_checked, user_ptr_in_range, user_read_checked, user_slice_in_range, user_write_checked, vec_capacity, vec_clear, vec_contains, vec_drain, vec_free, vec_get, vec_insert, vec_len, vec_new, vec_pop, vec_position, vec_push, vec_remove, vec_reserve, vec_retain, vec_reverse, vec_set, vec_shrink_to_fit, vec_sort, vec_swap_remove, vec_truncate, vec_try_reserve, vec_with_capacity, volatile_new, volatile_read, volatile_write |

合计：**fail=1，warn=1，info=3** → DRIFT。

## 3. 03 ↔ 18 名称差

- 仅 03 有：`user_ptr_addr`、`user_ptr_from`、`user_read_bytes_checked`、`user_slice_addr`、`user_slice_from`、`user_write_bytes_checked`
- 仅 18 有：无
- 18 §7 未引用 BI 编号：无

## 4. 源码覆盖（03 的 32 条 BI 名称）

- 被源码集覆盖：**75/84**
- 源码未找到（规划/未实现或抽取缺口）：`Arc`、`Cell`、`CStr`、`c-str`、`fmt::write`、`log`、`MaybeUninit`、`Rc`、`RefCell`
- 源码有而 03 BI 表未列的内建函数（BI 是概念索引，非全量函数清单）：`alloc`、`atomic_cmpxchg_u32`、`atomic_cmpxchg_u64`、`atomic_fetch_add_u32`、`atomic_fetch_add_u64`、`atomic_load_u32`、`atomic_load_u64`、`atomic_store_u32`、`atomic_store_u64`、`atomic_xchg_u32`、`atomic_xchg_u64`、`cap_derive`、`cap_revoke`、`cap_valid`、`drop`、`fence`、`free`、`kprint`、`mmio_new`、`mmio_read`、`mmio_write`、`str_contains`、`str_ends_with`、`str_eq`、`str_find`、`str_rfind`、`str_starts_with`、`str_trim`、`string_capacity`、`string_clear`、`string_eq`、`string_eq_str`、`string_free`、`string_from`、`string_insert`、`string_len`、`string_new`、`string_pop`、`string_push_char`、`string_push_str`、`string_remove`、`string_reserve`、`string_shrink_to_fit`、`string_truncate`、`string_try_reserve`、`user_copy_in`、`user_copy_in_checked`、`user_copy_out`、`user_copy_out_checked`、`user_ptr_in_range`、`user_read_checked`、`user_slice_in_range`、`user_write_checked`、`vec_capacity`、`vec_clear`、`vec_contains`、`vec_drain`、`vec_free`、`vec_get`、`vec_insert`、`vec_len`、`vec_new`、`vec_pop`、`vec_position`、`vec_push`、`vec_remove`、`vec_reserve`、`vec_retain`、`vec_reverse`、`vec_set`、`vec_shrink_to_fit`、`vec_sort`、`vec_swap_remove`、`vec_truncate`、`vec_try_reserve`、`vec_with_capacity`、`volatile_new`、`volatile_read`、`volatile_write`

## 5. 口径/限制（如实）

- **不是单一源生成器**：03 BI 表是“32 条概念索引”（类型 + 函数 + 形式），18 §7 是压缩索引；源码的 117+ 内建函数名并不都在 BI 表（`vec_*`/`string_*`/`str_*`/`user_*`/`atomic_*`/`volatile_*`/`mmio_*` 等）；因此本脚本只把“源码集”用于覆盖参考，不把“源码有而 BI 无”当 fail。
- **抽取是启发式**：源码函数名取自 `resolve.rs` 的 `L8b-3..L9a` match + `Box::new` 别名 + parser 布局内建；类型取自 `ScalarTy::from_keyword`、`lower_generic_type`、parser 特殊名、`CriticalSection`/`Format`/`!` 证据；形式（`asm`/`?`/`@`）按 parser 关键字探测。
- **fail 仅用于客观不一致**（计数/id/18 §1↔§7 等）；名称粒度差为 warn；源码覆盖为 info。
- **未修改** 03/18/源码；发现需 Lead/主线决定是否修（18 §1 的“内建名索引（N）”与 §7 不一致属 18 章；R-01 已收口，本轮未改 18）。

## 6. 复现

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-bi.ps1 -OutDir docs\l9.5 -Label gl-07-bi-contract-2026-12-22
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-bi.ps1 -CheckOnly
```
