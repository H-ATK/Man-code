# B14-R39 探针（GAP-25/GL-11j 批 52）：`enum`/`Option`/`Result` + `match` 4 O 级——Option Some/None、Result Ok、嵌套 Option、用户枚举 payload、结构体字段枚举、枚举数组、整数 match 通配 `_`、函数返回枚举、函数返回 Option

> B14（2026-12-28 起；连续制 D413）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 52（错编译检测体系化；enum/Option/Result + match 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（整数 match? 无；保留模板统一）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| E1_option_some | `Option::Some(5)` → match Some(x) → x+2 | 7 |
| E2_option_none | `Option::None` → match None → 9 | 9 |
| E3_result_ok | `Result::Ok(3)` → match Ok(v) → v | 3 |
| E4_nested_option | `Option<Option<i64>>` Some(Some(4)) → 内层 match → 4 | 4 |
| E5_user_enum | `Color::Blue(4)` → match Blue(n) → n+3 | 7 |
| E6_enum_in_struct | `Holder(Color::Green)` → match h.c → 20 | 20 |
| E7_enum_array | `[Red,Green,Blue(1)]` → match cs[2] → 1+3 | 4 |
| E8_match_wild | `match 3i64 { 1=>10, 2=>20, _=>30 }` → 30 | 30 |
| E9_enum_fn | `choose(5)` → Color::Blue(5) → v+2 | 7 |
| E10_fn_return_option | `pick(4)` → Some(5) → 5 | 5 |

## 记录
- 10 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **记录（不支持/限制）**：`Option<Option<i64>>` 内层 `Option::Some(4)` 需**类型注解**（`let inner: Option<i64> = …`；否则 E-INFER-AMBIGUOUS「无法推断 Option 的实例」）；**match guards（`n if n > 10 =>`）不支持**（E-PARSE-TOKEN）；**整数 match 绑定模式 `other =>` 不支持**（E-VARIANT-UNKNOWN/E-RESOLVE-UNDEFINED）；用 `_` 通配可。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
