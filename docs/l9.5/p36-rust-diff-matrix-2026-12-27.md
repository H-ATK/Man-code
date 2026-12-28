# P36 Rust 差分矩阵（主线；B9 R1–R40 基线；B10-R1 A40 族；B10-R2 A47；B10-R3 A16/D10；B10-R4 A13；B10-R6 A53；B10-R8 A14；B10-R9 A15；B10-R10 B7；B10-R11 A17；B10-R12 A18+A57；B10-R14 A57；B10-R15 A17 嵌套；B10-R22 A55；B10-R25 A59 never-call codegen；B10-R27 A60 Never 强制转换修复；B10-R28 A61 Never 逻辑运算修复；B11-R2 A62 临时 drop 修复；B11-R3 A63 经 Box 字段 drop 修复；B11-R4 A64 Box 解引用 drop 修复；B13-R5 A65 if/while 条件 Never 修复；FN-2 族 R37–R39 修复；待 verify）——2026-12-27

> 角色：主线 AI（R33 初版；R34–R39 增补/D325 族与 FN-2 族修复；**R41/B10-R1 A40 族路径敏感修复**）；与独立评审（`8b4d800a`；2A `6f867300`；2B `434974e9`；2C `32cf8fa2`；2D/D332/D333；2E `907f0b9e`；2F `814ea1de`；D335/D337/D340/D342/D344/D345）及 verify R31–R38 探针对齐；L2；只写 `docs/l9.5`；不跳 CI/不 waiver/不预判 v57；IR-83 保持 OPEN。

> **结论（R87/B13-R12 更新）**：**B13-R12（R87；C12 记录更正 + 抽验）**：C12 复杂/循环内重初始化组合 → **D330 2C 更正对齐**（循环/while 重初始化 = Rust E0499 → Man 拒 `E-BORROW-CONFLICT`；非 FP、非 FN）；R34 test + 本轮紧凑抽验 K1–K6（K1–K4/K6 拒；K5 `loop` 无条件 break 移出一次 → **1**；4 O 级）；**C12=CLOSED（对齐）**；**CLOSED 91→92；UNVERIFIED 1→0；矩阵 129 行**；**B13 12/40；B12 停 1/40、B11 停 6/40、B10 停 28/40；非 B9；B9 clean 36/40（D355）；IR-83 OPEN**。

## 0. 方法

- Man 侧：B9 R1–R39 工作树（R31 `4bd0e45c`；R32 `e22917c6`；R34 A26 `5319ccc9`；R35 A29 `d07cb22b`；R37 FN-2 `1fa3347d`；R38 FN-2 嵌套 `701adcfa`；R39 FnA/FnB）；Rust 侧：`rustc 1.100.1 --edition=2021` 对照（`p36-rust-diff-probes/`；verify `verify-b9-r37/r38/r39-*`）。
- 分类：`CLOSED`=对齐；`FP`=保守拒绝（Rust 允/Man 拒；非 FN）；`FP-STRUCT`=结构规则；`GAP`=语言 GAP；`N/A`=类型层不支持；`FN-DIFF`=Man 允/Rust 拒的 rustc 保守差异（运行时安全；接受文档化）；`FIXED`=已修 FN 族；`FN-OPEN`=已确认未修 FN（必修）；`UNVERIFIED`=未独立覆盖。
- 非穷尽：不是完整等价性证明；不含 fuzz/形式化。

## 1. 行计数（R87/B13-R12）

| 状态 | 行数 |
|---|---|
| CLOSED | 92 |
| FIXED | 27 |
| FN-DIFF | 3 |
| FP | 2 |
| FP-STRUCT | 1 |
| GAP-03 | 2 |
| N/A | 2 |
| UNVERIFIED/保守 | 0 |
| **合计** | **129** |

## 2. 闭包捕获/路径

