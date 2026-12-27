# B10-R6（GL-04a core-first）探针：`drop(p.s)` 自有聚合字段显式析构（B10-R6）

> 主线 B10-R6（2026-12-27；B10 第六轮）；Man `lanc --check/--run`（B10-R6 构建；sha `2C126DB76A6A847A`）。**GL-04a Drop 全语义——字段级显式析构**（core-first，非 FP）；**IR-83 保持 OPEN**；B10 非 B9（B9 40/40、clean 36/40 不变）。

## 1. 允（R46/B10-R6 修复；R7–R45 拒 E-DROP-REF；Rust 允）
| 用例 | 说明 | 运行值 |
|---|---|---|
| D1_drop_field_string | `drop(p.s); return p.k` | 1 |
| E8_nested_field | `drop(o.p.s); string_len(o.z)` | 2 |
| E9_cond_drop_field | `if c { drop(p.s) }; return p.k` | 7 |
| Vec 字段（test 内） | `drop(v.v); return v.k` | 7 |

## 2. 拒（保持；Rust 拒/既有规则）
| 用例 | 说明 |
|---|---|
| D2_drop_field_then_whole | `drop(p.s); drop(p)`（Rust E0382 部分移出；Man E-USE-AFTER-MOVE） |
| D3_drop_field_then_use_s | `drop(p.s); string_len(p.s)`（E-USE-AFTER-MOVE） |
| E1_double_drop_field | 重复 drop 字段（E-DOUBLE-DROP） |
| E2_borrow_field_then_drop | 借字段后 drop 字段（E-BORROW-CONFLICT） |
| E3_borrow_whole_then_drop | 借整根后 drop 字段（E-BORROW-CONFLICT） |
| E4_drop_copy_field | Copy 字段（E-DROP-COPY） |
| E5_via_mut_ref | `drop(r.s)` 经 `&mut`（Rust E0507；E-DROP-REF） |
| E6_index_field | `drop(a[0].s)` 下标（Rust E0508；E-DROP-REF） |
| E7_temp_field | `drop(P(..).s)` 临时字段（Rust 允；Man 保守拒 E-DROP-REF → 后续） |
| 经 Box 字段（test 内） | `drop(p.b.s)`（Rust 允；Man 保守拒 → 后续） |

## 3. 修法/证据
- `crates/l-hir/src/check.rs`：新增 `is_drop_place`（直接局部，或自有 Struct/Tuple 字段链；拒经引用/Box/下标/解引用/临时）；drop 检查放行自有字段。lowering 既有 `lower_place`+`is_initialized`+`mark_place_moved`+`Statement::Drop{place}`；作用域末仅析构剩余字段（R14/R25 部分移动机制）；borrow `check_drop`/move_check/l-mir verify/codegen 均已支持字段 place。
- 旧限制测试更新（语义变更）：`field_moves` 改临时字段负例；`init_flow` 负例 4 改临时字段；`box_field_move` 改 `drop(p.b.s)` 负例；`dap` 注释更新；新 `drop_frontend::drop_owned_field_moves_out_b10r6`（4 允+9 拒，含运行值）。
- 计数：borrow 172 不变；总测试 1905→**1906**；`drop_frontend` 9→10；R-12 11/11（sha `2C126DB76A6A847A`）；`miscompile_probes` 9/9；示例 19 正确；field_moves/init_flow/box_field_move/borrow_soundness/real_bench 无失败；clippy 0；evidence OK（129/1910/6/1904/1906）。
- 复跑：`Get-ChildItem docs\l9.5\p36-rust-diff-probes\b10r6\*.man | % { & target\debug\lanc.exe --check $_.FullName }`
