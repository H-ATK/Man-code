# B21-R17 探针（GAP-25/GL-11j 批 261）：**古典密码与简单加密 4 O 级**——凯撒加密 "abc"+3 字符码和（47）、凯撒解密 "def"-3（38）、ROT13 "hello"（59）、维吉尼亚 "abc"+"key"（50）、Atbash "ab"（243）、XOR 往返校验（3）、字符频次 'a'（5）、反序字符码和 "abc"（38）、加权校验和 "abcd"（222）

> B21（2026-12-29；GL-11j/GAP-25 批 245 起；外部主线 AI 接回唯一 core writer D459/D460）；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_caesar_encode | "abc" +3 → d/e/f 码和 303 %256 | 47 |
| T2_caesar_decode | "def" -3 → a/b/c 码和 294 %256 | 38 |
| T3_rot13 | "hello" +13 → 571 %256 | 59 |
| T4_vigenere | "abc" 密钥 "key" 循环 → 306 %256 | 50 |
| T5_atbash | "ab" → 219-x → 243 | 243 |
| T6_xor_roundtrip | "Man" ^ 90 再 ^ 90，逐字符相等计数 | 3 |
| T7_char_freq | "abracadabra" 中 'a' 个数 | 5 |
| T8_reverse_sum | `string_reverse("abc")` 码和 294 %256 | 38 |
| T9_weighted_checksum | "abcd" Σ(i·code) 990 %256 | 222 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`string_remove(s, 0usize)` 取首字符；`char as i64` 与算术（不构造新 char）；`((x - 97 + sh) % 26) + 97` 字母表回绕；`219 - x` Atbash；`^` XOR；`string_reverse(&s)`；`string_len(s) == 0usize` 判空并重置 key；加权 Σ。
- **注意**：仅小写 ASCII；exit code 低 8 位（T1 303→47、T2 294→38、T3 571→59、T4 306→50、T8 294→38、T9 990→222）；未测大写/非字母/UTF-8；输入写死。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