| # | 模式 | Man R87 | Rust | 状态/证据 |
|---|---|---|---|---|
| A1 | sa.arr[0]=sa.w; f=|| sa.arr[0].inner.r.a; f() | 允 | 允 | **CLOSED**；R31/R32 tests; P36a probes |
| A2 | 同上 arr[1]/format/+1/动态下标/共享标量引用/实参/return | 允 | 允 | **CLOSED**；R33 probe; P36a |
| A3 | sa.arr[0]=sa.w; f=|| sa.w.inner.r.a | 拒 | E0382 | **CLOSED**；R28/R32 tests |
| A4 | 目标+源同读; format 目标+源 | 拒 | E0382 | **CLOSED**；R32 test |
| A5 | 捕获 sa.arr 后写 sa.arr[1]=w2 / 写 arr 元素标量 | 拒 | E0506 | **CLOSED**；R32 test |
| A6 | 捕获 sa.w 后 let g: W2 = sa.w（移动被捕获字段） | 拒 | E0505 | **CLOSED**；R32 test |
| A7 | 捕获 sa.arr 后 let g: W2 = sa.w（不相交移出） | 允 | 允 | **CLOSED D318 FP 修复**；R32 test; P36a |
| A8 | 捕获 sa.arr 后 sa.w=W2(..) 重赋 / 写 sa.w 字段（disjoint） | 允 | 允 | **CLOSED**；P36a probes |
| A9 | 捕获 sa.arr 后 take_w2(sa.w) / 读其他根 / f 后再读 arr | 允 | 允 | **CLOSED**；P36a probes |
| A10 | 捕获 sa.w.r 后写 sa.w.inner=.. 等 disjoint | 允 | 允 | **CLOSED**；P36a probes |
| A11 | 整根捕获 take_sa(sa) 后移 sa.w / let s=sa after capture arr | 拒 | E0382/E0505 | **CLOSED**；R32 test; P36a |
| A12 | 闭包内元素聚合绑定 let x: W2 = sa.arr[0] | 拒 | E0507 | **CLOSED**；R31/R32 tests |
| A13 | **A13 族**：捕获后共享读同被捕获路径（`let f=|| sa.w.inner.r.a; let t=sa.w.inner.r.a; f()`；Rust 共享读允） | R32–R43 拒 → **R44/B10-R4 允** | 允 | **FIXED B10-R4（R44；纯只读闭包+外部标量只读读）**；B10-R4 test `shared_read_after_closure_capture_b10r4`；probes b10r4 K3/L3/L4/L5 |
| A14 | **A14 族**：嵌套闭包 `f=|| { let g=|| sa.arr[0]...; g() }`（移出/读 `sa.w`；Rust 2021 不相交捕获允） | R31–R47 拒 → **R48/B10-R8 允** | 允 | **FIXED B10-R8（R48；深捕获路径/深移出；FP 收窄）**；B10-R8 test `nested_readonly_closure_capture_b10r8`；probes b10r8 N1/N2/N3/R2/R4 |
| A15 | **A15 族**：闭包写 env 字段/FnMut（`sa.arr[0].inner.r.a=9`） | R31 时点标拒（矩阵滞后）→ **R49/B10-R9 实测已允**（非新修；R7 探针首见） | 允（mut 闭包） | **CLOSED B10-R9（R49；矩阵更正）**；B10-R9 test `fmut_env_write_b10r9`；probes b10r9 A15_1–A15_4 |
| A16 | **A16 族（D10 同）**：`let g: &mut Pair = sa.w.r`（字段/嵌套/数组元素/元组；捕获/非捕获；Rust 隐式重借） | R7–R42 拒 → **R43/B10-R3 允** | 允 | **FIXED B10-R3（R43；隐式重借用）**；B10-R3 test `implicit_reborrow_and_mut_field_b10r3`；probes b10r3 A1/A2/A6/A7/G6 |
| A17 | **A17 族（R51 直接 + R55 嵌套）**：闭包体经共享引用调用（`rd_sa(&sa)`）；嵌套 `f=||{let g=|| rd_sa(&sa); g()}` | 直接 R31–R50 拒 → **R51 允**；嵌套 R52–R54 拒 → **R55/B10-R15 允** | 允（读）；写/移出拒 | **FIXED B10-R11 + B10-R15**；B10-R11 test `indirect_env_shared_ref_b10r11`；B10-R15 test `nested_indirect_env_b10r15`；probes b10r11 A17a–e、b10r15 C1/C4 |
| A18 | **A18 族（R52 细化）**：捕获后经根 `&mut`（p1 等）写——只读闭包存活期写根/写被捕获路径/捕获前写根；死亡后写/读根；FnMut 存活期写根 | 只读/死亡后：**R52/B10-R12 对齐**（拒/允按 Rust E0506/OK）；FnMut 存活期写根：**Man 允/Rust 拒 → A57** | 写根 E0506；死亡后 OK | **CLOSED B10-R12（R52；对齐项）**；B10-R12 test `root_write_after_capture_b10r12`（3 拒+3 允）；probes b10r12 A18a/b/c/e/f/j |
| A19 | 捕获后移出被捕获字段（R28 源/目标） | 拒 | E0505/E0506 | **CLOSED**；R28/R32 tests |
| A20 | 多 cap：捕获 `sa.arr`+`sb.arr` 后移 `sa.w`（不相交）；读 `sb.arr` | 允 | 允 | **CLOSED R34**；R34 test; P36 R34 probes |
| A21 | 多 cap：捕获 `sb`（只读 `sb.w`）后移 `sa.w` | 允 | 允 | **CLOSED R34**；R34 test |
| A22 | 闭包经函数借整 `sa`（`rd_sa(&sa)`）后移 `sa.w` | 拒 | E0505 | **CLOSED R34**；R34 test; rustc E0505 |
| A23 | 闭包经函数借 `sa.w`（`rd_w(&sa.w)`）后移 `sa.w` | 拒 | E0505 | **CLOSED R34**；R34 test; rustc E0505 |
| A24 | 闭包经函数借 `sa.arr[0]`（`rd_w(&sa.arr[0])`）后移 `sa.w` | 允 | 允 | **CLOSED R34**；R34 test; rustc OK |
| A25 | 移出目标 `sa.arr[0]=sa.w` 后闭包经 `rd_w(&sa.arr[0])` 读 | 允 | 允 | **CLOSED R34**；R34 test; rustc OK |
| A26 | **闭包体内元素来源按值复制/移出**（`|| take_wn(sa.arr[0].inner)`/`|| take_w2(sa.arr[0])`/`if`/`print`/`O2(...)`/元组/嵌套闭包/捕获后移出） | R32 允（FN）→ **R34 拒** | E0507/E0508 | **FIXED R34（D325 FN；修复后 FN 0 待 verify）**；R34 test `closure_body_element_source_rejected_r34`（8 拒）；F1–F8 probes |
| A27 | 闭包体内 `return sa.arr[0]`/`return sa.arr[0].inner`（元素来源返回） | 拒（E-BORROW-ESCAPE） | E0507/E0508 | **CLOSED（诊断族不同：E-BORROW-ESCAPE；同为拒）**；R34 F9/F10 probes |
| A28 | 闭包标量读 `sa.arr[0].inner.r.a`；闭包按值取字段来源 `take_wn(sa.w.inner)` | 允 | 允 | **CLOSED R34**；R34 test; F11/F12 probes |
| A29 | 闭包体**按值移出字段**入 env（`|| take_wn(sa.w.inner)`/`|| take_w2(sa.w)`）后外层再用该字段 | R34 允（FN）→ **R35 拒** | E0382 | **FIXED R35（D325 同族 FN）**；R35 test `closure_field_move_then_use_r35`（6 拒）；G1/G2 probes |
| A30 | 闭包移出字段后外层用**兄弟字段**/不相交 `sa.arr`（调用前/后） | 允 | 允 | **CLOSED R35**；R35 test; H1/H2/H3/H5 probes |
| A31 | 闭包读字段（标量）后外层再读 | 允 | 允 | **CLOSED R35**；R35 test; G4 probe |
| A32 | 闭包移出字段并调用后外层**重初始化** `sa.w = W2(..)` / `sa.w.inner = Wn(..)` | 允 | E0499（rustc 保守：env 类型仍含旧 `&mut` 根） | **FN-DIFF（rustc-conservative；运行时安全；非 P0；D329 先例接受文档化）**；R35 H7/H8 probes |
| A33 | 闭包移出字段后**闭包存活期间**外层再用/再移出/重赋值（调用前/后） | 拒 | E0382/E0505 | **CLOSED R35**；R35 test; G3/G5/G6/H9 probes |
| A34 | **FN-2**：FnOnce 闭包重复调用（`let f=|| take_w2(sa.w); f(); f()` / `|| take_wn(sa.w.inner); f(); f()`） | R35 允（FN-2）→ **R37 拒** | E0382 | **FIXED R37（D332 FN-2；重复调用）**；R37 test `fn_once_closure_consumed_r37`（N1/N6/N14）；probes r37 |
| A35 | **FN-2**：FnOnce 闭包可复制（`let g=f; f(); g()`） | R35 允（FN-2）→ **R37 拒** | E0382 | **FIXED R37（D332 FN-2；复制/线性化）**；R37 test（N2/N8/L1–L4）；probes r37 |
| A36 | FnOnce 闭包移动后单次调用（`let g=f; g()`） | 允 | 允 | **CLOSED R36（修后须保持）**；R36 probe N3 |
| A37 | 只读闭包两次调用（`|| sa.w.inner.r.a`） | 允 | 允 | **CLOSED R36（修后须保持）**；R36 probe N4 |
| A38 | FnOnce 闭包单次调用（`|| take_w2(sa.w); f()`） | 允 | 允 | **CLOSED R36（修后须保持）**；R36 probe N5 |
| A39 | **FN-2 线性化缺口 4 例**（`f(); let g=f; g()`、`let g=f; f()`、`let g=f; f(); g()`、`let g=f; g(); let z=f()`） | R35 允 → **R37 拒** | E0382 | **FIXED R37（D337 verify 缺口）**；R37 probes L1–L4；R37 test |
| A40 | **A40 族（D340）**：`if c { f() } else { f() }`（两分支各一次）；`if c { return f() } return f()`；`if c { return f() } else { return f() }`；分支 alias 各一次 | R37–R40 拒（扁平计数）→ **R41/B10-R1 允** | 允 | **FIXED B10-R1（R41；D340 冻结 FP 收窄）**；R41 test `fn_once_path_sensitive_consumption_b10r1`；probes b10r1 C1/C2/C3/C7 |
| A41 | FnOnce 闭包在循环内调用（`while … { f() }`；静态 1 次） | 拒（循环块） | E0382 | **CLOSED R37**；R37 test N9 |
| A42 | 共享捕获闭包两次调用（`let r=&sa.w.inner.r.a; let f=|| *r; f(); f()`） | 允 | 允 | **CLOSED R37**；R37 probe L5 |
| A43 | **FN-2 嵌套传递**：捕获并调用/移出可消费闭包的闭包也可消费（`let g=|| f(); g(); g()`、`let h=g; g(); h()`、三层 `h(); h()`、`g=|| { let x=f; x() }; g(); g()`） | R37 允（FN-2 嵌套同族）→ **R38 拒** | E0382 | **FIXED R38（D332 同族；嵌套）**；R38 test `nested_fn_once_closure_consumed_r38`（4 允+7 拒）；probes K1/K2/K5/K8/K10 |
| A44 | 嵌套闭包合法：`g()` 一次、`let h=g; h()`、只读嵌套两次（`f=|| sa.w.inner.r.a; g=|| f(); g(); g()`）、`g()` 后不再用 f | 允 | 允 | **CLOSED R38**；R38 test；probes K3/K4/K9/K11 |
| A45 | **FnA（D344）**：外层闭包内调用同一可消费内层闭包两次（`let g=|| { let a=f(); let b=f(); a+b }; g()`；`vec_push`/take_w2 版同） | R38 允（真实运行时别名）→ **R39 拒** | E0382 | **FIXED R39（D344/D345；A43 同族）**；R39 test `fn_once_nested_inner_and_alias_chain_r39`；probes FnA/P2 |
| A46 | **FnB（D344）**：闭包别名链后嵌套（`let g=|| f(); let x=g; let h=|| x(); h(); h()`；三层别名链同；`h(); x()`） | R38 允（真实运行时别名）→ **R39 拒** | E0382 | **FIXED R39（D344/D345；A43 同族）**；R39 test；probes FnB/chain3/FnB_h_then_x |
| A47 | **只读内层闭包两次**（`let f=|| sa.w.inner.r.a; let g=|| { let a=f(); let b=f(); a+b }; g()`） | R39–R41 拒（保守）→ **R42/B10-R2 允** | 允 | **FIXED B10-R2（R42；只读内层闭包；FP 收窄）**；B10-R2 test `readonly_nested_closure_twice_b10r2`；probes b10r2 Q1–Q4 |
| A48 | **R39 合法保持**：chain2_once/chain3_once；内层单次（P3/P9）；`while i<1 { return f() }`（P4）；只读内层单次+外层两次（P8） | 允 | 允 | **CLOSED R39**；R39 test；probes chain2_once/chain3_once/P3/P4/P8/P9 |
| A49 | **R41/B10-R1 合法/非法形状**：`f(); f()`、分支后 join 再用、先用后分支再用、循环内调用、同分支两次、alias 分支各一次后再用、分支内 alias 两次 | 拒 | E0382 | **CLOSED B10-R1（R41）**；R41 test；probes b10r1 C4/C5/C6/C8/C9/C11/C12 |
| A50 | **R42/B10-R2 可消费内层保持拒**：可消费 f 两次/循环/alias 两次/外层 h 内 g 两次/别名链重复/外层两次（Q5–Q10） | 拒 | E0382 | **CLOSED B10-R2（R42）**；B10-R2 test；probes b10r2 Q5–Q10 |
| A51 | **R43/B10-R3 隐式重借边界**：g 存活期读源（E0505）/写根（E0506）/重初始化源（A10）→ 拒；显式 `&mut *sa.w.r` 后 `&mut *g` 链（既有保守）；调用实参 `take(sa.w.r)`/字段赋值 `sa.w.s = &mut p6`/for-each 内部名保持保守/拒 | 拒（按 Rust）/保守 | E0505/E0506/E0499 或允 | **CLOSED B10-R3（R43）**；B10-R3 test；probes b10r3 G1/G4/A10/G8/G9/H1 |
| A52 | **R44/B10-R4 捕获窗口边界**：只读闭包存活期外部写同路径（E0506）/FnMut 存活期外部读（E0502）/读根（E0506）/捕获后移出聚合（R32）→ 拒；闭包体含调用时外部共享读仍保守 | 拒（按 Rust）/保守 | E0506/E0502/E0505 或允 | **CLOSED B10-R4（R44）**；B10-R4 test；probes b10r4 L1/L2/L6；R32 test |
| A53 | **R46/B10-R6 `drop(p.s)` 自有聚合字段显式析构（GL-04a；core-first）**：`drop(p.s)`/`drop(o.p.s)`/`drop(v.v)`/条件 drop → 允并运行值正确；`drop(p.s); drop(p)`（E0382 部分移出）/重复 drop/借后 drop/Copy 字段/`drop(r.s)`/`drop(a[0].s)`/临时字段 → 拒；经 Box `drop(p.b.s)` 保守拒（Rust 允；→后续） | R7–R45 拒 → **R46/B10-R6 允**（自有字段；临时/下标/经引用/Box 保守） | 允（R1/R4/R6）；E0382（R2）；E0507/E0508；临时 R3 Rust 允 | **CLOSED B10-R6（R46；GL-04a）**；B10-R6 test `drop_owned_field_moves_out_b10r6`；probes b10r6 D1–D4/E1–E9 |
| A54 | **R48/B10-R8 嵌套闭包边界**：嵌套只读闭包存活期写捕获路径（E0503/E0506）/移出捕获路径（E0505）/FnMut 写 `sa.w`+移出 `sa.w`（E0505）/FnMut 写 `arr[0]`+读 `arr[1]`（E0503）/直接闭包捕获后移出被捕获字段（R32）→ 拒；闭包未用（NLL）+移不相交+读兄弟 → 允 | R48 按 Rust 拒/允 | E0503/E0505 或允 | **CLOSED B10-R8（R48）**；B10-R8 test；probes b10r8 Q1/Q2/Q3/R1/R3/Q4 |
| A55 | **A55 族（R62/B10-R22 收窄）**：FnMut 闭包存活期外部访问**不相交**字段（移出/读/写 `sa.w` 当闭包只写 `sa.arr…`；写 `sa.w` 时读 `sa.arr`）；同路径/根访问 | R49–R61 保守拒 → **R62 允（不相交）；同路径/根仍拒** | Rust 2021 不相交捕获允；同路径 E0502/E0503/E0506 | **FIXED B10-R22（R62；对齐 Rust 2021 不相交捕获；IR-83 同族）**；B10-R22 test `fmut_disjoint_capture_a55_b10r22`（3 允+2 拒）；`fmut_env_write_b10r9` +4 允；probes b10r22 A55a–e |
| A56 | **R51/B10-R11 A17 边界**：只读闭包（`rd_sa(&sa)`）存活期外部写 `sa.arr[0].inner.r.a`（E0506）/移出 `sa.w`（E0505）→ 拒；闭包体经函数改捕获值不视为纯只读；经函数读非标量/聚合路径外部使用仍保守 | R51 按 Rust 拒/保守 | 写 E0506/移 E0505；读允 | **CLOSED B10-R11（R51）**；B10-R11 test；probes b10r11 A17b/A17c |
| A57 | **A57 族（R52 发现；R54/B10-R14 修复）**：FnMut 闭包（`|| { sa.arr[0]...=9 }` / `|| { sa.w...=9 }`）存活期外部写根 `p5.a` | R52 时 Man 允（run=9/18）→ **R54 拒（E-BORROW-CONFLICT）** | E0506（拒） | **FIXED B10-R14（R54；Man 允→拒，对齐 Rust E0506；IR-83 同族；verify task-133 PASS：行为 FIXED、限定、非通用安全；IR-83 OPEN）**；B10-R14 test `root_write_after_capture_b10r12`（A18d/A18h 拒）；probes b10r14 A18d/A18h |
| A58 | **R55/B10-R15 A17 嵌套边界 + A57 兄弟；R62 更新**：嵌套只读闭包存活期外部写捕获路径（E0506）/移出 `sa.w`（E0505）→ 拒；FnMut 捕获后外部 `&mut p5`/写 `p5.a`（B1/B3/B4/B5）→ 拒（对齐）；**B2（写 `sa.w`）/B6（移 `sa.w`）R62 起允（不相交；Rust 允）** | R55 按 Rust 拒；R62：B2/B6 允（Rust 允）；B1/B3/B4/B5 拒 | E0506/E0505 或允 | **CLOSED B10-R15（R55）+ B10-R22 更新**；probes b10r15 C2/C3/B1–B6；B10-R22 更新 B2/B6→允 |
| A59 | **R24 新发现 → R65/B10-R25 修复（GAP-25/GL-11j P1 codegen；Lead D382；非 P0/IR）**：闭包体内调用 `!` 返回函数（`fn wr_sa(..) ! {..; loop{}}`；`f=||{wr_sa(&mut sa); 1}`）→ R24 `--check` 允但 `store void`（clang 失败）；R25 `--emit-ir` 成功（无 `store void`、含 `unreachable`） | R24 前：--run clang 失败；**R65：emit-ir 成功** | Rust 允（`!` 作语句） | **FIXED B10-R25（R65）**；B10-R25 test `b10_r25_never_call_in_closure_compiles`；probes b10r24 |
| A60 | **A60 族（R66 新残余 → R67/B10-R27 修复；GAP-03；FP 收窄；非新 IR/P0 族）**：Never（`!`）强制转换——`match` never 分支（含无标注）/ `return diverge()` / `let x:i64 = diverge()` / 闭包 `return diverge()` / 实参 `take(diverge())` | R66 拒（E-MIR-MISMATCH / E-TYPE-MISMATCH）；**R67 允（对齐 Rust）** | Rust 允（`!` coerce） | **FIXED B10-R27（R67）**；B10-R27 test `b10_r27_never_coercion_a60`；probes b10r27 + b10r26 |
| A61 | **A61 族（R68/B10-R28 修复；GAP-03；FP 收窄；非新 IR/P0 族）**：`&&`/`||` 操作数 Never（`!`）→ bool 强制转换——`c || diverge()`、`c && diverge()`；R67 前 E-TYPE-MISMATCH；R68 允且**短路保留**（`c=true; c\|\|diverge()`→1；`c=false; c&&diverge()`→2） | R67 前拒 → **R68 允** | Rust 允（`!` coerce；短路） | **FIXED B10-R28（R68）**；B10-R28 test `b10_r28_never_logical_a61`；probes b10r28 X1–X4 |
| A62 | **A62 族（R70/B11-R2 修复；GL-04a 收窄；FP 收窄；非新 IR/P0 族）**：临时自有聚合值/字段可 `drop`——`drop(P(..).s)`→1、`drop(O(..).p.s)`→2、`drop(P(..))`→3、`drop(string_from(..))`→0（Rust 允；R46 时 E-DROP-REF 保守拒）；仍拒下标字段（E0508）/经 &mut（E0507）/经 Box（Rust 允；保守→后续） | R46–R69 拒 → **R70 允** | Rust 允（E0508/E0507 除外） | **FIXED B11-R2（R70）**；B11-R2 test `drop_temporary_owned_values_b11r2`；probes b11r2 T1–T4/R1–R3 |
| A63 | **A63 族（R71/B11-R3 修复；GL-04a 收窄；FP 收窄；非新 IR/P0 族）**：经 Box 字段可 `drop`——`drop(p.b.s); p.k`→2、`drop(b.s); b.k`→3、`drop(box_new(P(..)).s)`→4、`drop(p.b.s); p.b.k+p.k`→5、`drop(o.p.b.s)`→5（Rust 允；R46/B11-R2 时 E-DROP-REF 保守拒）；仍拒：`drop(p.b.s); drop(p.b)`/`drop(p)`（E-USE-AFTER-MOVE；Rust E0382）、`drop(*b)`（Rust 允；保守→后续） | R46–R70 拒 → **R71 允** | Rust 允（Box 解引用移出字段） | **FIXED B11-R3（R71）**；B11-R3 test `drop_box_field_b11r3`；probes b11r3 |
| A64 | **A64 族（R72/B11-R4 修复；GL-04a 收窄；FP 收窄；非新 IR/P0 族）**：Box 解引用移动 `drop(*b)` → 允（= drop(Box)：释放分配+析构内部+标记已移动）——`drop(*b)` local→1、`drop(*p.b); p.k`→2、`drop(*box_new(Q(..)))`→4（Rust 允；R46–B11-R3 保守拒 E-DROP-REF）；仍拒 `drop(*r)`（&mut；E0507）/ `drop(*rb)`（&Box；E0507）；`drop(*b); b.n` → E-USE-AFTER-MOVE（E0382 同） | R46–R71 拒 → **R72 允** | Rust 允（Box DerefMove）；&mut/& 解引用 E0507 | **FIXED B11-R4（R72）**；B11-R4 test `drop_box_deref_b11r4`；probes b11r4 D1–D6 + b11r3 Q2 |
| A65 | **A65 族（R80/B13-R5 修复；GAP-03 A65 修复；FP 收窄；非新 IR/P0 族）**：`if`/`while` 条件为 Never（`!`）→ 允（Rust 同：`!` 强制为 bool）——`if dive() { return 1i64 } return 2i64`、`while dive() { } return 2i64` 编译（发 `Unreachable`；4 O 级 emit-ir 无 `load void`/`store void`）；短路形状 R1 `c=true; if c \|\| dive() { return 5 }`→5、R2 `c=false; if c && dive() { return 5 } return 6`→6、R3 `c=true; while c \|\| dive() { return 7 }`→7（4 O 级）；R67 前 `E-MIR-SWITCH-NOT-INT` | R67 前 E-MIR-SWITCH-NOT-INT → **R80 允** | Rust 允（`!` 强制为 bool） | **FIXED B13-R5（R80）**；test `b13_r5_never_if_while_condition`；probes b13r4 |
| A66 | **A66 族（R81/B13-R6 修复；GAP-03 A66 修复；FP 收窄；非新 IR/P0 族）**：元组元素 Never（`!`）→ 期望元素类型 → 允（Rust 同）——`let x: (i64, bool) = (1i64, dive())`、`(bool, i64) = (true, dive())`、`return (1i64, dive())`、`g((1i64, dive()))`、`(dive(), dive())` 编译（4 O 级 emit-ir rc0、无 `load void`/`store void`/`insertvalue void`）；R67 前 `E-TYPE-MISMATCH`「元组需要 (i64, bool)，却得到 (i64, !)」 | R67 前 E-TYPE-MISMATCH → **R81 允** | Rust 允（`!` 强制为 bool） | **FIXED B13-R6（R81）**；test `b13_r6_tuple_never_coercion`；probes b13r5 |
| A67 | **A67 族（R83/B13-R8 修复；GAP-03 A67 修复；FP 收窄；非新 IR/P0 族）**：`match` 对象为 Never（`!`）→ 允（Rust 同；Man 保守只允 `_` 通配臂）——`match dive() { _ => 1i64 }`、`let x: i64 = match dive() { _ => 1i64 }`、`return match dive() { _ => 7i64 }`、`match dive() { _ => dive2() }` 编译（4 O 级 emit-ir rc0、含 `unreachable`、无 `load void`/`store void`）；R67 前 `E-TYPE-MISMATCH`；literal 模式仍拒（保守） | R67 前 E-TYPE-MISMATCH → **R83 允（`_` 臂；Unreachable）** | Rust 允（`!` 可匹配任意模式） | **FIXED B13-R8（R83）**；test `b13_r7_match_never`；probes b13r6 |
| A68 | **A68 族（R84/B13-R9 修复；GAP-03 A68 修复；FP 收窄；非新 IR/P0 族）**：`drop(dive())`（实参 Never `!`）→ 允（Rust 同）——`drop(dive()); return 2i64`、`let x: i64 = 7i64; drop(dive()); return x`、两次 `drop(dive())` 编译（4 O 级 emit-ir rc0、含 `unreachable`、无 `load void`/`store void`；只求值实参、不产生 Drop 语句）；R67 前 `E-DROP-COPY`；Copy/unit 仍 E-DROP-COPY（`drop(i64)`/`drop(c \|\| dive())`/`drop(unit)`） | R67 前 E-DROP-COPY → **R84 允** | Rust 允（`drop(dive())` rc0；Copy 警告） | **FIXED B13-R9（R84）**；test `b13_r8_drop_never`；probes b13r7 |

## 3. 容器 API

| # | 模式 | Man R39 | Rust | 状态/证据 |
|---|---|---|---|---|
| B1 | 裸局部值聚合 vec_push/set/insert 后源再用 | 拒 | E0382 | **CLOSED R25**；verify R25–R26 |
| B2 | 容器字段/元素/解引用来源（vec_push(vv,sa.w) 等）源再用 | 拒 | E0382/E0508/E0507 | **CLOSED R26/R28**；verify R26/R28 |
| B3 | 合法字段/元组来源 push/set（源不用） | 允 | 允 | **CLOSED R26**；verify |
| B4 | vec_extend 聚合切片（字段/本地数组/&v2） | 拒 | E0507/E0508（模拟） | **CLOSED R28**；verify R28–R29 |
| B5 | 标量 vec_extend（本地/字段数组/临时） | 允 | 允 | **CLOSED R28**；verify |
| B6 | vec_extend(v1, v2) 值传递（Vec<W2>；复制语义） | 拒 | extend 移动允 | **FP（保守；冻结候选）**；independent B6 |
| B7 | **B7 族**：`vec_extend(vv, &[i64])`（`&[i64;N]` 变量/字面量/`&Vec<i64>`/单元素） | R27/R32 时点标拒（矩阵滞后）→ **R50/B10-R10 实测已允**（非新修） | 允（`extend_from_slice` Clone） | **CLOSED B10-R10（R50；矩阵更正）**；B10-R10 test `vec_extend_i64_slice_b10r10`；probes b10r10 B7a–d |
| B8 | vec_extend(vw, &[iw])（Vec<W2> 元素） | 拒 | E0599（非 Clone） | **CLOSED（保守对齐）**；independent B8 |
| B9 | vec_get 值聚合元素（W2/Wn/元组；使用/忽略/实参/format） | 拒 | E0507 | **CLOSED R27**；verify R27 |
| B10 | vec_get 共享标量读链（字段/format/+1/共享引用/return 等） | 允 | 允 | **CLOSED R29**；verify R29 |
| B11 | vec_get 绑定整体/字段/传参/无使用/复制 &mut/format 整体 | 拒 | E0507/拒 | **CLOSED**；R29/R30 |
| B12 | vec_get(vv,0).arr[0].inner.r.a（字段后 Index 只读） | 允 | 允 | **CLOSED R30**；verify R30 |
| B13 | vec_get(...).inner.r.bump(1)/&mut *vec_get(...) | 拒 | 允 | **FP（保守；冻结候选）**；R29/R30/verify |
| B14 | 写 vec_get(...).arr[0].inner.r.a = 9 | 拒（E-NOT-A-PLACE） | 允 | **FP-STRUCT（结构规则；冻结/ack）**；verify R30 ad-hoc |
| B15 | Vec<&mut i64> 重借用；标量 vec_get；vec_remove/vec_pop 聚合 | 允 | 允 | **CLOSED**；R27/R29/R30/verify |
| B16 | 嵌套 Vec<Vec<W2>>/Vec<Vec<i64>> 的 vec_get（绑定/忽略/使用） | 拒 | E0507 | **CLOSED（R32 实测）**；P36a probes |
| B17 | 嵌套 Vec<Vec<..>> 的 vec_push/赋值/源再用跟踪 | 拒源再用/允合法 | E0382/允 | **CLOSED（R32 实测）**；P36a probes |
| B18 | HashMapInsert/HashMapGetOrInsert 字段来源（值聚合） | N/A（类型检查拒 E-UNSUPPORTED） | Rust HashMap<K,W2> 允 insert（移动） | **N/A（HashMap 第一刀仅 i64/i64；非 FN；未来 HashMap agg 值 GAP）**；R33 H33 probes |
| B19 | HashMapGet 路径（返回聚合） | N/A（E-UNSUPPORTED） | Rust get 返回 Option<&V> | **N/A（同上）**；R33 H33 probes |

