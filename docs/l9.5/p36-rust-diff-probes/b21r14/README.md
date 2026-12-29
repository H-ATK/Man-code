# B21-R14 探针（GAP-25/GL-11j 批 258）：**路径规范化与文件系统树 4 O 级**

> B21 R1–R40（2026-12-29；Lead D453 派 `b21-mainline` 接 B20 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 258（错编译检测体系化；路径规范化与文件系统树 4 O 级）**；IR-83 保持 OPEN；B20 40/40 收口 `c933bed3`（D452；clean 0/40）；B19 40/40 收口 `910f778f`（D446；clean 0/40）；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_parent_escape | 规范化 /a/b/../c → /a/c：压栈 3 次（a、b、c；b 被 .. 弹出）、长度 4 → 3*10+4=34 | 34 |
| T2_dot_and_slash | 规范化 /a/./b/ → /a/b：长度 4、组件 2 → 4*10+2=42 | 42 |
| T3_path_depth | 路径深度 /a/b/c → 3 组件、长度 6 → 3*10+6=36 | 36 |
| T4_join_and_normalize | 拼接规范化 /home/user + ../docs → /home/docs：压栈 3 次（home、user、docs；user 被弹出）、长度 10 → 3*10+10=40 | 40 |
| T5_parent_dir | 父目录 /a/b/c → /a/b：长度 4 | 4 |
| T6_basename_length | basename /a/b/file.txt → file.txt：长度 8 | 8 |
| T7_extension_lengths | 扩展名：file.tar.gz→gz(2)、main.man→man(3)、README→0 → 合计 5 | 5 |
| T8_cd_sequence | cd 序列：/home/user → docs → .. → /tmp → . → /tmp：长度 4 | 4 |
| T9_normalized_checksum | 规范化 /a/b/../c → /a/c：字符码和 47+97+47+99=290 → 290%256=34 | 34 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`&str` 路径逐字符扫描；`/` 分隔组件累积；`..` 用 `string_pop` 回退到上一个 `/`；`.` 跳过；空组件跳过；`string_push_char`/`string_push_str` 重建规范路径；根 `/` 归一；组件计数/长度；basename 扫描；扩展名取最后 `.` 之后；cd 序列拼接后规范化；字符码和 mod 256
- **注意**：POSIX 风格 `/`；未测 `~`/环境变量/Windows 盘符/UNC/符号链接/大小写；未测长路径/相对路径基准；扩展名仅最后一个点；未测越界 `..` 行为（直接停根）；输入写死
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
