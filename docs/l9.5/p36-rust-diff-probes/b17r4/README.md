# B17-R4 探针（GAP-25/GL-11j 批 93）：**struct 持 String 字段 + 方法操作 4 O 级**——add_char×3→len（3）、add_str×2→len（4）、add_char 后 rev+eq（1）、add_str+char 后 starts（1）、while 内 add_char ×4（4）、trunc(2)→len（2）、pop+char eq→len+10（12）、方法内 `self.add_char()`×2（4）、`fn has(&self,t:&str)` + `str_contains`（1）；W10 ends 另验（1）

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第四轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 93（错编译检测体系化；struct 持 String 字段 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| W1_chars | add_char a,b,c → len 3 | 3 |
| W2_add_str | add_str "ab"×2 → len 4 | 4 |
| W3_rev_eq | 构建 "ab"；`rev()` 返回 "ba"；string_eq → 1 | 1 |
| W4_starts | "ab"+"x"；`starts()` → str_starts_with("ab") → 1 | 1 |
| W5_loop_chars | while 4× add_char 'x' → len 4 | 4 |
| W6_trunc | "abcd"；trunc(2u64) → len 2 | 2 |
| W7_pop | "abc"；pop→'c'；len 2+10 | 12 |
| W8_add_twice | `self.add_char(c)`×2；两次 → len 4 | 4 |
| W9_has_method | 构建 "abc"；`has("bc")`（`&str` 参数）→ str_contains → 1 | 1 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。W10（`ends(&self,t:&str)` → str_ends_with；1）另验。
- **可用**：`struct Word { s: String }`；`impl` 方法内 `string_push_char(self.s, c)`、`string_push_str(self.s, "ab")`、`string_len(self.s) as i64`、`string_reverse(&self.s)`（返回 String）、`string_truncate(self.s, u64)`、`string_pop(self.s)`（返回 char）；**方法参数 `t: &str` 传给 `str_contains(&self.s, t)` / `str_starts_with` / `str_ends_with`**；方法内调 `self.add_char(c)`；`string_eq(String, String)`。
- **签名/类型记录**：方法参数可用 `t: &str`；`string_reverse(&self.s)` 参需 `&str`；`string_truncate` 新长度 u64；`string_pop` 返回 char（须使用）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