## 4. 部分移动/字段跟踪

| # | 模式 | Man R39 | Rust | 状态/证据 |
|---|---|---|---|---|
| C1 | 裸局部聚合移动后源再用 | 拒 | E0382 | **CLOSED R22**；verify |
| C2 | 字段/元组部分移动（let h: Wn=sa.w.inner / sa.w / w2.inner / t.0） | 允 | 允 | **CLOSED R25**；verify R25 |
| C3 | 源再用/祖先/根/二次移出/祖先 move | 拒 | E0382 | **CLOSED R25**；verify |
| C4 | sa.w=W2(..) 重初始化祖先后使用；sa.w.inner=Wn(..) 重初始化自身 | 允 | 允 | **CLOSED R25**；P36a probes |
| C5 | 重初始化子字段（sa.w.inner=.. after sa.w moved）/移出后写子字段 | 拒 | E0382 | **CLOSED R25/R26**；verify |
| C6 | 分支互斥移出/else 用/双分支移出/双分支重初始化/单分支重初始化后使用 | 允/允/允/拒 | 允/允/允/E0382 | **CLOSED R25**；verify R25 |
| C7 | 分支移出后 join 使用/写子字段 | 拒 | E0382 | **CLOSED R25**；verify |
| C8 | 同语句重复移动（take_two(sa.w,sa.w) 等） | 拒 | E0382 | **CLOSED R26**；P35f |
| C9 | 跨局部源再用（sa.arr[0]=sb.w 后 sb.w 用） | 拒 | E0382 | **CLOSED（保守对齐）**；R23/R24 |
| C10 | 字段目标←字段来源/元素目标←字段来源/字段→元素目标 允/再用拒 | 允/拒 | 允/E0382 | **CLOSED R24–R26**；P35e/f |
| C11 | vec_push(vv,sa.w) 后重赋/子字段重初始化 | 允/拒 | 允/E0382 | **CLOSED R26**；P35f |
| C12 | 复杂/循环内重初始化组合 | CLOSED（D330 更正对齐；R34 test + B13-R12 抽验；非 FP/非 FN） | Rust E0499/E0382（K5 loop 无条件 break 移出一次：Rust 允） | **CLOSED（D330 2C 更正对齐；B13-R12 记录更正）**：循环/while 重初始化 = Man 拒对齐（非 FP）；R34 `loop_reinit_and_multi_cap_closure_r34`（7 允+8 拒）；B13-R12 `b13_r9_c12_loop_reinit_aligned`（K1–K4/K6 拒 vs Rust E0499/E0382；K5 允→1）；probes b13r8 |
| C13 | 闭包整根 env 字段部分移出（R28） | 已修 | 允 | **CLOSED R31/R32**；R28/R31 |
| C14 | `while` 重初始化 fresh 根后使用 | 拒（&mut 根重借冲突） | E0499 | **CLOSED R34**；R34 test; rustc E0499 |
| C15 | `while` 每轮移出 `sa.w` | 拒 | E0382 | **CLOSED R34**；R34 test; rustc E0382 |
| C16 | `while` 移出+重初始化 fresh 根 | 拒（&mut 根重借冲突） | E0499 | **CLOSED R34**；R34 test; rustc E0499 |
| C17 | `if` 移出 / `else` 重初始化 后使用 | 拒 | E0382 | **CLOSED R34**；R34 test; rustc E0382 |
| C18 | `if` 双分支重初始化（fresh 根）后使用 | 允 | 允 | **CLOSED R34**；R34 test; rustc OK |
| C19 | `loop` 重初始化 fresh 根 + break 后使用 | 拒（&mut 根重借冲突） | E0499 | **CLOSED R34**；R34 test; rustc E0499 |
| C20 | `loop` 移出 + 条件 break | 拒 | E0382 | **CLOSED R34**；R34 test; rustc E0382 |
| C21 | `loop { let g=sa.w; break }`（无条件 break 移出一次） | 允 | 允 | **CLOSED R34**；R34 test; rustc OK |
| C22 | `if` 两分支各移出一次（无后续使用） | 允 | 允 | **CLOSED R34**；R34 test; rustc OK |
| C23 | `while i<2 { sa.w=W2(fresh13); let g=sa.w; sa.w=W2(fresh15); i+=1 }; sa.w.inner.r.a`（循环内字段重借用 + 移出/重赋） | 允 | E0499（rustc 保守：循环出口旧值可能仍持借） | **FN-DIFF（rustc-conservative；运行时安全；非 P0；待 Lead 决定修/接受）**；R34 probe M10 man+rs; X_b/Z3/Z4 |
| C23b | 循环内字段重借用（C23 同族；Lead D329/D330：Rust 保守差异、非 Man FN/P0、接受文档化不修） | 允 | E0499（rustc 保守） | **FN-DIFF（接受文档化；不修）**；D329/D330 矩阵 2C 32cf8fa2 |

## 5. 索引/解引用

| # | 模式 | Man R39 | Rust | 状态/证据 |
|---|---|---|---|---|
| D1 | 元素来源→具名局部（let h: Wn=sa.arr[0].inner 等） | 拒 | E0508/E0507 | **CLOSED R25**；verify R25 |
| D2 | *r 移出值聚合（let h: W2=*r） | 拒 | E0507 | **CLOSED R25**；verify R25 |
| D3 | 元素/解引用进实参/聚合（take_w2(sa.arr[0]) 等） | 拒 | E0508/E0507 | **CLOSED R21/R26**；verify R26 |
| D4 | 字段/元组部分移动进实参/聚合 | 允 | 允 | **CLOSED R26**；P35f |
| D5 | vec_get(...).arr[0].inner.r.a / ix[1] / w.inner.r.a 只读 | 允 | 允 | **CLOSED R30**；verify R30 |
| D6 | 直接索引读 vv[0].inner.r.a / vs[0].arr[0].inner.r.a | 允 | 允 | **CLOSED（R32 探针）**；P36a |
| D7 | 直接索引写 vv[0].arr[0].inner.r.a=9 | 允 | 允 | **CLOSED（P35j 探针）**；P35j |
| D8 | *r 共享/可变借用、字段链重借用（&mut *sa.w.inner.r 等） | 允 | 允 | **CLOSED（R25/R27/R29）**；verify |
| D9 | 元素目标←元素来源（sa.arr[0]=sa.arr[1]） | 拒 | E0508 | **CLOSED R26**；verify |
| D10 | 把 &mut 字段移出到局部（`let g: &mut Pair = sa.w.r`；同 A16） | R7–R42 拒 → **R43/B10-R3 允** | 允 | **FIXED B10-R3（R43）**；同上 |
| D11 | let r: &mut Pair = sa.w.inner.r（复制 &mut 出 index/field） | 拒 | E0507（index）/部分允 | **CLOSED（R29/R30 探针）**；R29/R30 |

## 6. 分支/循环/重初始化/返回

| # | 模式 | Man R39 | Rust | 状态/证据 |
|---|---|---|---|---|
| E1 | CFG 路径敏感 may-moved（if/else 互斥、双分支、join、loop 重初始化） | 对齐主要例；近似 | 视 | **CLOSED R24/R25（主要例）；复杂/循环 UNVERIFIED**；verify R24/R25 |
| E2 | loop move-once-break / reinit-then-cond-break / if-return-else-reinit | 允 | 允 | **CLOSED R24**；R24 probes |
| E3 | while/loop move then join use / single-branch reinit | 拒 | E0382 | **CLOSED R24/R25**；verify |
| E4 | return 标量/局部 | 允 | 允 | **CLOSED**；verify |
| E5 | return t.0 / return w（返回含 &mut 聚合） | 拒 | 允 | **GAP-03（v1 无生命周期；非 FN；不写成已实现）**；R21–R32 一致 |
| E6 | 返回 &mut/共享引用（v1 无生命周期） | 拒 | 允（需生命周期） | **GAP-03 边界**；R21–R32 |
| E7 | 入口块重初始化/调用实参移动（R23） | 对齐 | 视 | **CLOSED R23**；verify |

## 7. 汇总（FN / 必修 / 未验证 / 冻结 / GAP）

