# B18-R11 探针（GAP-25/GL-11j 批 138）：**位运算/哈希算法 4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 138（错编译检测体系化；位运算/哈希算法 4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| B1_popcount | popcount(0x2D)=4（while x>0：cnt+=x&1; x>>=1） | 4 |
| B2_bit_reverse | 8 位反转 0xB1→0x8D=141 | 141 |
| B3_is_power_two | `(x & (x-1)) == 0`：64/63/1 → 10+0+1 | 11 |
| B4_xor_swap | XOR 交换 a=5,b=9 → a*10+b | 95 |
| B5_hash_string | `string_pop` 循环 char→i64 XOR 校验 "abc" | 96 |
| B6_hash_vec | 滚动哈希 `(h*31+x)%1000` over [1,2,3] | 26 |
| B7_bit_fields | 0xABCD 低字节 0xCD ^ 高字节 0xAB | 102 |
| B8_trailing_zeros | 0x60=0b1100000 trailing zeros | 5 |
| B9_lcg | LCG 5 步 `(x*1103515245+12345)&0xFFFF` 后 &0xFF | 50 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：i64 `&`/`|`/`^`/`<<`/`>>`；十六进制字面量 `0x2Di64`；`(x & (x - 1i64)) == 0i64` 判 2 的幂；XOR 交换两变量；`string_pop(s)` 返回 char → `char as i64`；while `string_len(s) > 0usize`；`for x in v` 滚动哈希 + `% 1000i64`；位域 `n & 0xFF`、`(n >> 8) & 0xFF`；LCG 大数乘加 + `& 0xFFFF` 掩码
- **注意**：移位/掩码用 i64（有符号）；未测 u32/u64 位宽（另批）；`%` 用于非负 i64 取模（负数取模语义未测）；哈希为手写简单算法（非语言内建）
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
