# B21-R20 探针（GAP-25/GL-11j 批 264）：**摩尔斯电码编码/解码 4 O 级**——"SOS" 编码长度 11、点 6、划 3；解码 "... --- ..." 字母数 3、码和 245；"A" 编码（2 长度 + 1 点）21；"HELLO" 编码长度 20；".... . .-.. .-.. ---" 解码字母数 5；往返相等 1

> B21（2026-12-29；GL-11j/GAP-25 批 245 起；外部主线 AI 接回唯一 core writer D459/D460）；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_encode_len | `encode("SOS")` → "... --- ..." 长度 | 11 |
| T2_dot_count | 编码中 '.' 个数（3+0+3） | 6 |
| T3_dash_count | 编码中 '-' 个数（0+3+0） | 3 |
| T4_decode_count | `decode_count("... --- ...")` → 3 | 3 |
| T5_decode_sum | 解码码和 S83+O79+S83=245 | 245 |
| T6_encode_A | `encode("A")` = ".-"：长度 2、点 1 → 21 | 21 |
| T7_encode_hello_len | `encode("HELLO")` 长度 20 | 20 |
| T8_decode_hello_count | ".... . .-.. .-.. ---" 解码字母数 5 | 5 |
| T9_roundtrip_eq | `encode("SOS")` 与 "... --- ..." 相等 → 1 | 1 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`fn ml(c: char) String`（if 链表，返回 String）；`fn encode(s: &str) String`（`string_push_str(out, &code)` 需 `&str`，第二参传 String → **E-TYPE-MISMATCH**）；`fn dl(p: &str) i64` + `str_eq(p, "...")` 查表；`decode_count`/`decode_sum` 空格分隔累积；`string_eq(String, String)` 比较；`&[String]` 无需。
- **注意**：字母表子集 {H,E,L,O,S,A}；码表 if 链；空格分隔；exit code 低 8 位（245 未截断）；输入写死。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
