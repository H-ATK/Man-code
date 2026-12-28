# B20-R13 探针（GAP-25/GL-11j 批 218）：**序列化与配置解析（CSV 字段/INI 键值/分号键值/引号字段/数字解析/数字列表/键值数字扫描/INI 注释/版本号比较） 4 O 级**

> B20 R1–R40（2026-12-29；Lead D447 派 `b20-mainline` 接 B19 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 218（错编译检测体系化；序列化与配置解析（CSV 字段/INI 键值/分号键值/引号字段/数字解析/数字列表/键值数字扫描/INI 注释/版本号比较） 4 O 级）**；IR-83 保持 OPEN；B19 40/40 收口 `910f778f`（D446；clean 0/40）；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| C1_csv_fields | CSV "alice,30,engineer" → 3 字段、数字字段 30 → 60 | 60 |
| C2_ini_kv | INI "host=localhost\nport=8080\nmode=fast" → 3 键、数字和 8080%256=144 → 174 | 174 |
| C3_semicolon_kv | 分号键值 "a=1;b=2;c=3" → 3 对、数字和 6 → 36 | 36 |
| C4_quoted_fields | 带引号 CSV a,"b,c",d → 3 字段、1 个引号字段 → 31 | 31 |
| C5_parse_int | 数字解析 "123" + "45" → 123+45=168 | 168 |
| C6_sum_number_list | 数字列表 "10,20,30,40" → 和 100 | 100 |
| C7_keyvalue_scan | 键值数字扫描 "age:30,count:12" → 30+12=42 | 42 |
| C8_ini_comments | INI 注释/空行：6 行中有效 3 行、数字 80 → 110 | 110 |
| C9_version_compare | 版本号比较：1.2.10>1.2.9→1、1.10>1.9→1、2.0=2.0.0→0 → 110 | 110 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`string_from` + `string_remove(s,0)` + `char as i64` 逐字符解析（`,`=44、`=`=61、`"`=34、`#`=35、`\n`=10、`.`=46）；数字游程 `cur=cur*10+(c-48)`；`string_push_char(s, '\n')`/`string_push_str` 构造带引号/换行文本；引号内逗号不切分（`inq` 翻转）；跳过空行/`#` 注释；`string_remove` 拆 `.` 版本段逐段比较 + 缺段补 0
- **注意**：短文本（≤20 字符）、ASCII；未测 `\n` 转义/Unicode/嵌套 CSV；未测 JSON 数组/对象嵌套；未测负数/小数解析；未测错误输入恢复；版本仅 2–3 段；输入写死
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
