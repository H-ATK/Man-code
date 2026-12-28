# B18-R12 探针（GAP-25/GL-11j 批 139）：**format/format_into 字符串构建 4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 139（错编译检测体系化；format/format_into 字符串构建 4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| F1_format_i64 | `format("v=@{n}")` → eq "v=42"；len*10+1 | 41 |
| F2_format_multi | `@{n}/@{t}/@{w}` → "7/true/xy"；len*10+1 | 91 |
| F3_format_neg | `format("n=@{n}")` n=-12 → "n=-12"；len | 5 |
| F4_format_float | f64 1.5 → "1.5"；len*10+1 | 31 |
| F5_format_bool | bool false → "b=false"；len | 7 |
| F6_format_into_len | `format_into(&mut [u8;32], "x=@x")` → Ok(4) | 4 |
| F7_format_into_err | `[u8;2]` 缓冲不足 → Err(need=4) | 4 |
| F8_format_into_bytes | Ok(4) 且 `buf[0]`='x'(120)+`buf[2]`='4'(52) | 172 |
| F9_format_then_push | format 后 `string_push_str(out,"!")` → "v=42!" len | 5 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`format("…@{x}…") -> String`（i64/f64/bool/&str）；`format_into(buf, fmt) -> Result<usize, usize>`：buf `&mut [u8]`（`[u8; 32] = [0u8; 32]` + `&mut buf`）；format_into Ok(n)=写入字节数；Err(need)=所需长度（探针 F7 得 4）；成功后可读 `buf[i] as i64` 验证字节（'x'=120、'4'=52）；format 结果可继续 string_push_str/string_eq_str；`@{n}` 负数/浮点/布尔可用
- **注意**：**`@{c}` char 格式化 → E-FORMAT-TYPE**（「`@{...}` 里只能是整数 / 浮点 / `str` / `&str` / `bool`」）；`format_into` 第二参必须是含 `@` 的格式字面量；format 返回 String；未测格式宽度/精度对齐（未声称）
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
