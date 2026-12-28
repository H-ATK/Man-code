# B17-R6 探针（GAP-25/GL-11j 批 95）：**Option / Result 包装 String 4 O 级**——`Option<String>` Some→len（3）、`Result<String,i64>` Ok→len（2）、Err→5、None→7、Some 后 string_eq（1）、match 提取 `let mut w: String` 后 push "z"（3）、struct `Holder { o: Option<String> }` 字段 match（5）、Result Ok 提取后 push "de"（5）、Holder None→9

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第六轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 95（错编译检测体系化；Option/Result<String> 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| P1_option_some | `Option::Some("abc")` → match → string_len | 3 |
| P2_result_ok | `Result::Ok("ab")` → match → len | 2 |
| P3_result_err | `Result::Err(5)` → 5 | 5 |
| P4_option_none | `Option::None` → 7 | 7 |
| P5_option_eq | Some("ab") → match 内 string_eq → bool → 1 | 1 |
| P7_option_push | Some("xy") → `let mut w: String` → push "z" → len 3 | 3 |
| P8_holder_field | `Holder { o: Option<String> }` Some("hello") → 5 | 5 |
| P9_result_push | Ok("abc") → `let mut w` → push "de" → len 5 | 5 |
| P10_holder_none | Holder(Option::None) → 9 | 9 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`Option<String>` 与 `Result<String, i64>` 的构造/match；match 分支体为简单表达式（`string_len(s) as i64`、`string_eq(...)`、变量）；`let mut w: String = match o { Some(s) => s, None => string_from("") }` 后 `string_push_str(w, ...)`；struct 字段 `o: Option<String>` 的 match（移动字段）。
- **限制/类型记录（探针实测；未入 9 形）**：**`impl` `&self` 方法返回 `Option<String>` 字段（`return self.o`）→ E-MOVE-OUT-OF-REF**（引用解引用不能移出 owned 值；需 `&T`/Copy 读）；**`match` 分支体不能是 `if` 表达式**（`Some(s) => if ...` → E-PARSE-EXPR；改用 `let ok: bool = match ...` 再 `if`）；`string_push_str` 首参须 `let mut`（否则 E-TYPE-MISMATCH）；`Vec<Option<String>>` for-in → **E-UNSUPPORTED**（非 Copy 元素）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
