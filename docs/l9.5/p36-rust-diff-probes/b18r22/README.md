# B18-R22 探针（GAP-25/GL-11j 批 149）：**字符串算法（反转/回文/KMP/变位词/旋转）4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 149（错编译检测体系化；字符串算法（反转/回文/KMP/变位词/旋转）4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| V1_reverse | pop→push_char 反转 "hello" → "olleh"；len | 5 |
| V2_palindrome | 回文 racecar +10；abc 假；空串 +1 → 11 | 11 |
| V3_count_char | 数 'l'（2 次）*10+5 | 25 |
| V4_kmp_prefix | KMP 前缀函数 "ababab" 末值 → 4 | 4 |
| V5_vowels | 元音计数 "education" → 5 | 5 |
| V6_anagram | `Vec<char>` + `vec_sort` 比较 listen/silent → 11 | 11 |
| V7_count_words | 空格 3 个 → 词数 4 | 4 |
| V8_unique | 去重 "abacbc"（Vec<char>）→ 3*10+1 | 31 |
| V9_rotate | 切片左旋 `s[2..6]+s[0..2]` → "cdefab"；len*10+1 | 61 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`string_pop(s)` 循环（**须 `let mut s`**）+ `string_push_char` 构建；`string_eq(String,String)` / `str_eq(&String, &str)` 比较；**`&s[i..i+1usize]` 单字符切片**（KMP 前缀函数用）；`Vec<char>` + `vec_sort` + 下标比较（anagram/字符集）；`string_from(&str)` + `string_push_str` 拼接；`s[2..6]` 切片；char `==` 比较、`||` 元音判定
- **注意**：**`string_pop` 第一参须 `let mut s`**（非 mut → E-TYPE-MISMATCH）；`string_push_char`/`string_push_str` 同理须 mut；KMP 用 `&s[i..i+1usize]` 切片比较（非 char_at 内建）；字符串按字节/ASCII 处理（未测多字节 UTF-8）
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
