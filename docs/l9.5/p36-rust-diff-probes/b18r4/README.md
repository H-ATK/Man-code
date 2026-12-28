# B18-R4 探针（GAP-25/GL-11j 批 131）：**String 比较/替换/所有权/move/unsafe string_free 4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 131（错编译检测体系化；String 比较/替换/所有权/move/unsafe string_free 4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| S1_eq_str | `string_eq_str(s,"hello")` 真 +10；world/空 假 → 不 + | 10 |
| S2_eq_owned | `string_eq(a,b)` 真 +10；a vs c 假 → 不 + | 10 |
| S3_move | `let b: String = a` move 后用 b：len*10+2 | 22 |
| S4_replace_all | `string_replace(&s,"-","==")` 全量替换 → len("a==b==c") | 7 |
| S5_trim_roundtrip | `str_trim(&raw)` → `string_from` → eq_str("hi")；len | 2 |
| S6_free_len | len 后 `unsafe { string_free(s) }` → n*10+3 | 33 |
| S7_free_loop | 循环 3 次分配+free，累加 len 2 → 6 | 6 |
| S8_build_eq | push_str("cd")+push_char('e') 后 eq_str("abcde") → 55 | 55 |
| S9_replace_missing | replace 未命中返回原串 "abc" → 33 | 33 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`string_eq_str(String, &str)` → bool；`string_eq(String, String)` → bool；`string_replace(&s, from, to) -> String`（全量替换；未命中返回原串）；`str_trim(&s)` → `&str`；`string_from(&str)` 接住；**`string_free(s)` 必须 `unsafe { string_free(s) }`**；unsafe 块可作语句；String move（`let b: String = a`）后 b 可用；循环内分配 + `unsafe` free 可用
- **注意**：`string_free(s)` 不带 unsafe → **E-UNSAFE-REQUIRED**（「`string_free` 必须包在 `unsafe` 里」）；`string_free` 后 s 已移动，不可再用（自动清理不再发生）；`string_eq_str` 第一参为 String、第二参 `&str`（字面量可用）
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
