# B17-R18 探针（GAP-25/GL-11j 批 107）：**bool 容器/字段/匹配 4 O 级**——`Vec<bool>` for-in 计数（2）、`Option<bool>` match（1）、`Result<bool,i64>` Ok(false)（0）、`match b { true=>1, _=>0 }`（1）、tuple `(bool,i64)`（5）、struct `Flag{on,n}`（7）、`[bool;3]` for-in 计数（2）、函数返回 bool（1）、`!b`（2）；`vec_len` 另验（12）

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第十八轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 107（错编译检测体系化；bool 容器/字段/匹配 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| B1_vec_bool | `Vec<bool>` [true,false,true] for-in 计数 | 2 |
| B2_option_bool | `Option<bool>` Some(true) → match → if | 1 |
| B3_result_bool | `Result<bool,i64>` Ok(false) → false → 0 | 0 |
| B4_match_bool | `match b { true => 1, _ => 0 }` | 1 |
| B5_tuple_bool | `(bool,i64)` 字段 `t.0` → t.1=5 | 5 |
| B6_struct_bool | `Flag{on:true,n:7}` → 7 | 7 |
| B7_arr_bool | `[bool;3]` [true,false,true] for-in 计数 | 2 |
| B8_fn_bool | `is_pos(3)` → 1 | 1 |
| B9_not_bool | `!false` → 2 | 2 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。B10（`Vec<bool>` len 2 + 10 = 12）另验。
- **可用**：`Vec<bool>` push/for-in/len；`Option<bool>`、`Result<bool,i64>` 的 match 绑定 bool；`match` on bool（`true` 臂 + `_` 兜底）；tuple/struct/array 的 bool 字段；函数返回 bool；`!b`。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
