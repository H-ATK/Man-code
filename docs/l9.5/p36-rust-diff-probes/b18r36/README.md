# B18-R36 探针（GAP-25/GL-11j 批 163）：**字符串/字符边界（空串/100 长串/insert-remove 序列/replace/truncate-clear/端切片/reverse/比较）4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 163（错编译检测体系化；字符串/字符边界（空串/100 长串/insert-remove 序列/replace/truncate-clear/端切片/reverse/比较）4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| M1_empty_string | 空串 len 0 / eq "" / push 'x' → score 1+2+3 | 6 |
| M2_long_string | 100 个 'a' 长串（len、首尾切片）→ 100 | 100 |
| M3_insert_remove_seq | "ac"→insert b→insert d→remove(1)=b→insert(0,'x')="xacd" → 41 | 41 |
| M4_replace_multiple | `string_replace("-","+")` → len 5 | 5 |
| M5_replace_no_match | replace 未命中保留原串 len 3 | 3 |
| M6_truncate_clear | truncate 3 + clear + push 'z' → 3*10+1 | 31 |
| M7_slice_bounds | 端切片 `[0..1]` `[5..6]` `[2..4]` `[0..6]` 全真 → 4 | 4 |
| M8_reverse | `string_reverse("abcde")`→"edcba" → 51 | 51 |
| M9_string_compare | `string_eq_str` 5+2 + `string_eq` 10 → 17 | 17 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：空串 `string_from("")`：`string_len==0`、`string_eq_str(s,"")`、`string_push_char` 后 len 1；100 字符长串循环 push；`&s[99..100usize]` 端切片；`string_insert(s, usize, char)` / `string_remove(s, usize)->char` / `string_truncate(s, usize)` / `string_clear` 复合序列；`string_replace(&s, from, to)` 全量/未命中原串；`string_reverse(&s)`；`string_eq_str`（&str 比较）、`string_eq(String,String)`；切片 `&s[2..4usize]` 比较
- **注意**：ASCII/字节级：未测多字节 UTF-8 字符；`string_insert` 仅 char（非 &str）；长串 100 字符（未测 MB 级）；未测切片越界（trap）
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
