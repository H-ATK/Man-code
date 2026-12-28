# B19-R22 探针（GAP-25/GL-11j 批 188）：**编码与校验（RLE 编码/解码/Base64 三字节/十六进制/XOR 校验和/二进制补码和/奇偶统计/ISBN-10） 4 O 级**

> B19 R1–R40（2026-12-29；Lead D441 派 `b19-mainline` 接 B18 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 188（错编译检测体系化；编码与校验（RLE 编码/解码/Base64 三字节/十六进制/XOR 校验和/二进制补码和/奇偶统计/ISBN-10） 4 O 级）**；IR-83 保持 OPEN；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| K1_rle_encode | RLE 编码 "aaabbc" → 3 游程、编码长 6 → 36 | 36 |
| K2_rle_decode | RLE 解码 "a3b2c1" → "aaabbc" 长 6、'a' 3 个 → 63 | 63 |
| K3_base64_three_bytes | Base64 三字节 "Man" → "TWFu" 比较相等 → 31 | 31 |
| K4_hex_encode | 十六进制 "Hi" → "4869" 比较相等 → 31 | 31 |
| K5_luhn | Luhn：79927398713 合法、79927398710 非法 → 11 | 11 |
| K6_isbn10 | ISBN-10：0306406152 合法、0306406153 非法 → 11 | 11 |
| K7_xor_checksum | XOR 校验和 "Man"：77 ^ 97 ^ 110 → 66 | 66 |
| K8_odd_popcount | 奇 popcount 计数 1..10 → 1,2,4,7,8 共 5 个、n=10 → 60 | 60 |
| K9_twos_complement_sum | 二进制补码和："Man" 字节和 284 → (256-28)%256=228 | 228 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`string_pop` 逆序扫描计数游程；配对解析（数字→char 连续 pop）；Base64 三字节 6-bit 分块 + 字母表 `&table[i..i+1]` + `string_push_str`；十六进制 `table` 高低半字节；XOR 字节校验；二进制补码和 `(256 - sum % 256) % 256`；`c as i64`/`'0' as i64` 数字转换；`x & 1`/`x >> 1` popcount；ISBN-10 权 1..10 从右累加 `% 11`
- **注意**：ASCII/字节级（未测多字节 UTF-8）；Base64 仅 3 字节无填充；ISBN-10 不含 X 校验位；RLE 仅小写字母/单数字计数（≤9）；未测 CRC 多项式/大文件流式
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
