# B10-R17 探针（GAP-25/GL-11j 错编译检测体系化·批 4）：drop/字段/混合路径/enum 允许形状 多 O 级运行值

> 主线 B10-R17（2026-12-27；B10 第十七轮）；Man `lanc --run`（B10-R17 构建）；**GAP-25/GL-11j 编译器正确性——错编译检测批 4（所有权/析构侧）**；IR-83 保持 OPEN；B10 非 B9（B9 40/40、clean 36/40 不变）。

## 1. 多 O 级运行探针（`miscompile_probes::b10_ownership_probes_batch4_across_opt_levels`；7 形状 × 4 O 级）
| 形状 | 断言值 | 覆盖 |
|---|---|---|
| drop_field | 7 | B10-R6 `drop(p.s)` 后读 `p.a` |
| drop_tuple | 9 | B10-R6 `drop(t.0)` 后读 `t.1` |
| drop_nested | 12 | B10-R6 `drop(o.p.s)` 后读 `o.x + o.p.a` |
| mixed_path | 3 | B2-R4 混合路径（`if c { s=aa; drop(s) } else { s=bbb }`）f(true)+f(false)+3 |
| enum_match_move | 2 | R31 `Msg::Text` match 绑定 move + `string_len` |
| enum_num | 5 | R31 `Msg::Num(5)` match |
| string_len | 4 | `string_from("abcd")` |

- 结果：**7 形状 × 4 O 级全部相符**；`miscompile_probes` 11→**12/12**；总测试 1914→**1915**。

## 2. 边界（拒；保守）
| 用例 | 说明 |
|---|---|
| drop_field_then_root | `drop(p.s)` 后再 `drop(p)` → `E-USE-AFTER-MOVE`（部分移出后整根 drop 保守拒；probes b10r17） |
| mixed_flag_false（未修正版） | 字面条件 `if 1i64==0i64` + 之后读 `s` → `E-USE-AFTER-MOVE`（混合路径须用运行期条件 + 函数形参；与 B2-R4 测试形状一致） |

## 3. 证据
- 测试：`b10_ownership_probes_batch4_across_opt_levels`（7 形状×4 O 级）；`miscompile_probes` 12/12；总测试 1915；R-12 11/11（sha `D7332DD52F5E0894` 不变）；示例 19 正确；clippy 0；evidence OK（129/1919/6/1913/1915）。
- 复跑：`cargo test -p lanc --test miscompile_probes b10_ownership_probes_batch4 -- --nocapture`；探针：`Get-ChildItem docs\l9.5\p36-rust-diff-probes\b10r17\*.man | % { & target\debug\lanc.exe --check $_.FullName }`
