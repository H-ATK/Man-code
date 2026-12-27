# P36 Rust 差分矩阵（主线；D320 P36b 前置；B9 R1–R32 基线 + R33 HashMap 复核）——2026-12-27

> 角色：主线 AI（R33；P36b 第一轮）；与独立评审 `docs/l9.5/independent-review-p36-rust-differential-matrix-2026-12-27.md`（`8b4d800a`）及 verify R31–R32 探针对齐；L2；只写 `docs/l9.5`；不跳 CI/不 waiver/不预判 v57；IR-83 保持 OPEN。

> **结论**：**FN 截至 R32 无已确认**（R31/R32 新 FP 修复未引入 FN；R33 HashMap 复核未发现 FN）；**P36b 必修清单中 HashMapInsert/HashMapGetOrInsert/HashMapGet 字段来源判 N/A**——Man `HashMap` 第一刀仅 `i64/i64`，值聚合在类型层 `E-UNSUPPORTED`（R33 H33 探针；R26 的字段跟踪为防御性代码，不写成已验证）；其余「未验证/复杂」项按 D320 **接受并冻结→R41+**；低价值保守 FP 建议冻结（清单见 §7）；`return t.0`/`return w` = **GAP-03**（v1 无生命周期，非 FN）。

## 0. 方法

- Man 侧：B9 R1–R32 收口代码（R31 `4bd0e45c`；R32 `e22917c6`）+ 主线探针（`%TEMP%\b9r31-probe`、`b9r32-probe`、`b9r33-probe`；R33 H33 HashMap 探针已存档 `docs/l9.5/p36-rust-diff-probes/`）；Rust 侧：`rustc 1.100.1 --edition=2021` 最小对照（取自 independent 矩阵/verify 探针 + R33 对照）。
- 分类：`CLOSED`=已收口且与 Rust 对齐（保守方向一致）；`FP`=保守拒绝（Rust 允/Man 拒；非 FN）；`FP-STRUCT`=结构性拒绝（E-NOT-A-PLACE 等）；`GAP`=语言 GAP；`N/A`=当前类型层不支持（非 FN）；`UNVERIFIED`=未独立覆盖（接受冻结或 P36c 抽验）；`FN`=Man 允/Rust 拒（**当前 0**）。
- 非穷尽：本矩阵是 B9 已覆盖族 + 探针的差分汇总，不是完整 Rust 借用检查器等价性证明；不含 fuzz/形式化。

## 1. 行计数（本矩阵）

| 状态 | 行数 |
|---|---|
| CLOSED | 53 |
| FP | 9 |
| FP-STRUCT | 1 |
| FP/UNVERIFIED | 1 |
| GAP-03 | 2 |
| N/A | 2 |
| UNVERIFIED/保守 | 1 |
| **合计** | **69** |

## 2. 闭包捕获/路径（A）

| # | 模式（Rust 2021 语义） | Man R32 | Rust | 状态/证据 |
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

## 3. 容器 API（B）

| # | 模式 | Man R32 | Rust | 状态/证据 |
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

## 4. 部分移动/字段跟踪（C）

| # | 模式 | Man R32 | Rust | 状态/证据 |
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

## 5. 索引/解引用（D）

| # | 模式 | Man R32 | Rust | 状态/证据 |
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

## 6. 分支/循环/重初始化/返回（E）

| # | 模式 | Man R32 | Rust | 状态/证据 |
|---|---|---|---|---|
| E1 | CFG 路径敏感 may-moved（if/else 互斥、双分支、join、loop 重初始化） | 对齐主要例；近似 | 视 | **CLOSED R24/R25（主要例）；复杂/循环 UNVERIFIED**；verify R24/R25 |
| E2 | loop move-once-break / reinit-then-cond-break / if-return-else-reinit | 允 | 允 | **CLOSED R24**；R24 probes |
| E3 | while/loop move then join use / single-branch reinit | 拒 | E0382 | **CLOSED R24/R25**；verify |
| E4 | return 标量/局部 | 允 | 允 | **CLOSED**；verify |
| E5 | return t.0 / return w（返回含 &mut 聚合） | 拒 | 允 | **GAP-03（v1 无生命周期；非 FN；不写成已实现）**；R21–R32 一致 |
| E6 | 返回 &mut/共享引用（v1 无生命周期） | 拒 | 允（需生命周期） | **GAP-03 边界**；R21–R32 |
| E7 | 入口块重初始化/调用实参移动（R23） | 对齐 | 视 | **CLOSED R23**；verify |

