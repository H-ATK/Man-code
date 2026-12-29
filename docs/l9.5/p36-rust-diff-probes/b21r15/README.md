# B21-R15 探针（GAP-25/GL-11j 批 259）：**URL 解析与查询串 4 O 级**

> B21 R1–R40（2026-12-29；Lead D453 派 `b21-mainline` 接 B20 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 259（错编译检测体系化；URL 解析与查询串 4 O 级）**；IR-83 保持 OPEN；B20 40/40 收口 `c933bed3`（D452；clean 0/40）；B19 40/40 收口 `910f778f`（D446；clean 0/40）；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_scheme_length | scheme 长度：https://example.com/x → 读到 : 前 5 字符 → 5 | 5 |
| T2_query_param_count | 查询参数数：a=1&b=2&c=3 → & 2 个 +1 → 3 | 3 |
| T3_query_get | 取参数 b：a=1&b=2&c=3 中 b= 后一位 → 2 | 2 |
| T4_percent_decode | 百分号解码：%41%42%43 → 65+66+67=198 | 198 |
| T5_default_ports | 默认端口：http→80、https→443 → (80+443)%256=11 | 11 |
| T6_path_segments | 路径段数：/a/b/c → 3 | 3 |
| T7_port_parse | 端口解析：example.com:8080 → 8080 → 8080%256=144 | 144 |
| T8_scheme_valid_count | scheme 合法性：http://a、https://b 合法，ftp://c 非法 → 2 | 2 |
| T9_query_checksum | 查询串校验和：x=1&y=2 字符码和 %256 → 244 | 244 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`&str`/String 逐字符扫描；`str_find` 定位 `:`/`=`；查询串 `&` 分段计数；参数值定位后取字符；`%HH` 十六进制解码（hexv）；默认端口表；路径段计数；端口串转整数；scheme 合法性；字符码和校验
- **注意**：URL 子集：scheme/http(s)、query 简单 kv、%HH；未测 fragment/userinfo/IPv6/相对 URL/编码 UTF-8/重复键/空值；端口 ≤65535 未校验；输入写死
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
