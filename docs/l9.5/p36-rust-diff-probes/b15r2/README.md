# B15-R2 探针（GAP-25/GL-11j 批 53）：嵌套容器 4 O 级——`Vec<Option<i64>>` for/match、`Vec<Pt>` for / vec_get 索引、`[Vec<i64>;2]` 数组含 Vec、`Vec<(i64,i64)>` 元组元素、`Vec<Option<Pt>>`、`Option<Vec<i64>>`、`[Option<i64>;3]` for、`Vec<Option<i64>>` while+vec_get

> B14 40/40 收口后 D413 连续制 → B15（2026-12-29）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 53（错编译检测体系化；嵌套容器 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| N2_vec_option_for | `Vec<Option<i64>>` [Some(3),None,Some(4)] for+match 求和 | 7 |
| N3_vec_struct_for | `Vec<Pt>` [(2,3),(4,5)] for 求和 | 14 |
| N4_array_of_vec | `[Vec<i64>;2]` a[0]=[1,2], a[1]=[3] → vec_get 求和 | 5 |
| N5_vec_tuple_for | `Vec<(i64,i64)>` [(2,3),(4,5)] for 求和 | 14 |
| N8_vec_option_struct | `Vec<Option<Pt>>` [Some(2,3),None,Some(4,5)] for+match | 14 |
| N9_option_vec | `Option<Vec<i64>>` Some([2,3]) → match 求和 | 5 |
| N11_vec_struct_index | `Vec<Pt>` vec_get 索引字段和 | 7 |
| N12_array_option_for | `[Option<i64>;3]` for+match | 7 |
| N13_vec_option_while_idx | `Vec<Option<i64>>` while+vec_get 索引 match | 7 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **不支持（记录）**：`Vec<Vec<i64>>` 的 `vec_get`（owned 元素非 Copy → E-UNSUPPORTED）；`for x in xs` 遇 `Vec<Vec<i64>>`/`Vec<Vec<Option<i64>>>`（for-each 是元素复制，非 Copy → E-UNSUPPORTED）；`HashMap<i64, Vec<i64>>`（HashMap 第一刀仅 i64/i64 → E-UNSUPPORTED）。
- **异常观察（未定性）**：首次批跑 `N2_vec_option_for` 在 `-Os` 返回 1（仅一次；当时未捕获 stderr）；复跑 **24× `-Os` + 8× `-O0/-O2/-O3` + 2 轮全批**均 7、stderr 空；**不能定性为 miscompile**（疑 `--run` 临时构建/执行失败）；**不登记 FN**；记录待观察（后续 probe 捕获 stderr）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**

- **B15-R18 补记（2026-12-29）**：B15-R18 首次跑测试遇瞬态 `lld-link: error: failed to write output …lanc-30152\a.out: permission denied`（stderr 已捕获；立即重跑 24.17s 全过）→ 同类**瞬态构建/链接失败**可解释本目录 N2 首次 `-Os` rc=1（未捕获 stderr）；**仍不登记 FN**。
