# B15-R20 探针（GAP-25/GL-11j 批 67）：String 操作 4 O 级——from/len（3）、push_str（4）、reverse+str_eq（7）、replace "a"→"o" + eq（16）、pop→len（2）、truncate+eq（13）、insert('b')+eq（13）、remove(1)+eq（12）、空串 len+push_str（3）

> B14 40/40 收口后 D413 连续制 → B15（2026-12-29）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 67（错编译检测体系化；String 操作 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| W1_len | from("abc") → len 3 | 3 |
| W2_push_str | from("ab") push "cd" → 4 | 4 |
| W3_reverse_eq | reverse("abc")=="cba" → 7 | 7 |
| W4_replace | "banana" replace a→o == "bonono" → 6+10 | 16 |
| W5_pop | from("abc") pop → len 2 | 2 |
| W6_truncate | "abcdef" truncate 3 == "abc" → 3+10 | 13 |
| W7_insert | "ac" insert(1,'b')=="abc" → 3+10 | 13 |
| W8_remove | "abc" remove(1)=="ac" → 2+10 | 12 |
| W9_empty | "" len 0 + push "xyz" len 3 | 3 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- 签名记录：`string_push_str(s, "…")`（&str）；`string_replace(&s, from, to)`；`string_reverse("…")` → String；`str_eq(&s, "…")`；`string_pop(s) -> char`；`string_remove(s, i) -> char`；`string_insert(s, i, 'x')`（char，非 &str）；`string_truncate(s, usize)`；返回值须绑定（`E-UNUSED-RESULT` 若丢弃 pop/remove 结果）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
