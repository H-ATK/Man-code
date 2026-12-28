# B17-R14 探针（GAP-25/GL-11j 批 103）：**enum payload / 方法 / 容器组合 4 O 级**——`C::B.code()`（2）、`match E::N(5)`（10）、`C::D.code()+C::A.code()`（5）、`Vec<E>` for-in `e.val()` 求和（4）、`Option<E>` Some→`e.val()`（6）、enum 带 String payload → `string_len`（4）、enum 带 tuple payload → `p.0*10+p.1`（34）、struct 字段 `h.e.val()+2`（10）、`match e { E::N(x)=>x, _=>7 }`（7）

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第十四轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 103（错编译检测体系化；enum payload/方法/容器 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| E5_color_code | `C::B.code()` → 2 | 2 |
| E6_enum_match_field | `match E::N(5)` → x*2 | 10 |
| E7_color_chain | `C::D.code()+C::A.code()` → 4+1 | 5 |
| G4_enum_in_vec | `Vec<E>`：[N(1),Z,N(3)] for-in `e.val()` 求和 | 4 |
| G5_enum_option | `Option<E>` Some(N(6)) → `e.val()` | 6 |
| G6_enum_string | `S::T("abcd")` → match → string_len | 4 |
| G7_enum_tuple | `T2::P((3,4))` → `p.0*10+p.1` | 34 |
| G8_enum_in_struct | `H(E::N(8))` → `h.e.val()+2` | 10 |
| G9_match_wildcard | `match E::Z { E::N(x)=>x, _=>7 }` | 7 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：enum `impl` + `&self` 方法（`match *self`）与 `C::B` 这种 unit variant 值后直接方法调用（`C::B.code()`）；enum 带 i64/String/tuple payload；`Vec<E>` for-in（元素 Copy 时）；`Option<E>`；enum 作 struct 字段（`h.e.val()`）；`match` enum + 通配 `_`。
- **⚠ 限制（探针实测；未入 9 形）**：**enum 关联函数（`E::tag()` / `E::mk(7)`）不支持 → E-VARIANT-UNKNOWN**（「枚举 E 没有变体 tag；可用变体：N、Z」）——`E::name` 总被当作变体路径；**对照 struct 关联函数 `P::new()` 可用（B17-R13）**。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
