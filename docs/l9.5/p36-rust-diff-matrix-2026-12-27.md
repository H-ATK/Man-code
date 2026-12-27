# P36 Rust 差分矩阵（主线；D320 P36b 波末；B9 R1–R36 基线 + R33–R36 差分验证；D325 族已修 + D332 FN-2 待 R37）——2026-12-27

> 角色：主线 AI（R33 初版；R34–R36 增补/D325 族 FN 修复/FN-2 登记）；与独立评审 `docs/l9.5/independent-review-p36-rust-differential-matrix-2026-12-27.md`（`8b4d800a`；2A `6f867300`；2B `434974e9`；2C `32cf8fa2`；2D/D332/D333）及 verify R31–R35 探针对齐；L2；只写 `docs/l9.5`；不跳 CI/不 waiver/不预判 v57；IR-83 保持 OPEN。

> **结论（R36 更新）**：**FN=2 族（D332）**：① D325 族（A26 元素来源 R34 FIXED；A29 闭包体按值移出字段 R35 FIXED）；② **FN-2 FnOnce 闭包重复调用/复制（A34/A35；真实运行时别名；R35 允/Rust E0382；预存 R24–R35）→ OPEN，必修 R37（P36c 首轮；D333）**；**R36 波末门在 R35 树（不含 FN-2 修）→ P36b 不 clean（CI 账单 D321 + FN-2 + verify 待）**；**FN-DIFF（rustc 保守；运行时安全；非 P0；D329/D330 先例接受文档化）**：C23/C23b、A32（H7/H8）；C12 已更正对齐；HashMap B18/B19 = N/A；其余「未验证/复杂」按 D320 接受并冻结→R41+；低价值 FP 冻结清单见 §7；`return t.0`/`return w`=GAP-03。

## 0. 方法

- Man 侧：B9 R1–R36 工作树（R31 `4bd0e45c`；R32 `e22917c6`；R34 A26 修复 `5319ccc9`；R35 A29 修复 `d07cb22b`；R36 波末门/文档）；Rust 侧：`rustc 1.100.1 --edition=2021` 最小对照（R33–R36 探针存档 `docs/l9.5/p36-rust-diff-probes/`）；探针：`%TEMP%\b9r3*-probe*`、`b9r3*-rust`、`b9r36-fn2`。
- 分类：`CLOSED`=已收口且与 Rust 对齐；`FP`=保守拒绝（Rust 允/Man 拒；非 FN）；`FP-STRUCT`=结构规则；`GAP`=语言 GAP；`N/A`=类型层不支持（非 FN）；`FN-DIFF`=Man 允/Rust 拒的 rustc 保守差异（运行时安全；接受文档化）；`FIXED`=已修 FN 族；`FN-OPEN`=已确认未修 FN（必修）；`UNVERIFIED`=未独立覆盖。
- 非穷尽：本矩阵是 B9 已覆盖族 + 探针的差分汇总，不是完整等价性证明；不含 fuzz/形式化。

## 1. 行计数（R36）

| 状态 | 行数 |
|---|---|
| CLOSED | 76 |
| FIXED | 2 |
| FN-DIFF | 3 |
| FN-OPEN | 2 |
| FP | 9 |
| FP-STRUCT | 1 |
| FP/UNVERIFIED | 1 |
| GAP-03 | 2 |
| N/A | 2 |
| UNVERIFIED/保守 | 1 |
| **合计** | **99** |

## 2. 闭包捕获/路径