## 7. 汇总（FN / 必修 / 未验证 / 冻结 / GAP）

- **FN（已确认）**：**无（R32 基线；R33 HashMap 复核后仍无）**。
- **P36b 必修（未验证/结构）**：
  1. **HashMapInsert/HashMapGetOrInsert 字段来源 → N/A**：`HashMap<i64, W2>`/`HashMap<i64, Wn>`/`HashMap<i64, W2>` get_or_insert 均在类型层 `E-UNSUPPORTED`（仅 `HashMap<i64,i64>`）；`HashMap<i64,i64>` 无含 `&mut` 聚合 → 无移动/别名族问题；R26 字段跟踪为防御性代码，**不写成已验证**；未来 HashMap 聚合值支持另立 GAP（非 IR-83）。
  2. **HashMapGet 聚合路径 → N/A**（同上）。
  3. 其余：部分 Rvalue 变体剩余、复杂/循环重初始化组合、闭包间接 env/多 cap 嵌套 → 按 D320 **接受并冻结→R41+**（不写成已验证；P36c 可抽验）。
  4. **`&mut` 引用字段移出到局部（A16/D10）**：Rust 允/Man 拒（既有规则；保守 FP，非 FN）；建议冻结（Lead 决定）；若 Lead 定为必修则 P36c/后续单独评估（高风险：涉及 `&mut` 事实重挂与源复用追踪）。
- **低价值保守 FP（建议冻结文档化；R41+/post-Gate-L；不写成已验证）**：A13 捕获后共享读同一字段；A14 嵌套闭包；A15 FnMut 写 env；A16/D10 移出 `&mut` 字段；A17 间接读 env；A18 根 `&mut` 写；B6 `vec_extend(v1,v2)`；B7 `vec_extend` Vec<i64> 元素；B13 `vec_get` 可变/`&mut *vec_get`；B14 `vec_get` 写（E-NOT-A-PLACE 结构规则）；C12 复杂/循环重初始化。
- **GAP（非 FN）**：E5/E6（`return t.0`/`return w`/返回引用；v1 无生命周期）→ GAP-03 边界；1.0 前是否需生命周期设计由 Lead/用户决定；不宣称已支持。
- **IR-83**：**OPEN（不关闭/不新开）**；本矩阵为 P36b 前置；FN/P0/未验证在 P36b/P36c 收敛后由 Lead/verify 决定关闭时机。
- **R33 状态**：R33 无运行时改动（矩阵 + HashMap N/A 探针 + 探针存档）；R31/R32 收口；**R32 CI 仍受 D321 账单阻塞**；P36b 波次门/CI/复核/verify 待 R33–R36 末（D320）；不跳 CI/不 waiver。

## 8. 证据与限制

- 独立矩阵：`docs/l9.5/independent-review-p36-rust-differential-matrix-2026-12-27.md`（`8b4d800a`；FN 0；28+17 探针）；verify R31/R32 探针 50 文件（`50571964`）。
- R33 探针存档：`docs/l9.5/p36-rust-diff-probes/`（H33_* 5 例 + README：Man 实测 + Rust 对照说明）。
- 限制：非形式化等价证明；未 fuzz；HashMap 聚合值未支持（N/A 非已验证）；A16/D10 冻结待 Lead；R32 CI 受账单阻塞（D321）未绿；R31/R32 未 clean；不预判 v57。

