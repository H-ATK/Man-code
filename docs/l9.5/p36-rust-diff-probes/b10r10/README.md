# B10-R10（GAP-03 矩阵复核）探针：B7 `vec_extend(vv, &[i64])` 当前实测已允（矩阵更正 + 回归锁）

> 主线 B10-R10（2026-12-27；B10 第十轮）；Man `lanc --check/--run`（B10-R10 构建；sha `F413AD210324015A`）。**矩阵状态复核/回归锁（非新修复）**；IR-83 保持 OPEN；B10 非 B9（B9 40/40、clean 36/40 不变）。

## 1. 允（当前已允；Rust `extend_from_slice` 允；矩阵 B7 原标 FP 拒=R27/R32 时点）
| 用例 | 说明 | 运行值 |
|---|---|---|
| B7a_array_var | `vec_extend(vv, &s)`（`[i64;2]` 变量） | 2 |
| B7b_lit_array | `vec_extend(vv, &[1i64,2i64,3i64])` 字面量 | 3 |
| B7c_slice_of_vec | `vec_extend(vv, &src)`（`&Vec<i64>`） | 1 |
| B7d_single | `vec_extend(vv, &[x])` 单元素 | 1 |

## 2. 拒（保持）
| 用例 | 说明 |
|---|---|
| B6_vec_extend_value | `vec_extend(v1, v2)` 值传递 `Vec<P>` → E-TYPE-MISMATCH（Rust `extend(v2)` 移动允 → **仍 FP**，→B10+） |
| B8_vec_extend_w2_slice | `vec_extend(vw, &[iw])`（`W2` 含 `&mut` 非 Clone；Rust E0599）→ E-BORROW-CONFLICT（保守对齐，保持） |
| B13_vec_get_method | `let g: &mut W2 = &mut *vec_get(v,0)` → E-TYPE-MISMATCH（仍 FP） |
| B14_vec_get_write | `vec_get(v,0).inner.r.a = 9` → E-NOT-A-PLACE（结构规则；FP-STRUCT） |
| A17_indirect_env | 闭包 `rd_sa(&sa)` + 外部读 → 仍拒（FP；→B10+） |
| A18_root_write | 闭包存活期写根 `p5.a` → 拒（Rust 亦 E0506；保守对齐） |

## 3. 结论/证据
- **B7 当前已允**（Rust 对照 `extend_from_slice` 允；Rust 编译 OK）；矩阵 `B7` 由 FP 更正为 **CLOSED B10-R10**（非 B10-R10 新修；归因未逐轮溯源）。
- 回归：`vec_extend_i64_slice_b10r10`（4 允+2 拒：B6/B8 保持拒）；`borrow_soundness` 174→**175**；总测试 1909→**1910**；R-12 11/11（sha `F413AD210324015A`）；示例 19 正确；clippy 0；evidence OK（129/1914/6/1908/1910）。
- 复跑：`Get-ChildItem docs\l9.5\p36-rust-diff-probes\b10r10\*.man | % { & target\debug\lanc.exe --check $_.FullName }`