| # | 模式 | Man R36 | Rust | 状态/证据 |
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
| A13 | 捕获后共享读同被捕获路径（调用前） | 拒 | 允 | **FP（保守；建议冻结→R41+）**；R32 报告 §4; independent A13 |
| A14 | 嵌套闭包 f=|| { let g=|| sa.arr[0]...; g() }（移出 w 后） | 拒 | 允 | **FP（保守；冻结候选→R41+）**；independent A14 |
| A15 | 闭包写 env 字段/FnMut（sa.arr[0].inner.r.a=9） | 拒 | 允（FnMut） | **FP（既有；冻结候选）**；independent A15 |
| A16 | 捕获后/非捕获把 &mut 字段移出到局部 let g: &mut Pair = sa.w.r | 拒 | 允 | **FP（既有规则；冻结/待 Lead 决定）**；R33 probe; P36a |
| A17 | 闭包体经函数/间接读 env（字段路径未见→整根保守） | 保守拒 | 视函数 | **FP/UNVERIFIED（冻结候选）**；R31 报告 §4 |
| A18 | 捕获后经根 &mut（p1 等）写 | 拒 | 视别名 | **FP（保守；冻结候选）**；R32 报告 §4 |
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
| A34 | **FN-2**：FnOnce 闭包重复调用（`let f=|| take_w2(sa.w); f(); f()` / `|| take_wn(sa.w.inner); f(); f()`） | R35 允（FN-2；真实运行时别名） | E0382 | **FN-OPEN（D332；P0 级；必修 R37/P36c）**；D332 --run `a0=33 a1=33 b1=99`；R36 probes N1/N6 |
| A35 | **FN-2**：FnOnce 闭包可复制（`let g=f; f(); g()`） | R35 允（FN-2） | E0382 | **FN-OPEN（D332；P0 级；必修 R37/P36c）**；R36 probe N2；D332 |
| A36 | FnOnce 闭包移动后单次调用（`let g=f; g()`） | 允 | 允 | **CLOSED R36（修后须保持）**；R36 probe N3 |
| A37 | 只读闭包两次调用（`|| sa.w.inner.r.a`） | 允 | 允 | **CLOSED R36（修后须保持）**；R36 probe N4 |
| A38 | FnOnce 闭包单次调用（`|| take_w2(sa.w); f()`） | 允 | 允 | **CLOSED R36（修后须保持）**；R36 probe N5 |

## 3. 容器 API

| # | 模式 | Man R36 | Rust | 状态/证据 |
|---|---|---|---|---|
| B1 | 裸局部值聚合 vec_push/set/insert 后源再用 | 拒 | E0382 | **CLOSED R25**；verify R25–R26 |
| B2 | 容器字段/元素/解引用来源（vec_push(vv,sa.w) 等）源再用 | 拒 | E0382/E0508/E0507 | **CLOSED R26/R28**；verify R26/R28 |
| B3 | 合法字段/元组来源 push/set（源不用） | 允 | 允 | **CLOSED R26**；verify |
| B4 | vec_extend 聚合切片（字段/本地数组/&v2） | 拒 | E0507/E0508（模拟） | **CLOSED R28**；verify R28–R29 |
| B5 | 标量 vec_extend（本地/字段数组/临时） | 允 | 允 | **CLOSED R28**；verify |
| B6 | vec_extend(v1, v2) 值传递（Vec<W2>；复制语义） | 拒 | extend 移动允 | **FP（保守；冻结候选）**；independent B6 |
| B7 | vec_extend(vv, &[inner])（Vec<i64> 元素） | 拒 | extend_from_slice Clone 允 | **FP（低价值；冻结候选）**；independent B7 |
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

| # | 模式 | Man R36 | Rust | 状态/证据 |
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
| C12 | 复杂/循环内重初始化组合 | 保守 | 视 | **UNVERIFIED/保守（冻结→R41+ 或 P36b 抽验）**；independent C12 |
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

| # | 模式 | Man R36 | Rust | 状态/证据 |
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
| D10 | 把 &mut 字段移出到局部（let g: &mut Pair = sa.w.r） | 拒 | 允 | **FP（既有；冻结/待 Lead 决定）**；R33 probe; P36a |
| D11 | let r: &mut Pair = sa.w.inner.r（复制 &mut 出 index/field） | 拒 | E0507（index）/部分允 | **CLOSED（R29/R30 探针）**；R29/R30 |

## 6. 分支/循环/重初始化/返回

| # | 模式 | Man R36 | Rust | 状态/证据 |
|---|---|---|---|---|
| E1 | CFG 路径敏感 may-moved（if/else 互斥、双分支、join、loop 重初始化） | 对齐主要例；近似 | 视 | **CLOSED R24/R25（主要例）；复杂/循环 UNVERIFIED**；verify R24/R25 |
| E2 | loop move-once-break / reinit-then-cond-break / if-return-else-reinit | 允 | 允 | **CLOSED R24**；R24 probes |
| E3 | while/loop move then join use / single-branch reinit | 拒 | E0382 | **CLOSED R24/R25**；verify |
| E4 | return 标量/局部 | 允 | 允 | **CLOSED**；verify |
| E5 | return t.0 / return w（返回含 &mut 聚合） | 拒 | 允 | **GAP-03（v1 无生命周期；非 FN；不写成已实现）**；R21–R32 一致 |
| E6 | 返回 &mut/共享引用（v1 无生命周期） | 拒 | 允（需生命周期） | **GAP-03 边界**；R21–R32 |
| E7 | 入口块重初始化/调用实参移动（R23） | 对齐 | 视 | **CLOSED R23**；verify |

