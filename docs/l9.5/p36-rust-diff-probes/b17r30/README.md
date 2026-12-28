# B17-R30 探针（GAP-25/GL-11j 批 119）：**enum 携带 String/Vec/struct/tuple 载荷 4 O 级**——`Val::S("abc")`→`string_len`（3）、`Val::V(vec)`→`vec_len+10`（12）、`Val::N(7)`→14、`EP::P(Pt(3,4))`→34、`Pair::Two("abc","de")` 两 String→5、struct 持 `Val::S`→14、`EP::T((5,6))`→56、match 返回 String（Val::S→t）→4、`Mix::M(2,"hello")`→2*10+5=25；`Q::A(3,4)`→34、`EP::Z`→7、fn 返回 enum→5 另验

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第三十轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 119（错编译检测体系化；enum 复杂载荷 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| E1_enum_string | `Val::S("abc")` → `string_len` | 3 |
| E2_enum_vec | `Val::V([1,2])` → `vec_len+10` | 12 |
| E3_enum_n | `Val::N(7)` → n*2 | 14 |
| E4_enum_struct | `EP::P(Pt(3,4))` → p.x*10+p.y | 34 |
| E5_pair_strings | `Pair::Two("abc","de")` → len 和 | 5 |
| E6_holder_val | `Holder(Val::S("wxyz"))` → `string_len+10` | 14 |
| E7_ep_tuple | `EP::T((5,6))` → t.0*10+t.1 | 56 |
| E8_match_string_ret | match 返回 String：`Val::S(t)=>t` → string_len | 4 |
| E9_mix | `Mix::M(2,"hello")` → k*10 + len | 25 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。另验：`Q::A(3,4)`→34；`EP::Z`→7；fn 返回 `Val` 后 match→5。
- **可用**：enum 载荷为 `String`/`Vec<i64>`/struct(`Pt`)/tuple/多字段（`A(i64,i64)`、`M(i64,String)`）；`match` 绑定并移出载荷（`string_len(s)`/`vec_len(w)`）；match 表达式的各臂统一返回 String；enum 作为 struct 字段（`h.v`）；enum 作为函数返回值。
- **限制记录**（探针实测；未入 9 形）：
  - `Vec<Val>`（Val 非 Copy）`for x in v` → **E-UNSUPPORTED**（for-each 是元素复制；含所有权/引用元素暂不支持；建议 `for x in &v`）。
  - `for x in &v` + `match *x` → **E-MOVE-OUT-OF-REF**（不能通过引用解引用移出 owned 值）。
  - **嵌套模式** `Option::Some(Val::N(n))` → **E-PARSE-TOKEN**（match 模式不支持嵌套 enum 模式）。
  - **match 臂块** `Val::N(n) => { s = string_from("n") }` → **E-PARSE-EXPR**（臂体须表达式，不支持 `{}` 块）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
