# B20-R34 探针（GAP-25/GL-11j 批 239）：**校验和与哈希 II（CRC32 位运算/Adler-32/FNV-1a/djb2/Fletcher-16/Luhn 校验/CRC-8/奇偶位计数/和与异或校验） 4 O 级**

> B20 R1–R40（2026-12-29；Lead D447 派 `b20-mainline` 接 B19 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 239（错编译检测体系化；校验和与哈希 II（CRC32 位运算/Adler-32/FNV-1a/djb2/Fletcher-16/Luhn 校验/CRC-8/奇偶位计数/和与异或校验） 4 O 级）**；IR-83 保持 OPEN；B19 40/40 收口 `910f778f`（D446；clean 0/40）；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| K1_crc32 | CRC32("123456789") = 0xCBF43926 → %256=38 | 38 |
| K2_adler32 | Adler-32("Wikipedia") = 300286872 → %256=152 | 152 |
| K3_fnv1a | FNV-1a 32：hello→%256=171、abc→11 → 185 | 185 |
| K4_djb2 | djb2("hello") = 261238937 → %256=153 | 153 |
| K5_fletcher16 | Fletcher-16("abcde") = 51440 → %256=240 | 240 |
| K6_luhn | Luhn：4539148803436467 是、79927398713 是、79927398710 否 → 110 | 110 |
| K7_crc8 | CRC-8（poly 0x07）("123456789") = 0xF4=244 | 244 |
| K8_parity_bits | 奇偶位计数："abc" 的 1 位总数 10、3 字节 → 103 | 103 |
| K9_sum_xor | 和校验 294%256=38、异或校验 96 → 3896%256=56 | 56 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：CRC32 逐位（`crc=0xFFFFFFFF`，`c&1 ? (c>>1)^0xEDB88320 : c>>1`，末尾 `^0xFFFFFFFF`，全程 `&0xFFFFFFFF`）；Adler-32（`a=(a+c)%65521; b=(b+a)%65521`）；FNV-1a（`h^=c; h=(h*16777619)&0xFFFFFFFF`）；djb2 `h=h*33+c`；Fletcher-16（mod 255 双和）；Luhn（反向、隔位×2、>9 减 9、%10==0）；CRC-8（poly 0x07，高位判）；奇偶位计数；和校验 `&0xFF`/异或校验
- **注意**：ASCII 短串；32 位掩码用 i64 安全模拟；未测 64 位 FNV-1a/CRC-64；未测查表加速（逐位慢）；未测流式分块；Luhn 仅 3 个号；输入写死
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