## 7. 汇总（FN / 必修 / 未验证 / 冻结 / GAP）

- **FN**：**FN=2 族（D332/D333）**：① D325 族：A26（闭包体元素来源按值复制/移出）FIXED R34；A29（闭包体按值移出字段 → 外层再用）FIXED R35；A27/A28/A30/A31/A33 对齐；② **FN-2：FnOnce 闭包重复调用/可复制（`let g=f`）→ 同一 `&mut` 聚合重复移出 → 真实运行时别名（A34/A35；R35 允/Rust E0382；预存 R24–R35；D332）→ OPEN，必修 R37（P36c 首轮；D333）**；**修好+CI 前 B9/P36b/P36c 不 clean**；IR-83 同族不新开 IR；P0 不 waiver。
- **FN-DIFF（rustc 保守；运行时安全；非 P0；D329/D330 先例接受文档化）**：C23/C23b（循环内字段重借用）、A32（H7/H8 闭包移出字段后重初始化）。
- **P36b/R36 必修**：FN-2（R37）；HashMapInsert/HashMapGetOrInsert 字段来源 → N/A；HashMapGet 聚合路径 → N/A；A16/D10 冻结（待 Lead 确认）；其余未验证/复杂项 → 冻结→R41+。
- **低价值保守 FP（冻结文档化；R41+/post-Gate-L；不写成已验证）**：A13 捕获后共享读同一字段；A14 嵌套闭包；A15 FnMut 写 env；A16/D10 移出 `&mut` 字段；A17 间接读 env（A22–A25 已收窄）；A18 根 `&mut` 写；B6 `vec_extend(v1,v2)`；B7 `vec_extend` Vec<i64> 元素；B13 `vec_get` 可变/`&mut *vec_get`；B14 `vec_get` 写（E-NOT-A-PLACE 结构规则）；C12 已更正对齐（移出冻结）。
- **GAP（非 FN）**：E5/E6（`return t.0`/`return w`/返回引用；v1 无生命周期）→ GAP-03；A27 闭包返回元素亦先触发 E-BORROW-ESCAPE；不宣称已支持。
- **IR-83**：**OPEN（不关闭/不新开）**；D325 族已修（A26 R34；A29 R35；待 verify）；FN-2 必修 R37；FN/P0/未验证在 P36c 收敛后由 Lead/verify 决定关闭时机。

## 8. 证据与限制

- 独立矩阵：`docs/l9.5/independent-review-p36-rust-differential-matrix-2026-12-27.md`（`8b4d800a`；2A `6f867300`；2B `434974e9`；2C `32cf8fa2`；2D/D332/D333）；verify R31–R35 探针。
- R36 波末：全量门 `scripts\\check.cmd` 在 R35 树（`d07cb22b`）16:01:20–16:13:58 = **758s**；`TOTAL: fail=0 warn=1 info=5 -> PASS`；evidence counts OK（bins=129 tests=1901 ignored=6 cargo-passed=1895 门预期=1897）；diagnostics PASS（102 codes）。
- CI：R36 push run `52078613675` failure（4 jobs 0 steps；账单 annotation）；R35 提交 runs `52078493887`/`52078518570` 同；R34 runs `52077809290` 等；**D321 账单阻塞未解**；R31 最后成功（`4bd0e45c` run `52069690900`）；R32 未 clean；P36a 阻塞。
- 探针：`p36-rust-diff-probes/H33_*`（R33）；`r34/`；`d325/`；`r35/`；`r36/`（N1–N6）。
- 回归测试：`borrow_soundness` 165（R36 无新测试）；总测试 1897；R-12 11/11（sha `D50A239C…`）。
- 限制：非形式化等价证明；未 fuzz；FN-2 未修（必修 R37）；A32/H7/H8 与 C23/C23b 为 rustc 保守差异；A16/D10 冻结；R32 CI 受账单阻塞 D321 未绿；R31 clean；R32 未 clean；P36b 不 clean（CI + FN-2 + verify 待）；不预判 v57。

