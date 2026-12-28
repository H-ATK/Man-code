# B17-R22 探针（GAP-25/GL-11j 批 111）：**struct 值语义 / 容器元素 4 O 级**——**值拷贝** `let b = a; b.x = 9` 后 `a.x*10+b.x`→19（a.x 仍 1）、`Vec<Pt>` 元素字段 `v[1].x`→3、`v[0].x = 9` 可写→9、`Option<Pt>` match→5、`Result<Pt,i64>` match→12、`[Pt;2]` 字段→4、按值传参 `sum(Pt(3,4))`→7、返回后链 `.x`→8、tuple 内 struct `t.0.x + t.1`→6

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第二十二轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 111（错编译检测体系化；struct 值语义/容器元素 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_copy | 值拷贝：`let mut b = a; b.x = 9`；a.x 仍 1 → 1*10+9 | 19 |
| T2_vec_field | `Vec<Pt>`：`v[1usize].x` → 3 | 3 |
| T3_vec_field_assign | `v[0usize].x = 9` 可写 → 9 | 9 |
| T4_option_pt | `Option<Pt>` Some(Pt(5,6)) → p.x | 5 |
| T5_result_pt | `Result<Pt,i64>` Ok(Pt(11,12)) → p.y | 12 |
| T6_arr_field | `[Pt;2]`：`a[1usize].y` → 4 | 4 |
| T7_fn_param | 按值传参 `sum(Pt(3,4))` → 7 | 7 |
| T8_fn_ret_chain | `mk().x + 1`（返回 struct 后字段链） | 8 |
| T9_tuple_pt | `(Pt, i64)`：`t.0.x + t.1` → 6 | 6 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：**struct 按值拷贝语义**（`let mut b = a; b.x = 9` 不改 `a.x`；`a` 仍 1 → 结果 19）；`Vec<Pt>` 元素字段读 `v[i].x` 与写 `v[0].x = 9`（`let mut v`）；`Option<Pt>`/`Result<Pt,i64>` match 绑定 struct 后字段访问；`[Pt; 2]` 数组元素字段；struct 按值传参；函数返回 struct 后直接 `.x`；tuple 内嵌 struct `t.0.x`。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
