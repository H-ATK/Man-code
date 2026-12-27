# B10-R24 探针：A17 经 `&mut` 函数改捕获值——unit 返回允许形状（调用后读源）；**新发现：闭包体调用 `!` 返回函数 → codegen `store void`（clang 失败；报 Lead）**

> 主线 B10-R24（2026-12-27；B10 第二十四轮）；Man `lanc --check/--run`（B10-R24 构建；sha `06FA7FE956B3A8E9`）；Rust 对照 rustc 1.100.1（edition 2021）。**GAP-25/GL-11j 错编译检测体系化·批 9 + 新发现（报 Lead）**；IR-83 保持 OPEN；B10 非 B9（B9 40/40、clean 36/40 不变）。

## 1. 允（Rust 允；unit 返回函数；4 O 级运行值）
| 用例 | 说明 | run |
|---|---|---|
| A17mut_unit_read_after_call | `fn wr_sa(x: &mut SA) { x.w.inner.r.a = 9 }`；`let mut f=||{wr_sa(&mut sa); 1}`；`f()` 后读 `sa.w.inner.r.a` → 1+9 | 10 |
| A17mut_unit_call_only | 同上，仅调用后返回 1 | 1 |

- `--check` 允；`--run` -O0/-O2/-O3/-Os 均相符、stderr 空。

## 2. ⚠ 新发现（B10-R24；报 Lead 判；不新开 IR/P0 族；不写成安全）
| 用例 | 现象 |
|---|---|
| A17mut_div_store_void | `fn wr_sa(x: &mut SA) ! { x.w.inner.r.a = 9; loop { } }`；`let mut f=||{wr_sa(&mut sa); 1}` → **`--check` 允**，但 `--run` **clang 失败**：`error: void type only allowed for function results` / `store void , ptr %a4, align 1`（codegen 对 never 返回调用结果做 store） |

- 性质：**编译失败（codegen bug）**，非静默错编译、非运行时别名；Rust 允（`!` coerce 后语句调用 OK）；Man `--check` 不诊断 → 建产物失败。
- 分类：GAP-25/GL-11j 新发现；**报 Lead 判**（是否 P0/是否排修）；不新开 IR/P0 族；IR-83 保持 OPEN。

## 3. 同轮 batch7/batch9
- `b10_probe_archive_reject_side_batch7` 增补 D1–D5（b10r16：A17 经 `&mut` 函数改捕获值 + 写 p5/借 &mut p5/写 sa.w/读 p5/移 sa.w → 拒绝）。
- `b10_a17mut_unit_probes_batch9_across_opt_levels`：上表 2 例 × 4 O 级运行值 + D1–D5 拒绝侧（exit 1 + E-BORROW-CONFLICT）。
- 复跑：`Get-ChildItem docs\l9.5\p36-rust-diff-probes\b10r24\*.man | % { & target\debug\lanc.exe --check $_.FullName }`

## 4. B10-R25 修复更新（Lead D382：GAP-25/GL-11j P1 codegen；task-140）
- 修：`l-codegen-llvm/src/emit.rs` Assign 无值跳过条件 `Unit` → `Unit | Never`（Never 与 Unit 同样只发 rvalue、不 store）。
- 验证：`A17mut_div_store_void.man` 在 -O0/-O2/-O3/-Os 下 `--emit-ir` 成功、IR 无 `store void`、含 `unreachable`；**不运行**（`wr_sa` 不返回，运行会 hang）。回归：`miscompile_probes::b10_r25_never_call_in_closure_compiles`。