- **FN**：**FN=2 族（含嵌套/别名链）R37–R39 全部修复（待 verify 复核）**：D325 族 A26 R34/A29 R35；FN-2 直接 A34/A35/A39 R37；嵌套 A43 R38；**FnA/FnB（D344）A45/A46 R39**；**修复后 FN-OPEN 0（待 R40/P36 终稿 verify）**；**更正：R38「FN-OPEN 0」不成立（FnA/FnB 残留真实别名，D344）→ R39 修复**；两闭包同字段仍拒。
- **FN-DIFF（rustc 保守；运行时安全；非 P0；D329/D330 接受文档化）**：C23/C23b（循环内字段重借用）、A32（H7/H8 闭包移出字段后重初始化）。
- **FP 保守（非 FN）**：**A47 FIXED B10-R2；A16/D10 FIXED B10-R3；A13 FIXED B10-R4；A14 FIXED B10-R8；A17 FIXED B10-R11**；**A15 CLOSED B10-R9、B7 CLOSED B10-R10、A18 CLOSED B10-R12（对齐项）**；B6/B13/B14/**A55（A15 残留）**；**A40 族 FIXED B10-R1（R41）**；冻结候选/记录→B10+。**A57 FIXED B10-R14（R54）**：FnMut 存活期外部写根 → 拒（对齐 Rust E0506；IR-83 同族）；**A55 FIXED B10-R22（R62）**：FnMut 存活期外部访问不相交字段 → 允（对齐 Rust 2021 不相交捕获）；**A59 FIXED B10-R25（R65）**：闭包体 never 返回调用 `store void` codegen 修复（GAP-25/GL-11j P1；Lead D382；非 P0/IR）；**A60 FIXED B10-R27（R67；GAP-03 修复）**：Never 强制转换 → 允（match/return/let/实参/闭包）；**A61 FIXED B10-R28（R68；GAP-03）**：`&&`/`||` 操作数 Never → bool（短路保留）；**A62 FIXED B11-R2（R70；GL-04a）**：临时自有值/字段可 `drop`；**A63 FIXED B11-R3（R71；GL-04a）**：经 Box 字段可 `drop`；**A64 FIXED B11-R4（R72；GL-04a）**：Box 解引用 `drop(*b)` → 允（= drop(Box)）；**A65 FIXED B13-R5（R80；GAP-03）**：`if`/`while` 条件 Never → 允（Unreachable）；**A66 FIXED B13-R6（R81；GAP-03）**：元组元素 Never → 期望类型；**A67 FIXED B13-R8（R83；GAP-03）**：`match` 对象 Never → 允（`_` 臂；Unreachable）；**A68 FIXED B13-R9（R84；GAP-03）**：`drop(dive())` 实参 Never → 允（只求值）。 **C12 CLOSED（D330 对齐；R87 记录更正 + 抽验）**：循环重初始化组合 → 拒与 Rust E0499/E0382 对齐。
- **P36c/R39 必修**：FnA/FnB → FIXED R39（待 verify）；HashMapInsert/HashMapGetOrInsert 字段来源 → N/A；HashMapGet 聚合路径 → N/A；A16/D10 冻结（待 Lead 确认）；其余未验证/复杂项 → 冻结→R41+。**B10-R1（R41+）**：A40 族 → FIXED；**B10-R2（R42+）**：A47 → FIXED；**B10-R3（R43+）**：A16/D10 → FIXED；**B10-R3（R43+）**：A16/D10 → FIXED；**B10-R4（R44+）**：A13 → FIXED；**B10-R5**：GAP-25 错编译探针（B10 形状多 O 级）；**B10-R6（R46+）**：A53 drop(p.s) 字段析构（GL-04a；core-first；临时/Box 保守）；**B10-R7**：GAP-25 错编译探针批 2；**B10-R8（R48+）**：A14 嵌套闭包（深捕获路径/深移出）；**B10-R9（R49）**：A15 矩阵更正（当前已允；A55 残留保守）；**B10-R10（R50）**：B7 矩阵更正（当前已允；B6 值传递仍 FP；B8 保守拒）；**B10-R11（R51+）**：A17 闭包共享引用调用（纯只读体扩展）；**B10-R12（R52）**：A18 细化 + A57 新发现；**B10-R14（R54）**：A57 收紧（Man 允→拒，对齐 Rust E0506）；**B10-R15（R55+）**：A17 嵌套（纯只读递归）；**B10-R22（R62）**：A55 收窄（不相交访问允）；**B10-R25（R65）**：never-call `store void` codegen 修复（A59）；**B10-R26（R66）**：Never 边界批 10（R25 泛化；A60 登记）；**B10-R27（R67）**：A60 Never 强制转换修复（verify/emit/HIR match join）；**B10-R28（R68）**：A61 Never 逻辑运算修复；**B11-R2（R70）**：A62 临时 drop 收窄；**B11-R3（R71）**：A63 经 Box 字段 drop 收窄；**B11-R4（R72）**：A64 Box 解引用 drop（`is_drop_place` Deref(Box) + lowering `*Box`→Box）；FN-2 回归保持。
- **低价值保守 FP（冻结文档化；R41+/post-Gate-L；不写成已验证）**：A13 捕获后共享读同一字段；A14 嵌套闭包；A15 FnMut 写 env；A16/D10 移出 `&mut` 字段；A17 间接读 env（A22–A25 已收窄）；A18 根 `&mut` 写；B6 `vec_extend(v1,v2)`；B7 `vec_extend` Vec<i64> 元素；B13 `vec_get` 可变/`&mut *vec_get`；B14 `vec_get` 写；C12 已更正对齐；A40 族；A47。
- **GAP（非 FN）**：E5/E6（`return t.0`/`return w`/返回引用；v1 无生命周期）→ GAP-03；A27 闭包返回元素亦先触发 E-BORROW-ESCAPE；不宣称已支持。
- **IR-83**：**OPEN（不关闭/不新开）**；D325 族 + FN-2（含嵌套/别名链）已修（R34/R35/R37/R38/R39；待 verify）；FN/P0/未验证在 P36c 收敛后由 Lead/verify 决定关闭时机。

## 8. 证据与限制

- 独立矩阵：`8b4d800a`；2A `6f867300`；2B `434974e9`；2C `32cf8fa2`；2D/D332/D333；2E `907f0b9e`；2F `814ea1de`；D335/D337/D340/D342/D344/D345。
- 探针：`r36/`（N1–N6）；`r37/`（N1–N16、L1–L8）；`r38/`（K1–K13）；`r39/`（FnA/FnB、P1–P9、M1–M8 + README）；**`b10r1/`（C1–C12 + README）**；**`b10r2/`（Q1–Q10 + README）**；**`b10r3/`（A1–A10/B1–B2/G1–G9/H1–H2 + README）**；**`b10r4/`（K3/L1–L6 + README）**；**`b10r6/`（D1–D4/E1–E9 + README）**；**`b10r8/`（N1–N3/Q1–Q4/R1–R4 + README）**；**`b10r9/`（A15_1–A15_7 + README）**；**`b10r10/`（B6/B7a–d/B8/B13/B14/A17/A18 + README）**；**`b10r11/`（A17a–e + README）**；**`b10r12/`（A18a–j + README）**；**`b10r14/`（A18a–j/R1–R4/A15_1–7 + README）**；**`b10r15/`（C1–C4/B1–B6 + README）**；**`b10r22/`（A55a–e + README）**；**`b10r24/`（A17mut 允许 + never-call 样本 + README）**；**`b10r26/`（Never 边界 N1/N3/N4/N5b/N6/N7/N8 + README）**；**`b10r27/`（A60 修复 T1–T3/U1–U3 + README）**；**`b10r28/`（A61 修复 X1–X4 + README）**；**`b11r1/`（Never 控制流 Z1–Z4/Z6/Z7）**；**`b11r2/`（A62 T1–T4/R1–R3 + README）**；**`b11r3/`（A63 Q5/S1/S2/S3/S6 + S4/S5/Q2 + README）**；**`b11r4/`（A64 D1–D6 + README）**。；**`b13r4/`（A65 N1/N2/R1–R3 + README）**；**`b13r5/`（A66 N7/N11/T1–T3 + R4 + README）**；**`b13r6/`（A67 N5/K1–K3 + K4/K5 + README）**；**`b13r7/`（A68 N4/D1–D3 + D4–D6 + README）**；**`b13r8/`（C12 K1–K6 + README）**
- R39 回归测试：`fn_once_nested_inner_and_alias_chain_r39`（6 允+8 拒）；`borrow_soundness` 167→168；总测试 1900；R-12 11/11（sha `38F9CDF4…`）；evidence OK（129/1904/6/1898/1900）。**R41/B10-R1**：`fn_once_path_sensitive_consumption_b10r1`（4 允+7 拒）；borrow **169**；总测试 **1901**；R-12 11/11（sha `FE522860B20647BC`）；evidence OK（129/1905/6/1899/1901）。**R42/B10-R2**：`readonly_nested_closure_twice_b10r2`（4 允+6 拒）；borrow **170**；总测试 **1902**；R-12 11/11（sha `9C0F06712078DD95`）；evidence OK（129/1906/6/1900/1902）。**R43/B10-R3**：`implicit_reborrow_and_mut_field_b10r3`（10 允+4 拒）；borrow **171**；总测试 **1903**；R-12 11/11（sha `D4BBFB8853B3C1FD`）；evidence OK（129/1907/6/1901/1903）。**R44/B10-R4**：`shared_read_after_closure_capture_b10r4`（4 允+3 拒）；borrow **172**；总测试 **1904**；R-12 11/11（sha `7C3DBD39FD620647`）；evidence OK（129/1908/6/1902/1904）。**R45/B10-R5**：`miscompile_probes::b10_closure_reborrow_probes_across_opt_levels`（5 案例×4 O 级）；总测试 **1905**。**R46/B10-R6**：`drop_frontend::drop_owned_field_moves_out_b10r6`（4 允+9 拒）；总测试 **1906**；R-12 11/11（sha `2C126DB76A6A847A`）；evidence OK（129/1910/6/1904/1906）。**R47/B10-R7**：`miscompile_probes::b9_b10_closure_drop_probes_across_opt_levels`（6 案例×4 O 级）；总测试 **1907**。**R48/B10-R8**：`nested_readonly_closure_capture_b10r8`（5 允+5 拒）；borrow **173**；总测试 **1908**；R-12 11/11（sha `F413AD210324015A`）；evidence OK（129/1912/6/1906/1908）。**R49/B10-R9**：`fmut_env_write_b10r9`（4 允+1 拒）；borrow **174**；总测试 **1909**；R-12 11/11（sha `F413AD210324015A`）；evidence OK（129/1913/6/1907/1909）。**R50/B10-R10**：`vec_extend_i64_slice_b10r10`（4 允+2 拒）；borrow **175**；总测试 **1910**；R-12 11/11（sha `F413AD210324015A`）；evidence OK（129/1914/6/1908/1910）。**R51/B10-R11**：`indirect_env_shared_ref_b10r11`（3 允+2 拒）；borrow **176**；总测试 **1911**；R-12 11/11（sha `3B1B8AAED74B439F`）；evidence OK（129/1915/6/1909/1911）。**R52/B10-R12**：`root_write_after_capture_b10r12`（3 拒+3 允）；borrow **177**；总测试 **1912**；R-12 11/11（sha `0F8CDC9F39FFADBA`）；evidence OK（129/1916/6/1910/1912）。**R54/B10-R14**：`root_write_after_capture_b10r12` +A18d/A18h 拒（3+2 拒、3 允）；borrow **177** 不变；总测试 **1912** 不变；R-12 11/11（sha `981F691B917D620D`）；evidence OK（129/1916/6/1910/1912）。**R55/B10-R15**：`nested_indirect_env_b10r15`（2 允+2 拒）；borrow **178**；总测试 **1913**；R-12 11/11（sha `D7332DD52F5E0894`）；evidence OK（129/1917/6/1911/1913）。**R62/B10-R22**：`fmut_disjoint_capture_a55_b10r22`（3 允+2 拒）+ `fmut_env_write_b10r9` +4 允；borrow **179**；总测试 **1919**；R-12 11/11（sha `06FA7FE956B3A8E9`）；evidence OK（129/1923/6/1917/1919）。**R64/B10-R24**：batch9（A17mut 允许 2×4 O 级 + D1–D5）；总测试 **1921**。**R65/B10-R25**：`b10_r25_never_call_in_closure_compiles`（--emit-ir 4 O 级无 `store void`）；borrow **179**；总测试 **1922**；R-12 11/11（sha `01996AC0CE60B0B2`）；evidence OK（129/1926/6/1920/1922）。**R66/B10-R26**：`b10_r26_never_codegen_boundaries`（4 形状×4 O 级 emit-ir）；borrow **179**；总测试 **1923**；R-12 11/11（sha `01996AC0CE60B0B2`）；evidence OK（129/1927/6/1921/1923）。**R67/B10-R27**：`b10_r27_never_coercion_a60`（3 运行值×4 O 级 + 6 emit-ir×4 O 级）；borrow **179**；总测试 **1924**；R-12 11/11（sha `61F76BD21DA1D45A`）；evidence OK（129/1928/6/1922/1924）。**R68/B10-R28**：`b10_r28_never_logical_a61`（2 运行值×4 O 级 + 2 emit-ir×4 O 级）；borrow **179**；总测试 **1925**；R-12 11/11（sha `88C170AAB2199DFB`）；evidence OK（129/1929/6/1923/1925）。**R69/B11-R1**：批 11 Never 控制流（6 形状×4 O 级）；总测试 **1926**。**R70/B11-R2**：`drop_temporary_owned_values_b11r2`；borrow **179**；总测试 **1927**；R-12 11/11（sha `90828DB892B9E539`）；evidence OK（129/1931/6/1925/1927）。**R71/B11-R3**：`drop_box_field_b11r3`；borrow **179**；总测试 **1928**；R-12 11/11（sha `F45560919FBBB60F`）；evidence OK（129/1932/6/1926/1928）。**R72/B11-R4**：`drop_box_deref_b11r4`；borrow **179**；总测试 **1929**；R-12 11/11（sha `F06F183293A64A27`）；evidence OK（129/1933/6/1927/1929）。 **R73–R79（GAP-25 批 12–17；B13-R3 评估）**：见 `summary.r73`–`r79`（探针 b11r2–b11r4/b11r6/b12r1/b13r1–b13r3；总测试 1929→1935）；**R80/B13-R5**：`b13_r5_never_if_while_condition`；`miscompile_probes` **29/29**；borrow **179**；总测试 **1936**；R-12 11/11（sha `14819B56153EBBD6`）；evidence OK（129/1940/6/1934/1936）。 **R81/B13-R6**：`b13_r6_tuple_never_coercion`；`miscompile_probes` **30/30**；borrow **179**；总测试 **1937**；R-12 11/11（sha `D3A04DE817B44695`）；evidence OK（129/1941/6/1935/1937）。 **R82/B13-R7**：记录对齐（evidence-counts commit→fa01b611；D391/task-149 标注；DAP note；docs-only）；**R83/B13-R8**：`b13_r7_match_never`；`miscompile_probes` **31/31**；borrow **179**；总测试 **1938**；R-12 11/11（sha `BF288E0FCC3D5108`）；evidence OK（129/1942/6/1936/1938）。 **R84/B13-R9**：`b13_r8_drop_never`；`miscompile_probes` **32/32**；borrow **179**；总测试 **1939**；R-12 11/11（sha `AADCC60594F1B8FA`）；evidence OK（129/1943/6/1937/1939）。 **R85/B13-R10**：task-153 DAP 测试加固（轮询+proc_cpu Err；3 测试本机 PASS；test-only）；**R86/B13-R11**：GL-04a/GL-11i Drop・RAII 评估（docs-only）；**R87/B13-R12**：`b13_r9_c12_loop_reinit_aligned`；`miscompile_probes` **33/33**；borrow **179**；总测试 **1940**；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）；evidence OK（1944/6/1937/1940）；矩阵 C12→CLOSED（92/0）。
- 限制：非形式化等价证明；未 fuzz；R39/R41–R62 修复待 verify 独立复核；B6/B13/B14 为保守 FP（冻结，不写成已验证；B6/B13/B14 需 Vec/place 结构改造）；A57 FIXED B10-R14（verify task-133 PASS；行为 FIXED、限定、非通用安全；IR-83 OPEN）；**A55 FIXED B10-R22（R62）**；A32/H7/H8 与 C23/C23b 为 rustc 保守差异；`drop` 字段：R70–R72 收窄（临时/Box 字段/Box 解引用允）；R80 A65 if/while 条件 Never 允；`drop(dive())` 与 `match dive()` 仍另记（元组 Never 强转 R81 已允）；嵌套闭包 Index 处路径截断（前缀重叠）；**B9 clean 36/40（D355：P36a/P36c clean、P36b/P36 不 clean；R33–R36 不 clean）；B10 停 28/40；**B11 6/40、B12 1/40、B13 5/40**；IR-83 OPEN；D363/D365 成本红线（每轮单次推送）**；不预判 v57。
- **批 164（R235/B18-R37；GAP-25/GL-11j）**：函数指针/高阶回调（双参 fnptr/struct 字段/Vec 元素/数组表/谓词/fold/pick/三层链）4 O 级 9 形状×4 O 级——N1→42；N2→16；N3→6；N4→16；N5→29；N6→12；N7→34；N8→20；N9→36；`miscompile_probes` **181/181**（180→181）；探针 `b18r37/`；tests 2107；矩阵 129 行不变；记录：fnptr 作参数/返回/字段/Vec/数组；双参 fnptr；谓词 fn(i64)->bool；fold；pick；chain3；数组元素直接调用→E-RESOLVE-NOT-CALLABLE（先绑定局部变量）。
- **批 163（R234/B18-R36；GAP-25/GL-11j）**：字符串/字符边界（空串/100 长串/insert-remove 序列/replace/truncate-clear/端切片/reverse/比较）4 O 级 9 形状×4 O 级——M1→6；M2→100；M3→41；M4→5；M5→3；M6→31；M7→4；M8→51；M9→17；`miscompile_probes` **180/180**（179→180）；探针 `b18r36/`；tests 2106；矩阵 129 行不变；记录：空串/100 长串/insert-remove-truncate-clear 序列/replace 全量与未命中/端切片/reverse/string_eq_str+string_eq。
- **批 162（R233/B18-R35；GAP-25/GL-11j）**：边界/数值边界（负除模/MAX-MIN/u64max/i32边界/算术右移/u8边界/负模归一/abs）4 O 级 9 形状×4 O 级——K1→89；K2→1；K3→1；K4→1；K5→1；K6→1；K7→1；K8→2；K9→9；`miscompile_probes` **179/179**（178→179）；探针 `b18r35/`；tests 2105；矩阵 129 行不变；记录：负 div/mod 截断向零；i64 MAX/MIN、i32 边界、u64 MAX、u8 边界；负数算术右移；负模归一；abs。
- **批 161（R232/B18-R34；GAP-25/GL-11j）**：综合算法（区间合并/并集/会议重叠/拓扑/Dijkstra/贪心/活动选择/股票/旋转数组）4 O 级 9 形状×4 O 级——J1→32；J2→9；J3→3；J4→1；J5→23；J6→6；J7→3；J8→5；J9→4；`miscompile_probes` **178/178**（177→178）；探针 `b18r34/`；tests 2104；矩阵 129 行不变；记录：区间合并/并集/重叠；Kahn 拓扑；O(n²) Dijkstra；贪心找零；活动选择；股票；旋转二分。
- **批 160（R231/B18-R33；GAP-25/GL-11j）**：tuple 容器 `Vec<(i64,i64)>`/数组/按和排序/映射/过滤 4 O 级 9 形状×4 O 级——I1→21；I2→79；I3→83；I4→44；I5→3；I6→15；I7→65；I8→8；I9→7；`miscompile_probes` **177/177**（176→177）；探针 `b18r33/`；tests 2103；矩阵 129 行不变；记录：Vec<(i64,i64)> / 数组 tuple；p.0/p.1；swap 返回 tuple；按和冒泡；map_pair；filter 求和；绝对差。
- **批 159（R230/B18-R32；GAP-25/GL-11j）**：递归数据结构（堆式数组二叉树/BST 搜索/最小堆 heapify+提取）4 O 级 9 形状×4 O 级——H1→37；H2→91；H3→58；H4→3；H5→4；H6→7；H7→21；H8→8；H9→22；`miscompile_probes` **176/176**（175→176）；探针 `b18r32/`；tests 2102；矩阵 129 行不变；记录：堆式数组二叉树；递归 &[i64]+usize+&mut Vec 中序/前序；树高/叶子/节点/最大路径；BST 深度；最小堆 heapify+提取。
- **批 158（R229/B18-R31；GAP-25/GL-11j）**：结构体值语义：嵌套 struct/Option/Result 字段/Vec<Pt>/嵌套 &mut self/按值传参 4 O 级 9 形状×4 O 级——G1→19；G2→9；G3→12；G4→13；G5→34；G6→17；G7→10；G8→46；G9→12；`miscompile_probes` **175/175**（174→175）；探针 `b18r31/`；tests 2101；矩阵 129 行不变；记录：struct 拷贝值语义；嵌套字段；Option/Result 字段 match；Option<Pt>/Result<Pt,i64>；Vec<Pt>；o.i.shift &mut self；按值传 struct。
- **批 157（R228/B18-R30；GAP-25/GL-11j）**：多函数模块/相互调用（函数链/多参/clamp/Vec/struct/enum/Option/切片/tuple）4 O 级 9 形状×4 O 级——F1→22；F2→8；F3→10；F4→48；F5→6；F6→12；F7→3；F8→10；F9→73；`miscompile_probes` **174/174**（173→174）；探针 `b18r30/`；tests 2100；矩阵 129 行不变；记录：函数链/多参 clamp；Vec 按值；struct 返回/传参；enum 返回+match；Option 返回+match；&[i64] 收 &arr；tuple 返回。
- **批 156（R227/B18-R29；GAP-25/GL-11j）**：状态机/控制流（红绿灯/闸机/DFA/continue-break/retry/enum 折叠）4 O 级 9 形状×4 O 级——E1→3；E2→20；E3→2；E4→100；E5→14；E6→10；E7→31；E8→32；E9→75；`miscompile_probes` **173/173**（172→173）；探针 `b18r29/`；tests 2099；矩阵 129 行不变；记录：enum 状态 + next 返回 match；if/else 迁移；while continue/break + 嵌套 break；bool 翻转；Vec<enum载荷> for-in match 折叠。
- **批 155（R226/B18-R28；GAP-25/GL-11j）**：迭代数值算法（素数试除/整数 sqrt/调和/gcd-lcm/矩阵快速幂/fib/Collatz）4 O 级 9 形状×4 O 级——B1→15；B2→77；B3→12；B4→112；B5→6；B6→64；B7→83；B8→144；B9→111；`miscompile_probes` **172/172**（171→172）；探针 `b18r28/`；tests 2098；矩阵 129 行不变；记录：试除素数/整数 sqrt Newton/调和 f64/质因数/gcd-lcm/Mat struct 矩阵快速幂/迭代 fib/Collatz；返回值低 8 位。
- **批 154（R225/B18-R27；GAP-25/GL-11j）**：进制转换/大数（2/3/10/16 进制、罗马数字、竖式乘法、快速幂）4 O 级 9 形状×4 O 级——A1→4；A2→45；A3→47；A4→50；A5→14；A6→15；A7→27；A8→24；A9→46；`miscompile_probes` **171/171**（170→171）；探针 `b18r27/`；tests 2097；矩阵 129 行不变；记录：2/3/10/16 进制拆分重组；罗马数字 &str 逐字符；竖式乘法进位；快速幂 mod；数位和。
- **批 153（R224/B18-R26；GAP-25/GL-11j）**：HashMap 排序/去重/Top-K（词频/众数/键排序/两数和/最长连续序列）4 O 级 9 形状×4 O 级——D1→31；D2→4；D3→3；D4→14；D5→4；D6→15；D7→5；D8→1；D9→4；`miscompile_probes` **170/170**（169→170）；探针 `b18r26/`；tests 2096；矩阵 129 行不变；记录：HashMap<i64,i64> 词频/去重/众数/Top-2/键排序/字符频次（char as i64 键）/两数和/最长连续；get 缺键 panic → 先 contains；仅 i64,i64。
- **批 152（R223/B18-R25；GAP-25/GL-11j）**：动态规划（LCS/背包/编辑距离/LIS/找零/fib/Kadane/路径）4 O 级 9 形状×4 O 级——Y1→3；Y2→3；Y3→7；Y4→3；Y5→4；Y6→3；Y7→55；Y8→6；Y9→6；`miscompile_probes` **169/169**（168→169）；探针 `b18r25/`；tests 2095；矩阵 129 行不变；记录：二维/一维 DP 表；LCS/0-1 背包/编辑距离/LIS/找零/fib/Kadane/唯一路径；切片串比较；min/max 手写。
- **批 151（R222/B18-R24；GAP-25/GL-11j）**：图/邻接矩阵 BFS/DFS（距离/可达/边数/度数/连通分量/三角/最短路）4 O 级 9 形状×4 O 级——X1→7；X2→5；X3→10；X4→5；X5→3；X6→3；X7→8；X8→2；X9→3；`miscompile_probes` **168/168**（167→168）；探针 `b18r24/`；tests 2094；矩阵 129 行不变；记录：邻接矩阵 [[i64;5];5]；Vec BFS 队列/DFS 栈 + visited/dist 数组；边数/度数/连通分量/三角/最短路。
- **批 150（R221/B18-R23；GAP-25/GL-11j）**：栈/队列（Vec 实现；括号匹配/双栈队列/环形队列/RPN/最小栈）4 O 级 9 形状×4 O 级——W1→32；W2→10；W3→12；W4→41；W5→51；W6→23；W7→14；W8→3；W9→3；`miscompile_probes` **167/167**（166→167）；探针 `b18r23/`；tests 2093；矩阵 129 行不变；记录：Vec 栈 push/pop/栈顶；双栈队列（b 空才转移）；环形队列 cap4 回绕；最小栈；RPN；二进制入栈；括号匹配/最大深度（&s[i..i+1]）；W-UNUSED-VARIABLE 限制。
- **批 149（R220/B18-R22；GAP-25/GL-11j）**：字符串算法（反转/回文/KMP/变位词/旋转）4 O 级 9 形状×4 O 级——V1→5；V2→11；V3→25；V4→4；V5→5；V6→11；V7→4；V8→31；V9→61；`miscompile_probes` **166/166**（165→166）；探针 `b18r22/`；tests 2092；矩阵 129 行不变；记录：string_pop 须 let mut；反转/回文/计数/KMP 前缀（&s[i..i+1]）/anagram Vec<char>+vec_sort/词数/去重/切片左旋。
- **批 148（R219/B18-R21；GAP-25/GL-11j）**：搜索/二分算法手写 4 O 级 9 形状×4 O 级——T1→3；T2→11；T3→13；T4→29；T5→31；T6→13；T7→17；T8→42；T9→3；`miscompile_probes` **165/165**（164→165）；探针 `b18r21/`；tests 2091；矩阵 129 行不变；记录：手写二分（lo<=hi / lo<hi 两种）lower_bound；线性查；计数+首现；两指针 two-sum；滑窗 max；二分找峰；缺数公式。
- **批 147（R218/B18-R20；GAP-25/GL-11j）**：手写排序算法（冒泡/选择/插入/计数/归并/划分/逆序对）4 O 级 9 形状×4 O 级——S1→15；S2→37；S3→34；S4→13；S5→51；S6→64；S7→33；S8→45；S9→10；`miscompile_probes` **164/164**（163→164）；探针 `b18r20/`；tests 2090；矩阵 129 行不变；记录：嵌套 while/usize 下标/交换；冒泡/选择/插入/计数/归并/Lomuto 划分/有序插入/逆序对；vec_insert；两有序归并；-1i64 as usize + 1usize → usize 溢出 trap（4 O 级一致；defined failure）。
- **批 146（R217/B18-R19；GAP-25/GL-11j）**：整数宽度/转换（u8/u16/u32/u64/i32/usize）4 O 级 9 形状×4 O 级——J1→10；J2→244；J3→3；J4→8；J5→34；J6→30；J7→14；J8→44；J9→96；`miscompile_probes` **163/163**（162→163）；探针 `b18r19/`；tests 2089；矩阵 129 行不变；记录：u8/u16/u32/u64/i32/usize 字面量/as；[u8;N] for-in；u32/u64/u16 算术；i64 as u8 截断 300→44；i32 -7/3=-2；usize↔i64。
- **批 145（R216/B18-R18；GAP-25/GL-11j）**：const/static 组合 4 O 级 9 形状×4 O 级——K1→10；K2→10；K3→14；K4→14；K5→5；K6→10；K7→8；K8→12；K9→15；`miscompile_probes` **162/162**（161→162）；探针 `b18r18/`；tests 2088；矩阵 129 行不变；记录：const N:usize 作数组长度；const 推导/bool/&str/构造实参/循环上界；static *X、static bool、fn 内 static；两 static 乘加。
- **批 144（R215/B18-R17；GAP-25/GL-11j）**：`&mut` 参数/借用方法组合 4 O 级 9 形状×4 O 级——U1→7；U2→17；U3→83；U4→27；U5→4；U6→13；U7→10；U8→12；U9→75；`miscompile_probes` **161/161**（160→161）；探针 `b18r17/`；tests 2087；矩阵 129 行不变；记录：&mut i64/*p；&mut S 字段；&mut Vec push/index 写；&mut String；&mut [i64] 切片；&mut self 经参数；两 &mut 同调；&mut [i64;3] 直接下标→E-TYPE-MISMATCH。
- **批 143（R214/B18-R16；GAP-25/GL-11j）**：多重循环/矩阵算法 4 O 级 9 形状×4 O 级——Q1→69；Q2→64；Q3→75；Q4→59；Q5→15；Q6→9；Q7→6；Q8→8；Q9→45；`miscompile_probes` **160/160**（159→160）；探针 `b18r16/`；tests 2086；矩阵 129 行不变；记录：二维数组可变写；三层 while 矩阵乘/转置/行列和/对角/最大值/单位阵；内层 break；两层 for-in。
- **批 142（R213/B18-R15；GAP-25/GL-11j）**：浮点算法 4 O 级 9 形状×4 O 级——Z1→1；Z2→55；Z3→141；Z4→33；Z5→5；Z6→4；Z7→15；Z8→21；Z9→30；`miscompile_probes` **159/159**（158→159）；探针 `b18r15/`；tests 2085；矩阵 129 行不变；记录：f64 字面量/四则/比较；循环累加；Newton sqrt；fmin/fmax；[f64;4] for-in；struct f64 字段；i64 as f64 / f64 as i64 截断。
- **批 141（R212/B18-R14；GAP-25/GL-11j）**：enum 载荷 + match + Result 综合 4 O 级 9 形状×4 O 级——G1→12；G2→57；G3→4；G4→6；G5→68；G6→40；G7→83；G8→115；G9→6；`miscompile_probes` **158/158**（157→158）；探针 `b18r14/`；tests 2084；矩阵 129 行不变；记录：enum 元组/struct/String/Vec/Option 载荷 + match；match self 方法；Result<E,i64> 两层 match；嵌套 enum；Vec<Light> for-in；块臂→E-PARSE-EXPR、嵌套模式→E-PARSE-TOKEN。
- **批 140（R211/B18-R13；GAP-25/GL-11j）**：struct 数组字段/嵌套 struct/数组元素 struct 4 O 级 9 形状×4 O 级——P1→24；P2→15；P3→73；P4→10；P5→194；P6→41；P7→22；P8→26；P9→19；`miscompile_probes` **157/157**（156→157）；探针 `b18r13/`；tests 2083；矩阵 129 行不变；记录：struct 数组字段/嵌套 struct/数组元素 struct；for-in 数组字段；o.i.v 字段链；&mut self 经嵌套字段；数组元素值拷贝；函数返回 struct 作元素。
- **批 139（R210/B18-R12；GAP-25/GL-11j）**：format/format_into 字符串构建 4 O 级 9 形状×4 O 级——F1→41；F2→91；F3→5；F4→31；F5→7；F6→4；F7→4；F8→172；F9→5；`miscompile_probes` **156/156**（155→156）；探针 `b18r12/`；tests 2082；矩阵 129 行不变；记录：format(i64/f64/bool/&str)；format_into -> Result<usize,usize>（Ok 字节/Err need）；buf u8 数组；成功读字节；format 结果可 push；char→E-FORMAT-TYPE。
- **批 138（R209/B18-R11；GAP-25/GL-11j）**：位运算/哈希算法 4 O 级 9 形状×4 O 级——B1→4；B2→141；B3→11；B4→95；B5→96；B6→26；B7→102；B8→5；B9→50；`miscompile_probes` **155/155**（154→155）；探针 `b18r11/`；tests 2081；矩阵 129 行不变；记录：i64 &/|/^/<</>>、十六进制；is_pow2；XOR swap；string_pop char XOR 校验；滚动哈希；位域；trailing zeros；LCG。
- **批 137（R208/B18-R10；GAP-25/GL-11j）**：递归/记忆化（互递归/嵌套递归/&mut Vec memo）4 O 级 9 形状×4 O 级——M1→120；M2→55；M3→9；M4→15；M5→243；M6→55；M7→11；M8→13；M9→10；`miscompile_probes` **154/154**（153→154）；探针 `b18r10/`；tests 2080；矩阵 129 行不变；记录：直接/嵌套/互递归；&mut Vec memo 读写；&[i64] 递归；fact/fib/ack/digit/pow/stairs。
- **批 136（R207/B18-R9；GAP-25/GL-11j）**：关联函数/构造器/方法链/多个 impl 4 O 级 9 形状×4 O 级——N1→15；N2→27；N3→9；N4→97；N5→15；N6→6；N7→12；N8→7；N9→6；`miscompile_probes` **153/153**（152→153）；探针 `b18r9/`；tests 2079；矩阵 129 行不变；记录：关联函数/构造器 P::new；Result 构造器；值 self 方法链；互调/递归/收 Vec；同类型多个 impl 块可用；tuple 参构造。
- **批 135（R206/B18-R8；GAP-25/GL-11j）**：切片（数组/Vec/String/&str）+ &[T] 参数 4 O 级 9 形状×4 O 级——A1→50；A2→60；A3→31；A4→4；A5→50；A6→6；A7→4；A8→42；A9→42；`miscompile_probes` **152/152**（151→152）；探针 `b18r8/`；tests 2078；矩阵 129 行不变；记录：数组/Vec/String/&str 切片 [a..b]；&[i64] 参数+for-in；切片下标；vec_extend 切片源；str 切片 str_eq/str_find；for-in 未读→W-UNUSED-VARIABLE。
- **批 134（R205/B18-R7；GAP-25/GL-11j）**：trait 对象/动态分派 4 O 级 9 形状×4 O 级——D1→12；D2→20；D3→121；D4→121；D5→21；D6→151；D7→36；D8→25；D9→82；`miscompile_probes` **151/151**（150→151）；探针 `b18r7/`；tests 2077；矩阵 129 行不变；记录：trait+impl A/B；&dyn Op 强转/参数/struct 字段；**&mut dyn Counter 改 self 可用**；静态+dyn 混调；dyn 多方法/链式。
- **批 133（R204/B18-R6；GAP-25/GL-11j）**：闭包捕获/组合 4 O 级 9 形状×4 O 级——L1→13；L2→12；L3→6；L4→12；L5→6；L6→12；L7→33；L8→17；L9→17；`miscompile_probes` **150/150**（149→150）；探针 `b18r6/`；tests 2076；矩阵 129 行不变；记录：两参闭包；捕获局部/struct/Vec/顶层 fn；FnMut 闭包修改捕获；三层 compose/嵌套闭包捕获外层参数；闭包返回 tuple；只读捕获 Vec 可多次调用。
- **批 132（R203/B18-R5；GAP-25/GL-11j）**：Option/Result 组合 + `?` 链 4 O 级 9 形状×4 O 级——R1→71；R2→5；R3→14；R4→46；R5→53；R6→92；R7→4；R8→41；R9→19；`miscompile_probes` **149/149**（148→149）；探针 `b18r5/`；tests 2075；矩阵 129 行不变；记录：Option Some/None + match；Result Ok/Err + ?（链式/循环内/Err 提前返回）；Result<Option<i64>,i64> 两层 match；struct Option 字段；Vec<Option> for-in；直接嵌套 Ok(Some(5))→E-INFER-AMBIGUOUS。
- **批 131（R202/B18-R4；GAP-25/GL-11j）**：String 比较/替换/所有权/move/unsafe string_free 4 O 级 9 形状×4 O 级——S1→10；S2→10；S3→22；S4→7；S5→2；S6→33；S7→6；S8→55；S9→33；`miscompile_probes` **148/148**（147→148）；探针 `b18r4/`；tests 2074；矩阵 129 行不变；记录：string_eq_str/string_eq；string_replace 全量替换/未命中原串；str_trim→string_from；unsafe string_free（无 unsafe→E-UNSAFE-REQUIRED）；String move 与循环内 free 可用。
- **批 130（R201/B18-R3；GAP-25/GL-11j）**：HashMap values/容量/with_capacity/clear/reserve/shrink 4 O 级 9 形状×4 O 级——M1→60；M2→40；M3→35；M4→43；M5→50；M6→21；M7→99；M8→60；M9→12；`miscompile_probes` **147/147**（146→147）；探针 `b18r3/`；tests 2073；矩阵 129 行不变；记录：hashmap_values/keys；with_capacity/capacity；reserve/try_reserve(bool)；clear 保容量；shrink_to_fit；同键覆盖 len 不变。
- **批 129（R200/B18-R2；GAP-25/GL-11j）**：Vec 插入/删除/扩展/drain/clear/pop 4 O 级 9 形状×4 O 级——E1→93；E2→97；E3→33；E4→18；E5→50；E6→34；E7→55；E8→15；E9→50；`miscompile_probes` **146/146**（145→146）；探针 `b18r2/`；tests 2072；矩阵 129 行不变；记录：vec_insert(usize)/vec_remove(返回被删元素，须接住)/vec_extend(&[T])/vec_drain/vec_clear/vec_pop 可用；vec_remove 弃结果→E-UNUSED-RESULT；vec_extend 直传 Vec→E-TYPE-MISMATCH。
- **批 128（R199/B18-R1；GAP-25/GL-11j）**：Vec 排序 + 二分查找 + 查找/位置 + 排序后去重 4 O 级 9 形状×4 O 级——V1→15；V2→6；V3→30；V4→11；V5→111；V6→30；V7→115；V8→33；V9→34；`miscompile_probes` **145/145**（144→145）；探针 `b18r1/`；tests 2071；矩阵 129 行不变；记录：vec_sort/vec_binary_search(下标或 -1)/vec_position(首匹配或 -1)/vec_contains/vec_reverse 与 usize 下标可用。
- **批 127（R198/B17-R39；GAP-25/GL-11j）**：HashMap 算法 9 形状×4 O 级——H1→23；H2→21；H3→11；H4→3；H5→33；H6→20；H7→21；H8→42；H9→3；`miscompile_probes` 143→**144/144**；探针 `b17r39/`；tests 2070；矩阵 129 行不变；记录：keys/entries(Vec<(i64,i64)>)/remove→bool/get_or_insert 可用。
- **批 126（R197/B17-R38；GAP-25/GL-11j）**：if/else-if 链 + 短路布尔 9 形状×4 O 级——I1→3；I2→2；I3→3；I4→9；I5→6；I6→7；I7→2；I8→33；I9→55；`miscompile_probes` 142→**143/143**；探针 `b17r38/`；tests 2069；矩阵 129 行不变；记录：else-if 链（赋值+末尾 return）、短路守卫不求值越界下标、`!ok` 可用。
- **批 125（R196/B17-R37；GAP-25/GL-11j）**：整数 match 分派 9 形状×4 O 级——M1→30；M2→7；M3→53；M4→8；M5→2；M6→42；M7→11；M8→132；M9→3；`miscompile_probes` 141→**142/142**；探针 `b17r37/`；tests 2068；矩阵 129 行不变；记录：负字面量模式/取模分派/嵌套 match 可用；bool match 须 `_`；元组模式不支持。
- **批 124（R195/B17-R36；GAP-25/GL-11j）**：字符串数字解析 9 形状×4 O 级——N1→123；N2→42；N3→9；N4→15；N5→21；N6→46；N7→100；N8→250；N9→1；`miscompile_probes` 140→**141/141**；探针 `b17r36/`；tests 2067；矩阵 129 行不变；记录：`fn parse(s: &str) i64`、string_pop、char→i64、位权累加可用。
- **批 123（R194/B17-R34；GAP-25/GL-11j）**：char→i64/字符分类 9 形状×4 O 级——C1→7；C2→25；C3→7；C4→2；C5→65；C6→8；C7→95；C8→5；C9→3；`miscompile_probes` 138→**139/139**；探针 `b17r34/`；tests 2065；矩阵 129 行不变；记录：char as i64、char 比较、pop 循环字符分类可用；`i64 as char` 不支持。
- **批 122（R193/B17-R33；GAP-25/GL-11j）**：String 算法 9 形状×4 O 级——T1→1；T2→1；T3→3；T4→1；T5→1；T6→2；T7→1；T8→1；T9→14；`miscompile_probes` 137→**138/138**；探针 `b17r33/`；tests 2064；矩阵 129 行不变；记录：构建/reverse/回文/replace/insert·remove/truncate 可用；pop 返回值须使用。
- **批 121（R192/B17-R32；GAP-25/GL-11j）**：状态机 9 形状×4 O 级——S1→1；S2→2；S3→12；S4→1；S5→5；S6→12；S7→21；S8→3；S9→2；`miscompile_probes` 136→**137/137**；探针 `b17r32/`；tests 2063；矩阵 129 行不变；记录：enum 状态+转移函数（返回类型不写 `->`）、`if match`、struct 字段状态 tick 可用。
- **批 120（R191/B17-R31；GAP-25/GL-11j）**：数论/数字算法 9 形状×4 O 级——A1→15；A2→21；A3→5；A4→6；A5→1；A6→120；A7→55；A8→30；A9→8；`miscompile_probes` 135→**136/136**；探针 `b17r31/`；tests 2062；矩阵 129 行不变；记录：while `%`/`/`、试除 break、辗转相除、3n+1、累乘可用。
- **批 119（R190/B17-R30；GAP-25/GL-11j）**：enum 复杂载荷 9 形状×4 O 级——E1→3；E2→12；E3→14；E4→34；E5→5；E6→14；E7→56；E8→4；E9→25；`miscompile_probes` 134→**135/135**；探针 `b17r30/`；tests 2061；矩阵 129 行不变；记录：enum 载荷 String/Vec/struct/tuple、match 移出/返回 String 可用；Vec<Val> for-in、嵌套模式、臂块不支持。
- **批 118（R189/B17-R29；GAP-25/GL-11j）**：str 搜索/裁剪 9 形状×4 O 级——F1→6；F2→3；F3→1；F4→1；F5→1；F6→9；F8→14；F9→1；F10→5；`miscompile_probes` 133→**134/134**；探针 `b17r29/`；tests 2060；矩阵 129 行不变；记录：str_find/str_rfind/str_contains/str_starts_with/str_ends_with/str_trim/str_eq 可用；`str_len` 不存在。
- **批 117（R188/B17-R28；GAP-25/GL-11j）**：Vec/String 容量/保留/交换删除 9 形状×4 O 级——R1→6；R2→24；R3→22；R4→1；R5→1；R6→0；R7→1；R8→1；R9→1；`miscompile_probes` 132→**133/133**；探针 `b17r28/`；tests 2059；矩阵 129 行不变；记录：vec_retain 闭包须写 `-> bool`；swap_remove/truncate/with_capacity/reserve/try_reserve/clear/shrink_to_fit/string_reserve 可用。
- **批 116（R187/B17-R27；GAP-25/GL-11j）**：嵌套循环 + 二维数组 9 形状×4 O 级——N1→21；N2→22；N3→3；N4→130；N5→12；N6→3；N7→32；N8→6；N9→14；`miscompile_probes` 131→**132/132**；探针 `b17r27/`；tests 2058；矩阵 129 行不变；记录：双 Vec 嵌套/嵌套范围/`[[i64;2];2]` 矩阵乘/三重 while/内层 break/解构可用。
- **批 115（R186/B17-R26；GAP-25/GL-11j）**：容器组合 9 形状×4 O 级——X1→3；X10→8；X2→2；X3→5；X4→12；X8→34；X5→14；X6→9；X9→9；`miscompile_probes` 130→**131/131**；探针 `b17r26/`；tests 2057；矩阵 129 行不变；记录：Vec<Option<i64>>/Option<Vec>/Result<Vec>/struct 数组字段/数组元组/tuple 含 Vec 可用；Vec<Vec<i64>> 不支持。
- **批 114（R185/B17-R25；GAP-25/GL-11j）**：位运算 9 形状×4 O 级——B1→15；B2→11；B3→12；B4→32；B5→16；B6→21；B7→3；B8→1；B9→15；`miscompile_probes` 129→**130/130**；探针 `b17r25/`；tests 2056；矩阵 129 行不变；记录：`&`/`|`/`^`/`<<`/`>>`、十六进制字面量可用；`!i64` 报错；HashMap<String,i64> 不支持。
- **批 113（R184/B17-R24；GAP-25/GL-11j）**：`loop` + 函数指针 9 形状×4 O 级——L1→6；L2→9；L7→6；L9→15；L4→7；L5→7；L10→5；L12→8；L13→13；`miscompile_probes` 128→**129/129**；探针 `b17r24/`；tests 2055；矩阵 129 行不变；记录：loop break/continue、`fn(i64)->i64` 函数指针局部/参数/返回可用；for `..=`、match guard、`Box<List>` 等不支持。
- **批 112（R183/B17-R23；GAP-25/GL-11j）**：多参数/混合类型调用 9 形状×4 O 级——M1→36；M2→29；M3→24；M4→103；M5→7；M6→60；M7→48；M8→93；M9→5；`miscompile_probes` 127→**128/128**；探针 `b17r23/`；tests 2054；矩阵 129 行不变；记录：8/9 个 i64 参数、混合 6 参（struct+tuple+bool+char+f64+i64）、嵌套/循环内调用可用。
- **批 111（R182/B17-R22；GAP-25/GL-11j）**：struct 值语义/容器元素 9 形状×4 O 级——T1→19；T2→3；T3→9；T4→5；T5→12；T6→4；T7→7；T8→8；T9→6；`miscompile_probes` 126→**127/127**；探针 `b17r22/`；tests 2053；矩阵 129 行不变；记录：值拷贝/`Vec<Pt>` 字段读写/Option/Result/tuple 字段可用。
- **批 110（R181/B17-R21；GAP-25/GL-11j）**：元组解构 9 形状×4 O 级——D1→34；D2→21；D3→123；D4→56；D5→9；D6→123；D7→15；D8→7；D9→97；`miscompile_probes` 125→**126/126**；探针 `b17r21/`；tests 2052；矩阵 129 行不变；记录：嵌套模式需类型标注；块表达式/同域重名报错。
- **批 109（R180/B17-R20；GAP-25/GL-11j）**：f64 运算/循环/struct 方法 9 形状×4 O 级——F1→4；F2→3；F3→1；F4→10；F5→7；F6→13；F7→1；F8→4；F9→10；`miscompile_probes` 124→**125/125**；探针 `b17r20/`；tests 2051；矩阵 129 行不变；记录：f64 四则/比较/as 截断/while 累加/struct 字段方法可用。
- **批 108（R179/B17-R19；GAP-25/GL-11j）**：栈/队列/排序/双指针 9 形状×4 O 级——V1→15；V2→9；V3→14；V4→6；V5→99；V6→6；V7→41；V8→18；V9→15；`miscompile_probes` 123→**124/124**；探针 `b17r19/`；tests 2050；矩阵 129 行不变；记录：while 弹空/栈顶下标/冒泡/双指针/队列出队/vec_set 可用。
- **批 107（R178/B17-R18；GAP-25/GL-11j）**：bool 容器/字段/匹配 9 形状×4 O 级——B1→2；B2→1；B3→0；B4→1；B5→5；B6→7；B7→2；B8→1；B9→2；`miscompile_probes` 122→**123/123**；探针 `b17r18/`；tests 2049；矩阵 129 行不变；记录：Vec<bool>/Option<bool>/Result<bool,i64>/match bool/字段/`!b` 可用。
- **批 106（R177/B17-R17；GAP-25/GL-11j）**：const/static 9 形状×4 O 级——C1→10；C2→7；C3→6；C4→1；C5→15；S1→5；S4→12；S5→1；S6→6；`miscompile_probes` 121→**122/122**；探针 `b17r17/`；tests 2048；矩阵 129 行不变；记录：static 读须 `*X`（裸名是地址）；unsafe 块/if 表达式 E-PARSE-EXPR。
- **批 105（R176/B17-R16；GAP-25/GL-11j）**：`?` 操作符 9 形状×4 O 级——Q1→12；Q2→99；Q3→13；Q5→18；Q6→99；Q7→11；Q8→3；Q9→99；Q10→1；`miscompile_probes` 120→**121/121**；探针 `b17r16/`；tests 2047；矩阵 129 行不变；记录：`expr?` 在 Result 函数内、Err 提前返回、链式/循环/嵌套/String payload 可用。
- **批 104（R175/B17-R15；GAP-25/GL-11j）**：递归函数 9 形状×4 O 级——R1→120；R2→55；R3→55；R4→6；R5→128；R6→32；R7→1；R8→55；R9→33；`miscompile_probes` 119→**120/120**；探针 `b17r15/`；tests 2046；矩阵 129 行不变；记录：自递归/互递归/尾递归/循环内递归可用。
- **批 103（R174/B17-R14；GAP-25/GL-11j）**：enum payload/方法/容器 9 形状×4 O 级——E5→2；E6→10；E7→5；G4→4；G5→6；G6→4；G7→34；G8→10；G9→7；`miscompile_probes` 118→**119/119**；探针 `b17r14/`；tests 2045；矩阵 129 行不变；记录：enum 关联函数 E::tag() 不支持（E-VARIANT-UNKNOWN）；enum 方法/各 payload/容器可用。
- **批 102（R173/B17-R13；GAP-25/GL-11j）**：关联函数 `P::fn` + 方法链 9 形状×4 O 级——A1→5；A2→9；A3→22；A5→15；A6→82；A7→1；A8→6；A9→18；A10→5；`miscompile_probes` 117→**118/118**；探针 `b17r13/`；tests 2044；矩阵 129 行不变；记录：`P::zero()`/`P::new(x)` 后方法链/关联函数互调/Vec 参数/bool 返回可用。
- **批 101（R172/B17-R12；GAP-25/GL-11j）**：布尔/循环中止条件状态机 9 形状×4 O 级——L1→5；L2→5；L3→4；L4→1；L5→15；L6→20；L7→23；L8→6；L9→1；`miscompile_probes` 116→**117/117**；探针 `b17r12/`；tests 2043；矩阵 129 行不变；记录：while 条件 &&/||/!、bool 标志 let mut、break/continue、嵌套 break 可用。
- **批 100（R171/B17-R11；GAP-25/GL-11j）**：Vec 变更组合 9 形状×4 O 级——W1→103；W2→210；W3→12；W4→1；W5→21；W6→14；W7→12；W8→13；W9a→44；`miscompile_probes` 115→**116/116**；探针 `b17r11/`；tests 2042；矩阵 129 行不变；记录：binary_search/position 返回 i64（未找到 -1）；drain 返回 unit；extend 对 Vec<i64> 需 &b 切片。
- **批 99（R170/B17-R10；GAP-25/GL-11j）**：char 处理 9 形状×4 O 级——C1→1；C2→1；C3→10；C4→7；C5→1；C6→5；C7→3；C8→2；C9→1；`miscompile_probes` 114→**115/115**；探针 `b17r10/`；tests 2041；矩阵 129 行不变；记录：match on char、char 比较、pop/push_char、tuple/struct char 字段可用。
- **批 98（R169/B17-R9；GAP-25/GL-11j）**：struct 持 usize/bool/char/f64 字段+方法 9 形状×4 O 级——U2→1；U3→1；U4→30；U5→7；U6→5；U7→3；U8→6；U9→5；V3→20；`miscompile_probes` 113→**114/114**；探针 `b17r9/`；tests 2040；矩阵 129 行不变；**⚠ 缺陷候选（b17r9-defect/；待 Lead）：`v[s.n]`/`v[tt.0]` 裸字段作 Vec 下标 → clang invalid IR（索引 lowering 成 struct 值）；对照均正常**。
- **批 97（R168/B17-R8；GAP-25/GL-11j）**：嵌套 struct 字段+方法 9 形状×4 O 级——N1→7；N2→73；N3→9；N4→11；N5→9；N6→23；N7→2；N8→9；N9→15；`miscompile_probes` 112→**113/113**；探针 `b17r8/`；tests 2039；矩阵 129 行不变；记录：嵌套字段链/内层方法调用/tuple+array 字段可用。
- **批 96（R167/B17-R7；GAP-25/GL-11j）**：Box 包装组合 9 形状×4 O 级——X1→5；X2→7；X3→34；X4→2；X5b→26；X6b→5；X8→7；X9→2；X11→3；`miscompile_probes` 111→**112/112**；探针 `b17r7/`；tests 2038；矩阵 129 行不变；记录：*b 非可变位置（用 box_take）；match 元组模式 E-PARSE-TOKEN。
- **批 95（R166/B17-R6；GAP-25/GL-11j）**：Option/Result<String> 9 形状×4 O 级——P1→3；P2→2；P3→5；P4→7；P5→1；P7→3；P8→5；P9→5；P10→9；`miscompile_probes` 110→**111/111**；探针 `b17r6/`；tests 2037；矩阵 129 行不变；记录：&self 返回 Option<String> 字段 E-MOVE-OUT-OF-REF；match 臂 if E-PARSE-EXPR。
- **批 94（R165/B17-R5；GAP-25/GL-11j）**：struct 持 HashMap 字段+方法 9 形状×4 O 级——H1→20；H2→3；H3→1；H4→17；H5→99；H6→45；H7→21；H8→17；H9→0；`miscompile_probes` 109→**110/110**；探针 `b17r5/`；tests 2036；矩阵 129 行不变；记录：hashmap_get 缺键=panic（有定义失败；panic_handler loop → TIMEOUT 观测）；hashmap_get→i64；hashmap_remove→bool。
- **批 93（R164/B17-R4；GAP-25/GL-11j）**：struct 持 String 字段+方法 9 形状×4 O 级——W1→3；W2→4；W3→1；W4→1；W5→4；W6→2；W7→12；W8→4；W9→1；`miscompile_probes` 108→**109/109**；探针 `b17r4/`；tests 2035；矩阵 129 行不变；记录：方法参数 `t:&str` 可用；`self.add_char(c)` 互调。
- **批 92（R163/B17-R3；GAP-25/GL-11j）**：struct 持 Vec 字段+方法 9 形状×4 O 级——B1→6；B2→2；B3→17；B4→1；B5→10；B6→1；B8→10；B9→18；B10→5；`miscompile_probes` 107→**108/108**；探针 `b17r3/`；tests 2034；矩阵 129 行不变；记录：vec_pop 返回元素类型 T；vec_truncate u64。
- **批 91（R162/B17-R2；GAP-25/GL-11j）**：struct 方法组合 9 形状×4 O 级——M1→3；M2→16；M3→5；M4→1；M5→36；M6→5；M7→18；M8→10；M9→14；`miscompile_probes` 106→**107/107**；探针 `b17r2/`；tests 2033；矩阵 129 行不变；记录：方法内调 self 方法可用；多实例独立。
- **批 90（R161/B17-R1；GAP-25/GL-11j）**：String 循环构建+变更 9 形状×4 O 级——S1→8；S2→5；S3b→1；S4b→1；S5b→2；S6b→3；S7b→5；S8b→12；S9b→1；`miscompile_probes` 105→**106/106**；探针 `b17r1/`；tests 2032；矩阵 129 行不变；首次运行瞬态 lld-link permission denied 重跑全过。
- **批 89（R160/B16-R6；GAP-25/GL-11j）**：容器嵌套组合 9 形状×4 O 级——V1→10；V2→20；V3→10；V4→25；V7→1；W2→23；W3→10；W4→105；W5→15；`miscompile_probes` 104→**105/105**；探针 `b16r6/`；tests 2031；矩阵 129 行不变；记录：`Vec<Vec<i64>>`/`Vec<(String,i64)>`/`Vec<Box<i64>>` E-UNSUPPORTED；层层 Option/Result E-INFER-AMBIGUOUS。
- **批 88（R159/B16-R5；GAP-25/GL-11j）**：有符号除法/取余/负数 9 形状×4 O 级——D1→7；D2→9；D3→7；D4→3；D5→5；D6→7；D7→15；D8→1；D9→8；`miscompile_probes` 103→**104/104**；探针 `b16r5/`；tests 2030；矩阵 129 行不变；记录：除法向零截断；`%` 随被除数符号。
- **批 87（R158/B16-R4；GAP-25/GL-11j）**：早返回/嵌套循环控制 9 形状×4 O 级——E1→4；E2→50；E3→12；E4→8；E5b→8；E7→6；E8→9；E10→9；E11→12；`miscompile_probes` 102→**103/103**；探针 `b16r4/`；tests 2029；矩阵 129 行不变；首次运行瞬态 lld-link permission denied 重跑全过。
- **批 86（R157/B16-R3；GAP-25/GL-11j）**：比较/布尔 9 形状×4 O 级——C1→1；C2→1；C3→1；C4→1；C5→1；C6→1；C7→1；C8→3；C9→1；`miscompile_probes` 101→**102/102**；探针 `b16r3/`；tests 2028；矩阵 129 行不变。
- **批 85（R156/B16-R2；GAP-25/GL-11j）**：tuple 数组/解构/交换 9 形状×4 O 级——T1→34；T2→7；T3→66；T4→21；T5→65；T6→23；T7→56；T8→89；T9→98；`miscompile_probes` 100→**101/101**；探针 `b16r2/`；tests 2027；矩阵 129 行不变。
- **批 84（R155/B16-R1；GAP-25/GL-11j）**：嵌套数组 2D/3D 9 形状×4 O 级——M1→3；M2→5；M3→50；M4→21；M5→14；M6→15；M7→7；M8→6；M9→2；`miscompile_probes` 99→**100/100**；探针 `b16r1/`；tests 2026；矩阵 129 行不变；记录：递归 enum+Box → E-UNSUPPORTED。
- **批 83（R154/B15-R38；GAP-25/GL-11j）**：`str_*` 谓词 + String/Vec 容量 9 形状×4 O 级——T1→1；T2→1；T3→1；T4→1；T5→1；T6→1；T7c→4；T8b→5；T9c→1；`miscompile_probes` 98→**99/99**；探针 `b15r38/`；tests 2025；矩阵 129 行不变。
- **批 82（R153/B15-R37；GAP-25/GL-11j）**：`usize` 9 形状×4 O 级——U1→40；U2→7；U3→15；U4→4；U5→20；U6→10；U7→1；U8→14；U9→16；`miscompile_probes` 97→**98/98**；探针 `b15r37/`；tests 2024；矩阵 129 行不变。
- **批 81（R152/B15-R35；GAP-25/GL-11j）**：循环+match 9 形状×4 O 级——L1→10；L2→18；L3→22；L4→4；L5→6；L6→30；L7→3；L8→22；L9→13；`miscompile_probes` 96→**97/97**；探针 `b15r35/`；tests 2023；矩阵 129 行不变。
- **批 80（R151/B15-R34；GAP-25/GL-11j）**：作用域与遮蔽 9 形状×4 O 级——S4b→22；S5→12；S6→10；S7→12；S10→30；S11→18；S12→11；S14→18；S15→15；`miscompile_probes` 95→**96/96**；探针 `b15r34/`；tests 2022；矩阵 129 行不变；首次运行瞬态 lld-link permission denied 重跑全过。
- **批 79（R150/B15-R33；GAP-25/GL-11j）**：定宽整数 9 形状×4 O 级——I1→8；I2→42；I3→200；I4→123；I5→31；I6→32；I7→42；I8→30；I9→42；`miscompile_probes` 94→**95/95**；探针 `b15r33/`；tests 2021；矩阵 129 行不变。
- **批 78（R149/B15-R32；GAP-25/GL-11j）**：`f64` 浮点 9 形状×4 O 级——F1→4；F2→6；F3→3；F4→1；F5→6；F6→4；F7→3；F8→6；F9→7；`miscompile_probes` 93→**94/94**；探针 `b15r32/`；tests 2020；矩阵 129 行不变。
- **批 77（R148/B15-R31；GAP-25/GL-11j）**：按位/移位/一元负号 9 形状×4 O 级——B1→2；B2→7；B3→5；B4→16；B5→8；B6→5；B7b→14；B8→14；B9→20；`miscompile_probes` 92→**93/93**；探针 `b15r31/`；tests 2019；矩阵 129 行不变。
- **批 76（R147/B15-R30；GAP-25/GL-11j）**：match 进阶 9 形状×4 O 级——Q1→21；Q3→34；Q4→12；Q5→44；Q6→21；Q7→7；Q2b→10；Q9→11；Q11→12；`miscompile_probes` 91→**92/92**；探针 `b15r30/`；tests 2018；矩阵 129 行不变；记录：bool match 需 `_`；String 不能作 match 对象。
- **批 75（R146/B15-R29；GAP-25/GL-11j）**：普通函数递归 9 形状×4 O 级——R1→120；R2→55；R3→6；R4→55；R5→243；R6→9；R7→15；R8→10；R9→10；`miscompile_probes` 90→**91/91**；探针 `b15r29/`；tests 2017；矩阵 129 行不变。
- **批 74（R145/B15-R28；GAP-25/GL-11j）**：String 所有权/容器 9 形状×4 O 级——S4→22；S5→13；S6→14；S7→7；S8→5；S9→16；S10→31；S11→13；S14→7；`miscompile_probes` 89→**90/90**；探针 `b15r28/`；tests 2016；矩阵 129 行不变；记录：Vec<String> for/vec_get 不支持。
- **批 73（R144/B15-R27；GAP-25/GL-11j）**：`&mut self` 方法 9 形状×4 O 级——M1→2；M2→22；M3→3；M4→10；M5→31；M6→25；M7→3；M8→56；M10→5；`miscompile_probes` 88→**89/89**；探针 `b15r27/`；tests 2015；矩阵 129 行不变；记录：match 分支体不能是块/return。
- **批 72（R143/B15-R26；GAP-25/GL-11j）**：Option/Result 容器/字段 9 形状×4 O 级——P1→7；P2→13；P3→15；P4→8；P5→3；P6→16；P7→11；P8→17；P9→14；`miscompile_probes` 87→**88/88**；探针 `b15r26/`；tests 2014；矩阵 129 行不变。
- **批 71（R142/B15-R25；GAP-25/GL-11j）**：结构体数组算法 9 形状×4 O 级——H1→40；H2→9；H3→41；H4→104；H5→60；H6→50；H7→4；H10→21；H11b→201；`miscompile_probes` 86→**87/87**；探针 `b15r25/`；tests 2013；矩阵 129 行不变。
- **批 70（R141/B15-R24；GAP-25/GL-11j）**：闭包复合类型 + else-if 9 形状×4 O 级——G2→10；G3→56；G4→18；G7→31；G8→1；G5b→34；G9→89；G10→7；G11→30；`miscompile_probes` 85→**86/86**；探针 `b15r24/`；tests 2012；矩阵 129 行不变。
- **批 69（R140/B15-R23；GAP-25/GL-11j）**：enum trait impl/`&dyn`/owned 载荷 9 形状×4 O 级——X1a→3；X1b→2；X2c→4；X2d→3；X3a→104；X3c→203；X3d→15；X3e→112；X3f→34；`miscompile_probes` 84→**85/85**；探针 `b15r23/`；tests 2011；矩阵 129 行不变。
- **批 68（R139/B15-R21；GAP-25/GL-11j）**：`const fn` + `static` 初始化 9 形状×4 O 级——K1→5；K5→39；K15→25；K0→7；K2e→30；K3e→49；K4e→16；K13→6；K6f→42；`miscompile_probes` 83→**84/84**；探针 `b15r21/`；tests 2010；矩阵 129 行不变。
- **批 67（R138/B15-R20；GAP-25/GL-11j）**：String 操作 9 形状×4 O 级——W1→3；W2→4；W3→7；W4→16；W5→2；W6→13；W7→13；W8→12；W9→3；`miscompile_probes` 82→**83/83**；探针 `b15r20/`；tests 2009；矩阵 129 行不变。
- **批 66（R137/B15-R19；GAP-25/GL-11j）**：控制流组合 9 形状×4 O 级——C1→25；C2→10；C3→13；C4→15；C5→6；C6→5；C8→18；C9→8；C10→21；`miscompile_probes` 81→**82/82**；探针 `b15r19/`；tests 2008；矩阵 129 行不变；C9 首次 -O2 rc=1 系瞬态（复跑全 8；非错编译）。
- **批 65（R136/B15-R18；GAP-25/GL-11j）**：嵌套元组/结构体 9 形状×4 O 级——T1→6；T2→5；T3→9；T4→18；T5→123；T6→21；T7→10；T8→10；T9→15；`miscompile_probes` 80→**81/81**；探针 `b15r18/`；tests 2007；矩阵 129 行不变；**首次运行瞬态 lld-link permission denied 重跑全过（非错编译；与 R2 -Os 一次异常的瞬态类同）**。
- **批 64（R135/B15-R17；GAP-25/GL-11j）**：enum 上的 impl 方法 9 形状×4 O 级——E1→2；E2→31；E3→25；E4→21；E5→6；E6→34；E7→4；E8→20；E9→7；`miscompile_probes` 79→**80/80**；探针 `b15r17/`；tests 2006；矩阵 129 行不变。
- **批 63（R134/B15-R16；GAP-25/GL-11j）**：引用参数与可变借用 9 形状×4 O 级——R1→7；R2→17；R3→12；R4→18；R5→10；R7→21；R9→13；R10→6；R11→4；`miscompile_probes` 78→**79/79**；探针 `b15r16/`；tests 2005；矩阵 129 行不变。
- **批 62（R133/B15-R15；GAP-25/GL-11j）**：数组算法 9 形状×4 O 级——S1→23；S2→123；S3→12；S4→41；S5→92；S6→32；S7→11；S8→21；S10→7；`miscompile_probes` 77→**78/78**；探针 `b15r15/`；tests 2004；矩阵 129 行不变。
- **批 61（R132/B15-R14；GAP-25/GL-11j）**：复合赋值 9 形状×4 O 级——A2→70；A3→42；A4→20；A5→2；A8→12；A9→10；A11→13；A12（guard `*g +=/*=`）→10；A14→104；`miscompile_probes` 76→**77/77**；探针 `b15r14/`；tests 2003；矩阵 129 行不变。
- **批 60（R131/B15-R13；GAP-25/GL-11j）**：HashMap 算法组合 9 形状×4 O 级——H1→14；H2→15；H3→55；H4→17；H5→17；H6→153；H7→63；H8→38；H9→55；`miscompile_probes` 75→**76/76**；探针 `b15r13/`；tests 2002；矩阵 129 行不变。
- **批 59（R130/B15-R12；GAP-25/GL-11j）**：方法组合 9 形状×4 O 级——M1→7；M2→15；M3→42；M4→14；M5→24；M6→103；M7→17；M8→6；M11→92；`miscompile_probes` 74→**75/75**；探针 `b15r12/`；tests 2001；矩阵 129 行不变。
- **批 58（R129/B15-R11；GAP-25/GL-11j）**：闭包进阶 9 形状×4 O 级——C1→12；C2→9；C3→8；C4→3；C5→14；C6→3；C7→5；C8→15；C10→12；`miscompile_probes` 73→**74/74**；探针 `b15r11/`；tests 2000；矩阵 129 行不变。
- **批 57（R128/B15-R9；GAP-25/GL-11j）**：trait 进阶 9 形状×4 O 级——D5→30；D6→30；D7→23；D8→123；D9→23；D10→15；D12→6；D13→10；D14→32；`miscompile_probes` 72→**73/73**；探针 `b15r9/`；tests 1999；矩阵 129 行不变。
- **批 56（R127/B15-R5；GAP-25/GL-11j）**：trait 对象多实现/字段/传递 8 形状×4 O 级——T1→12；T2→12；T3→15；T4→17；T5→12；T6→14；T7→16；T8→17；`miscompile_probes` 71→**72/72**；探针 `b15r5/`；tests 1996；矩阵 129 行不变。
- **批 55（R126/B15-R4；GAP-25/GL-11j）**：Box 组合 8 形状×4 O 级——H1→3；H2→4；H3→5；H4→7；H6→5；H8→4；H9→5；H10→5；`miscompile_probes` 70→**71/71**；探针 `b15r4/`；tests 1995；矩阵 129 行不变。
- **批 54（R125/B15-R3；GAP-25/GL-11j）**：Result 路径与嵌套组合 9 形状×4 O 级——R1→3；R2→9；R3→5；R4→100；R5→7；R6→6；R7→8；R8→5；R9→6；`miscompile_probes` 69→**70/70**；探针 `b15r3/`；tests 1994；矩阵 129 行不变。
- **批 53（R124/B15-R2；GAP-25/GL-11j）**：嵌套容器 9 形状×4 O 级——N2→7；N3→14；N4→5；N5→14；N8→14；N9→5；N11→7；N12→7；N13→7；`miscompile_probes` 68→**69/69**；探针 `b15r2/`；tests 1993；矩阵 129 行不变。
- **批 52（R123/B14-R39；GAP-25/GL-11j）**：enum/Option/Result + match 10 形状×4 O 级——E1→7；E2→9；E3→3；E4→4；E5→7；E6→20；E7→4；E8→30；E9→7；E10→5；`miscompile_probes` 67→**68/68**；探针 `b14r39/`；tests 1992；矩阵 129 行不变。
- **批 51（R122/B14-R38；GAP-25/GL-11j）**：整数宽度与符号语义 9 形状×4 O 级——W1→60；W2→225；W3→100；W4→44；W5→100；W6→123；W7→8；W8→6；W9→210；`miscompile_probes` 66→**67/67**；探针 `b14r38/`；tests 1991；矩阵 129 行不变。
- **批 50（R121/B14-R36；GAP-25/GL-11j）**：impl 方法/trait 静态与 dyn 分派 8 形状×4 O 级——M1→7；M2→8；M3→15；M4→9；M5→8；M6→9；M7→12；M8→5；`miscompile_probes` 65→**66/66**；探针 `b14r36/`；tests 1990；矩阵 129 行不变。
- **批 49（R120/B14-R35；GAP-25/GL-11j）**：位运算与移位 9 形状×4 O 级——B1→252；B2→35；B3→35；B4→16；B5→16；B6→7；B7→68；B8→255；B9→53；`miscompile_probes` 64→**65/65**；探针 `b14r35/`；tests 1989；矩阵 129 行不变。
- **批 48（R119/B14-R21；GAP-25/GL-11j）**：数组 `[T;N]` 7 形状×4 O 级——A1→12；A2→12；A3→10；A4→5；A5→5；A6→14；A7→60；`miscompile_probes` 63→**64/64**；探针 `b14r21/`；tests 1980；矩阵 129 行不变；CI B14-R15/R16 success。
- **批 47（R118/B14-R13；GAP-25/GL-11j）**：Box<T> 7 形状×4 O 级——B1→7；B2→12；B3→7；B4→9；B5→5；B6→26；B7→3；`miscompile_probes` 62→**63/63**；探针 `b14r13/`；tests 1973；矩阵 129 行不变；CI B14-R9 `6744b442` 4/4 success。
- **批 46（R117/B14-R12；GAP-25/GL-11j）**：数值转换 7 形状×4 O 级——C1→7；C2→3；C3→8；C4→5；C5→4；C6→10；C9→44；`miscompile_probes` 61→**62/62**；探针 `b14r12/`；tests 1972；矩阵 129 行不变。
- **批 45（R116/B14-R8；GAP-25/GL-11j）**：原子内建 7 形状×4 O 级——A1→42；A2→25；A3→16；A4→10；A5→13；A6→77；A7→4；`miscompile_probes` 60→**61/61**；探针 `b14r8/`；tests 1968；矩阵 129 行不变；GL-04c M1 基线；CI B14-R3 `0388b557` 4/4 success。
- **批 44（R115/B14-R4；GAP-25/GL-11j）**：HashMap 收尾/边界 7 形状×4 O 级——P1→160；P2→250；P3→59；P4→10（enum 载荷 HashMap）；P6→135；P7→120；P8→44；`miscompile_probes` 59→**60/60**；探针 `b14r4/`；tests 1967；矩阵 129 行不变；CI：B14-R1 `ac5ed915` 4/4 success att1。
- **批 43（R114/B14-R3；GAP-25/GL-11j）**：HashMap 综合/边界 7 形状×4 O 级——N1→44；N2→4；N3→90；N4→31；N5→7；N6→44；N7→200；`miscompile_probes` 58→**59/59**；探针 `b14r3/`；tests 1966；矩阵 129 行不变；记录：with_capacity(10)→capacity>=10；clear 保留容量；remove 全部后可复插；entries==len。
- **批 42（R113/B14-R2；GAP-25/GL-11j）**：HashMap 进阶 7 形状×4 O 级——K1→66；K2→75；K3→70；K4→200；K5→110；K6→30；K7→62；`miscompile_probes` 57→**58/58**；探针 `b14r2/`；tests 1965；矩阵 129 行不变；记录：`Holder { m: ... }` E-PARSE-EXPR（位置式可）。
- **批 41（R112/B14-R1；GAP-25/GL-11j）**：HashMap<i64,i64> 基础操作 6 形状×4 O 级——M1→130；M2→31；M3→30；M4→200；M5→60；M6→170；`miscompile_probes` 56→**57/57**；探针 `b14r1/`；tests 1964；矩阵 129 行不变；B14 首轮（连续制 D413）；全量门未跑（锁 busy）。
- **批 40（R111/B13-R36；GAP-25/GL-11j）**：综合程序 6 形状×4 O 级——Z1→45；Z2→44；Z3→5；Z4→28；Z5→14；Z6→108；`miscompile_probes` 55→**56/56**；探针 `b13r31/`；tests 1963；矩阵 129 行不变。
- **CI 进展（R111）**：B13-R31 `de021a99`、R32 `ddf89416`、R33 `0ecdd89d`、R34 `1ab156fb`、R35 `62b64c5a` in_progress（公开仓队列延迟；R30 `39e05846` 4/4）。
- **批 39（R110/B13-R35；GAP-25/GL-11j）**：搜索/String 链 6 形状×4 O 级——Q1→2；Q2→2；Q3→6；Q4→4；Q5→4；Q6→2；`miscompile_probes` 54→**55/55**；探针 `b13r30/`；tests 1962；矩阵 129 行不变。
- **CI 进展（R110）**：B13-R30 `39e05846` 4/4 success；B13-R31 `de021a99`、R32 `ddf89416`、R33 `0ecdd89d`、R34 `1ab156fb` in_progress。
- **批 38（R109/B13-R34；GAP-25/GL-11j）**：Vec 变更循环 6 形状×4 O 级——P1→30；P2→65；P3→10；P4→210；P5→15；P6→21；`miscompile_probes` 53→**54/54**；探针 `b13r29/`；tests 1961；矩阵 129 行不变。
- **CI 进展（R109）**：B13-R30 `39e05846`、R31 `de021a99`、R32 `ddf89416`、R33 `0ecdd89d` in_progress（公开仓队列延迟；R29 `90ec61fb` 4/4）。
- **批 37（R108/B13-R33；GAP-25/GL-11j）**：控制流 6 形状×4 O 级——E1→1；E2→65；E3→16；E4→8；E5→12；E6→1；`miscompile_probes` 52→**53/53**；探针 `b13r28/`；tests 1960；矩阵 129 行不变。记录：if/else-if/else 全 return 仍 E-MISSING-RETURN（需尾部 return）；range 循环变量 i32。
- **CI 进展（R108）**：B13-R29 `90ec61fb` 4/4 success；B13-R30 `39e05846`、R31 `de021a99`、R32 `ddf89416` in_progress；Lead `1a2504f2` 4/4 success（确认）。
- **批 36（R107/B13-R32；GAP-25/GL-11j）**：`let` 元组解构 6 形状×4 O 级——D1→56；D2→34；D3→123；D4→12；D5→7；D6→13；`miscompile_probes` 51→**52/52**；探针 `b13r27/`；tests 1959；矩阵 129 行不变。**记录（v1 语法边界；E-PARSE-*；不写成已支持）**：match 不支持元组/结构体模式；match 块 arm 语句位 E-PARSE-EXPR；结构体解构 let E-PARSE-EXPR；match 字符串字面量模式 E-PARSE-TOKEN。
- **CI 进展（R107）**：B13-R27 `cfd1cb62` in_progress（Windows job started 15:32Z；另 3 job success）；R28 `8ccec292`、R29 `90ec61fb`、R30 `39e05846`、R31 `de021a99` in_progress。
- **批 35（R106/B13-R31；GAP-25/GL-11j）**：match/enum/format 6 形状×4 O 级——Z1→28；Z2→10；Z3→165；Z4→1；Z5→10；Z6→1；`miscompile_probes` 50→**51/51**；探针 `b13r26/`；tests 1958；矩阵 129 行不变；记录：`print` 须 `@` 字面量；`@{String}` E-FORMAT-TYPE；`@{1.5}` 字面量浮点 E-FORMAT-TYPE 但变量可。
- **CI 进展（R106）**：B13-R26 `611a4daf` 4/4 success；B13-R27 `cfd1cb62`、R28 `8ccec292`、R29 `90ec61fb`、R30 `39e05846` in_progress。
- **批 34（R105/B13-R30；GAP-25/GL-11j）**：切片/Vec<struct>/enum 载荷 6 形状×4 O 级——Y1→4；Y2→56；Y3→34；Y4→10；Y5→3；Y6→91；`miscompile_probes` 49→**50/50**；探针 `b13r25/`；tests 1957；矩阵 129 行不变。
- **CI 进展（R105）**：B13-R25 `a5b76d5a` 4/4 success；B13-R26 `611a4daf`、R27 `cfd1cb62`、R28 `8ccec292`、R29 `90ec61fb` in_progress。**更正（R105）**：R29 报告误写 Lead `1a2504f2` 4/4 success——实为 in_progress；`193cbc77` 4/4 success 无误；`a6bc38b7` 本地 HEAD。
- **批 33（R104/B13-R29；GAP-25/GL-11j）**：Vec<&str>/tuple/extend 6 形状×4 O 级——X1→1；X2→1；X3→111；X4→34；X5→5；X6→2；`miscompile_probes` 48→**49/49**；探针 `b13r24/`；tests 1956；矩阵 129 行不变；记录：`Vec<&str>` 可（Copy 元素）、`Vec<String>` → E-UNSUPPORTED 对照。
- **CI 进展（R104）**：B13-R23 `10251c33` 4/4 success；B13-R24 `3eaf3014`、R25 `a5b76d5a`、R26 `611a4daf`、R27 `cfd1cb62`、R28 `8ccec292` in_progress。
- **批 32（R103/B13-R28；GAP-25/GL-11j）**：循环/数组 6 形状×4 O 级——W1→4；W2→10；W3→35；W4→10；W5→225；W6→6；`miscompile_probes` 47→**48/48**；探针 `b13r23/`；tests 1955；矩阵 129 行不变；记录：`Vec<String>` 的 `vec_get`/`for x in v` → E-UNSUPPORTED（v1 边界；`vec_truncate` 可；不写成已支持）。
- **批 31（R102/B13-R27；GAP-25/GL-11j）**：闭包/for-struct 6 形状×4 O 级——U1→5；U2→4；U3→6；U4→43；U5→10；U6→25；`miscompile_probes` 46→**47/47**；探针 `b13r22/`；tests 1954；矩阵 129 行不变。
- **CI 进展（R102）**：B13-R22 `0b259a27` 4/4 success；B13-R23 `10251c33`、R24 `3eaf3014`、R25 `a5b76d5a`、R26 `611a4daf` in_progress。
- **批 30（R101/B13-R26；GAP-25/GL-11j）**：结构体/字段变更 6 形状×4 O 级——T1→60；T2→11；T3→60；T4→95；T5→27；T6→65；`miscompile_probes` 45→**46/46**；探针 `b13r21/`；tests 1953；矩阵 129 行不变。
- **批 29（R100/B13-R25；GAP-25/GL-11j）**：函数/递归 6 形状×4 O 级——S1 fact→120；S2 fib→55；S3 互递归→1；S4 早返回 clamp→20；S5 元组返回→34；S6 结构体返回→63；`miscompile_probes` 44→**45/45**；探针 `b13r20/`；tests 1952；矩阵 129 行不变。
- **批 28（R99/B13-R24；GAP-25/GL-11j）**：String 变换 6 形状×4 O 级——R1→5；R2→6；R3→5；R4→2；R5→1；R6→3；`miscompile_probes` 43→**44/44**；探针 `b13r19/`；tests 1951；矩阵 129 行不变；记录：`string_reverse` 需 `&str`、`string_replace` 接受 `&String`/`&str`。
- **批 27（R98/B13-R23；GAP-25/GL-11j）**：Vec 算法 6 形状×4 O 级——Q1 vec_sort→14；Q2 vec_contains→1；Q3 vec_reverse→123；Q4 vec_position→stdout `1`；Q5 vec_binary_search→stdout `2`；Q6 contains 分支→5；`miscompile_probes` 42→**43/43**；探针 `b13r18/`；tests 1950；矩阵 129 行不变。
- **CI/verify（R98）**：B13-R18 `174e8985` 4/4 success；R19/R21/R22 in_progress；Lead task-159 verify B13 R9–R20（28/28 代表探针；R9 二进制 aadcc605）`26b895d8`；D400/task-156 验收 `e89c100a`（A59 probe R24→R25 确认；A67 6/6；A68 7/7）。
- **批 26（R97/B13-R22；GAP-25/GL-11j）**：`&str` 比较/切片/format 6 形状×4 O 级——P1→5；P2 stdout `ell`；P3→1；P4→4；P5→2；P6→1；`miscompile_probes` 41→**42/42**；探针 `b13r17/`；tests 1949；矩阵 129 行不变；记录：`string_len` 需 String。
- **批 25（R96/B13-R21；GAP-25/GL-11j）**：数值运算 6 形状×4 O 级——N1→140；N2→34；N3→29；N4→70；N5→3；N6→1；`miscompile_probes` 40→**41/41**；探针 `b13r16/`；tests 1948；矩阵 129 行不变。
- **半程审计（R95/B13-R20；docs-only；自审非 verify）**：`b13-midpoint-audit-r1-r19-2026-12-27.md`——B13 19/40 完成；tests 1947、miscompile 40/40、矩阵 129 行；CI 产品轮 10 轮 4/4、R14–R19 in_progress、R9 att1=P-18 偶发（att2 4/4）、docs-only 3 轮 skip；**B13 0 clean**（全量门未跑）；不称 clean。
- **批 24（R94/B13-R19；GAP-25/GL-11j）**：for/数组/闭包捕获/嵌套循环/元组-结构体下标 6 形状×4 O 级——J1→10；J2→12；J3→204；J4→30；J5→3；J6→254；`miscompile_probes` 39→**40/40**；探针 `b13r15/`；tests 1947；矩阵 129 行不变；记录：for-range 变量为 i32、exit code=返回值低 8 位。
- **批 23（R93/B13-R18；GAP-25/GL-11j）**：print/format 插值 4 形状×4 O 级——I1 stdout `42 true hi`；I2 format len→10；I3 stdout `-5 5`；I4 format len→8；`miscompile_probes` 38→**39/39**；探针 `b13r14/`；tests 1946；矩阵 129 行不变；记录：`@{String}` E-FORMAT-TYPE、`let s: str` E-TYPE-MISMATCH。
- **CI 进展（R93）**：**B13-R9 `5cb876a2` att2 success**（att1 failure=P-18 偶发 manc u64 确认；att1 保留）；**B13-R13 `7c38edae` 4/4 success**；B13-R12/R10 4/4；R14–R17 in_progress。
- **批 22（R92/B13-R17；GAP-25/GL-11j）**：Vec/String 变更操作 6 形状×4 O 级——H1 push/get/set/len→50；H2 insert/remove→33；H3 truncate/pop→12；H4 string_push_str→5；H5 string_insert/truncate→3；H6 string_pop/remove→2；`miscompile_probes` 37→**38/38**；探针 `b13r13/`；tests 1945；矩阵 129 行不变。
- **批 21（R91/B13-R16；GAP-25/GL-11j）**：`match` 表达式（值位置）6 形状×4 O 级——G3 String→24；G7 调用实参→2；G8 元组→34；G9 结构体→56；G10 臂 fn 调用→4；G11 嵌套 match→2；`miscompile_probes` 36→**37/37**；探针 `b13r12/`；tests 1944；矩阵 129 行不变；记录：`if` 非表达式、match 臂块 `{…}` 非表达式（E-PARSE-EXPR）。
- **批 20（R90/B13-R15；GAP-25/GL-11j）**：owned enum match/drop 4 O 级——E1（精简 12 项正向）→**0**；E2 `match Msg::Text("xy")` len→**2**；E3 `match Msg::Num(5)`→**5**；E4 `match h.m`→**1**；`miscompile_probes` 35→**36/36**；探针 `b13r11/`；tests 1943；矩阵 129 行不变。
- **CI 发现（R90；B13-R9）**：`5cb876a2` att1 **failure（仅 linux-full；`manc` audit `u64_values_are_compared_as_unsigned`；已知 P-18 偶发族；非 R9 改动面）**；免费 rerun failed job 一次 → att2 queued；att1 保留；不称 clean。
- **批 19（R89/B13-R14；GAP-25/GL-11j）**：drop-flag 混合路径 7 形状×4 O 级运行值 0——F1 `if c { drop(s) } else { s="bb" }`；F2 未初始化声明 then 初始化+drop/else 初始化；F3 仅条件 drop；F4 条件整根 move；F5 循环 drop+重赋值；F6 `for` 覆盖旧值；F7 `while` 覆盖旧值；`miscompile_probes` 34→**35/35**；探针 `b13r10/`；tests 1942；矩阵 129 行不变。
- **批 18（R88/B13-R13；GAP-25/GL-11j）**：`mem_replace/mem_swap` 经 Box 解引用/Box 字段↔局部 4 O 级——S1 `mem_swap(&mut *b, &mut *c)`→**9**；S2 `mem_swap(&mut *b, &mut q)`→**9**；S3 `mem_replace(&mut p.b.s, "zz")`→**6**；S4 `mem_swap(&mut p.b.s, &mut s)`→**8**；`miscompile_probes` 33→**34/34**；探针 `b13r9/`；tests 1941；矩阵 129 行不变。
- **DAP 测试加固（R85/B13-R10；task-153；非 P0；不称 clean）**：`crates/lanc/tests/dap.rs` 三个 `dap_disconnect_keep_debuggee_*_runs_free`（318/319/320）去掉 `sleep(2400ms)`+`sleep(1000ms)` 与 `proc_cpu().expect`；改为 `proc_cpu_detail`（Err 分因：powershell 启动/非零退出+stderr/进程不存在/解析失败）+ `wait_proc_cpu_alive(2400ms, 20s)` + `wait_proc_cpu_growth(base, 0.2s, 10s)` 轮询（超时 Err 带名字/最后原因/采样历史）；语义断言不变；3 测试本机实跑 PASS（5.93s/6.73s/5.84s）；`cargo test -p lanc --test dap --no-run` 通过；clippy 0；tests 1939 不变；矩阵 129 行不变。**非 P0；不称 clean；原 241cd7dd att1 failure 保留。**
- **记录对齐（R82/B13-R7；task-151 部分）**：`evidence-counts.json` `commit`=`fa01b611…`、`generated_at` 22:21:16（totals 1941/6/1935/1937；声明 31 处核对 OK）；A61–A65 evidence 补「D391 接受（非新 IR/P0 FP 收窄）；verify 待 task-149（in_progress）」；A66 补「verify 待 task-149」；CI：B13-R4 `11062e0f` 4/4 success、B13-R5 `009ee1ce`/B13-R6 `aea72f2a` in_progress；**DAP**：`241cd7dd` run 52107148295 Windows 3 DAP tests failed（task-148 triage；免费 public rerun once；保留失败；非 B13；不 clean）。

