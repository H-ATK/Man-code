# B10-R18 探针（GAP-25/GL-11j 错编译检测体系化·批 5）：B10-R1–R4 早期 FP 修复允许形状 多 O 级运行值

> 主线 B10-R18（2026-12-27；B10 第十八轮）；Man `lanc --run`（B10-R18 构建）；**GAP-25/GL-11j 编译器正确性——错编译检测批 5（早期 B10 FP 修复侧）**；IR-83 保持 OPEN；B10 非 B9（B9 40/40、clean 36/40 不变）。

## 多 O 级运行探针（`miscompile_probes::b10_early_closure_probes_batch5_across_opt_levels`；8 形状 × 4 O 级）
| 形状 | 断言值 | 覆盖 |
|---|---|---|
| r1_branch_once | 21 | B10-R1 FnOnce 分支互斥各一次（`f=||{let w: W2 = sa.w; w.inner.r.a}`；`if c {r=f()} else {r=f()}`） |
| r2_inner_twice | 42 | B10-R2 只读内层两次 `g=|| f()+f()` |
| r2_nested_chain | 42 | B10-R2 只读嵌套链 `h=|| g()+g()` |
| r2_alias_twice | 42 | B10-R2 alias 两次 `let x=f; x()+x()` |
| r3_reborrow_field | 7 | B10-R3 `let g: &mut Pair = sa.w.r; g.a=7; g.a` |
| r3_reborrow_nested | 30 | B10-R3 `let g: &mut Pair = sa.w.inner.r; g.a=7; g.a + sa.w.inner.s.a` |
| r4_shared_read | 42 | B10-R4 `f=|| sa.w.inner.r.a; t=sa.w.inner.r.a; f()+t` |
| r4_sibling_read | 44 | B10-R4 `f=|| sa.w.inner.r.a; t=sa.w.inner.s.a; f()+t` |

- 结果：**8 形状 × 4 O 级（-O0/-O2/-O3/-Os）全部相符、stderr 空**；`miscompile_probes` 12→**13/13**；总测试 1915→**1916**。

## 证据
- 测试：`b10_early_closure_probes_batch5_across_opt_levels`；`miscompile_probes` 13/13；总测试 1916；R-12 11/11（sha `D7332DD52F5E0894` 不变）；示例 19 正确；clippy 0；evidence OK（129/1920/6/1914/1916）。
- 复跑：`cargo test -p lanc --test miscompile_probes b10_early_closure_probes_batch5 -- --nocapture`；探针：`Get-ChildItem docs\l9.5\p36-rust-diff-probes\b10r18\*.man | % { & target\debug\lanc.exe --run $_.FullName }`
