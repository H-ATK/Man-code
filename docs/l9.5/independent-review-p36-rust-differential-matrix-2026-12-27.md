# 独立评审 P36 Rust 差分矩阵（P36b 前提交；D320）——Man（B9 R1–R32/P36a）vs rustc 1.100.1（Rust 2021）借用/移动/别名规则差分：**FN/FP/GAP/未验证/冻结** 全清单（2026-12-27；D282–D320）

> 角色：独立评审 AI `independent-review`（P36 task-110；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：**D320（`825d0aff`）**：P36 加速波次（P36a=R31–R32；P36b=R33–R36；P36c/final=R37–R40）；**P36b 前先交 Rust 差分矩阵**（闭包/容器/部分移动/索引/解引用/分支循环/return-ref；列全 FP/FN/必修/接受）；FN/P0/未验证必修；低价值保守 FP 冻结文档化（不写成已验证）；残 FP/GAP→R41+/post-Gate-L；IR-83 OPEN、不自行关；新 P0 族/新 IR 报 Lead；不预判 v57；不发布/P0 不 waiver/L2。
> **结论摘要（含 2B 更正；2026-12-27 15:3x–16:0x 必须项探针）**：
> - **FN（已确认 1 族；2B 更正；预存 ≥R24–R32；IR-83 同族；必修）**：**闭包体内元素来源按值复制/移出未被拒**——`let f=|| -> i64 { return take_wn(sa.arr[0].inner) }; f()` 等（调用实参/聚合 `O2(sa.arr[0])`/tuple/format/条件/本地数组 `la[0]`/嵌套闭包/`sa.arr[0]=sa.w` 后 `take_w2(sa.arr[0])`）：Man **允** / Rust **E0507/E0508**；**闭包外同一写法正确拒**（E-BORROW-CONFLICT）；绑定 `let h=sa.arr[0].inner`、`vec_push(vv,sa.arr[0])`、`take_w2(*r)`、`O2(*r)`、`o2.w=sa.arr[0]` 在闭包内仍正确拒；`return sa.arr[0]` 拒绝（E-BORROW-ESCAPE）；风险=复制含 `&mut` 聚合出数组元素且源仍可用→别名；**根因疑似闭包体 MIR 的 Index 拆 temp/字段、R21 ① 元素来源检查未覆盖闭包体**；**R24/R25/.../R32 构建均 0（预存；非 R31/R32 引入）**；D320“FN 必修”→ R34–R36 内修；IR-83 OPEN（同族）。**其余历史 FN 已修**（P35e A–E→R26；R22 A/B→R23；R23 C→R24）；P36a R31/R32 未引入新 FN。
> - **必修/未验证（P36b/P36c 必做，不写成已验证）**：**HashMapInsert/HashMapGetOrInsert 字段来源**（R26 报告称跟踪；P35f/verify/本矩阵均未独立构造）；**HashMapGet** 路径；**VecExtend/VecGet 残余路径**（部分已核：嵌套 `Vec<Vec<W2>>`/`Vec<Vec<i64>>` vec_get 拒、push/move 跟踪、vec_extend Vec-of-agg 拒；`HashMapGet` 仍未构造）；**部分 Rvalue 变体**（Format/VecGet/VecSet 等剩余）；**复杂/循环内重初始化组合**；闭包 env 细分剩余（间接/函数调用读 env、多 cap 嵌套）；**&mut 引用字段移出到局部**（`let g: &mut Pair = sa.w.r`：Rust 允/Man 拒；既有规则；归 FP 但需评估是否冻结）。
> - **低价值保守 FP（建议冻结文档化→R41+/post-Gate-L；待 Lead 决定）**：闭包捕获后**共享读**同被捕获路径（R32）；嵌套闭包/FnMut 写 env；`vec_extend(v1,v2)` 值传递；`vec_extend` Vec 元素（Vec<i64>）；`vec_get` 可变 bump/`&mut *vec_get`；`vec_get` 写=E-NOT-A-PLACE 结构规则；移出 `&mut` 引用字段；闭包经函数/间接读 env；根 `&mut` 写；复杂/循环重初始化保守组合。**不写成已验证**。
> - **GAP（非 FN；GAP-03 边界）**：`return t.0`/`return w` 等返回含引用聚合（v1 无生命周期；Rust 允）。
> - **IR-83 [P0] 保持 OPEN**（不关闭；无新 P0 族/新新 IR）；v56 保持；B9 31/40（R32 待 clean；CI 账单阻塞见 §6）；R33–R40 待；不预判 v57。

## 0. 方法与边界

- **对照**：Man 侧 R31 `4bd0e45c` / R32 `e22917c6` 临时构建 + 独立探针；Rust 侧 `rustc 1.100.1 --edition=2021` 最小可编译对照（每例独立 pairs，避免 E0499/E0599 构造冲突）；历史轮次结论取自 P35 终稿（`e5dcab73`）与 verify R21–R32。
- **非穷尽**：本矩阵是 B9 已覆盖族 + 独立探针的差分汇总，**不是**完整 Rust 借用检查器等价性证明；不含 fuzz/形式化；未重跑全量门（复用门/CI 记录 + 独立探针/R-12/borrow/real_bench）。
- **分类**：`CLOSED`=已收口且与 Rust 对齐（保守方向一致）；`FP`=保守拒绝（Rust 允/Man 拒；不是 FN）；`FP-STRUCT`=结构性拒绝（如 E-NOT-A-PLACE 写）；`GAP`=语言 GAP；`UNVERIFIED`=未独立验证/覆盖（必修或明确不宣称）；`FN`=Man 允/Rust 拒（截至 R32 无已确认）。
- **Rust 语义基准**：Rust 2021 闭包不相交捕获（读 `sa.arr[0]` 捕获 `sa.arr`，移 `sa.w` 不冲突）；非 Copy 元素自 index 移出=E0507/E0508；`&mut` 字段/切片复制=E0507/E0508；被闭包借用的路径在借用期内被写/移=E0505/E0506。

## 1. 闭包捕获/路径（R28/R31/R32；P36a 重点）

| # | 模式（Rust 2021 语义） | Man R32 | Rust | 状态/证据 |
|---|---|---|---|---|
| A1 | `sa.arr[0]=sa.w; let f=|| sa.arr[0].inner.r.a; f()`（目标读；2021 不相交捕获） | 允 | 允 | **CLOSED R31**；P35h/P36a；verify R31–R32 |
| A2 | 同上读 `sa.arr[1]`/format/`+1`/动态下标/共享标量引用/实参/return | 允 | 允 | **CLOSED R31/R32**；P36a 探针 |
| A3 | `sa.arr[0]=sa.w; f=|| sa.w.inner.r.a`（源读） | 拒 | E0382 | **CLOSED**；R28–R32 |
| A4 | 目标+源同读；format 目标+源 | 拒 | E0382 | **CLOSED**；R32 探针 |
| A5 | 捕获 `sa.arr` 后 `sa.arr[1]=w2`/写 arr 元素/写 arr 元素标量（E0506） | 拒 | E0506 | **CLOSED R32**；P36a 探针 |
| A6 | 捕获 `sa.w` 后 `let g: W2 = sa.w`/move 被捕获 w（E0505） | 拒 | E0505 | **CLOSED R32**；P36a 探针 |
| A7 | 捕获 `sa.arr` 后 `let g: W2 = sa.w` / `sa.w.inner` / 整 w（不相交移出） | 允 | 允 | **CLOSED R32（D318 FP 修复）**；R31 拒→R32 允；P36a |
| A8 | 捕获 `sa.arr` 后 `sa.w=W2(..)` 重赋值 / `sa.w.inner.r.a=9` 写源字段 / `sa.w.r.a=9` / `sa.w.inner=..` | 允 | 允 | **CLOSED R32**；P36a 探针（disjoint 写/重赋） |
| A9 | 捕获 `sa.arr` 后 `take_w2(sa.w)` / 读其他根 `w2` / 读 `sa.arr` 后调用 f 后再读 arr | 允 | 允 | **CLOSED R32**；P36a 探针 |
| A10 | 捕获 `sa.w.r` 后 `sa.w.inner=Wn(..)`；捕获 `sa.w.inner` 后 `sa.w.r.a=9` / `take_w2(sa.w)` | 允 | 允 | **CLOSED R32**；P36a 探针 |
| A11 | 闭包整根捕获 `take_sa(sa)` 后移 `sa.w`；`let s=sa` after capture arr | 拒 | E0382/E0505 | **CLOSED**；R32 探针 |
| A12 | 闭包内元素聚合绑定 `let x: W2 = sa.arr[0]` | 拒 | E0507 | **CLOSED**；R31/R32 |
| A13 | **捕获后共享读同被捕获路径（调用前）**：`let f=|| sa.arr[0]...; let y=sa.arr[0]...; f()`；`sa.w` 同；读 `arr[1]` | 拒 | 允 | **FP（保守；建议冻结）**；R32 探针；报告 ack |
| A14 | 嵌套闭包 `f=|| { let g=|| sa.arr[0]...; g() }`（移出 w 后） | 拒 | 允 | **FP（保守；建议冻结）**；P36a 探针/R31 报告 ack |
| A15 | 闭包写 env 字段/FnMut（`sa.arr[0].inner.r.a=9`） | 拒 | 允（mut 闭包） | **FP（既有 check_closure_mut_capture；建议冻结）**；R31 报告 ack |
| A16 | 捕获后把 `&mut` 字段移出到局部：`let g: &mut Pair = sa.w.r` | 拒 | 允 | **FP（既有规则；需评估冻结/必修）**；P36a；R31 已拒 |
| A17 | 闭包体经函数/间接读 env（未见字段路径→整根） | 保守拒 | 视函数 | **FP/UNVERIFIED（低价值；冻结候选）**；R31 报告 §4 |
| A18 | 捕获后经根 `&mut`（p1 等）写 | 拒 | 视别名 | **FP（保守；冻结候选）**；R32 报告 §4 |
| A19 | 捕获后移出被捕获字段：R28 `f=|| sa.w...; sa.arr[0]=sa.w` / `f=|| sa.arr[0]...; sa.arr[0]=sa.w` | 拒 | E0505/E0506 | **CLOSED**；R28/R32；verify |

## 2. 容器 API（R25–R30/R28）

| # | 模式 | Man R32 | Rust | 状态/证据 |
|---|---|---|---|---|
| B1 | 裸局部值聚合 `vec_push/vec_set/vec_insert` 后源再用 | 拒 | E0382 | **CLOSED R25**；verify R25–R26 |
| B2 | 容器字段/元素/解引用来源：`vec_push(vv,sa.w)`/`sa.w.inner`/`sa.arr[0]`/`*r` 等源再用/元素来源 | 拒 | E0382/E0508/E0507 | **CLOSED R26/R28**；verify R26/R28 |
| B3 | 合法字段/元组来源 push/set（源不用） | 允 | 允 | **CLOSED R26** |
| B4 | `vec_extend` 聚合切片（字段数组/本地数组/`&v2`） | 拒 | E0507/E0508（模拟） | **CLOSED R28**；verify R28–R29 |
| B5 | 标量 `vec_extend`（本地/字段数组/临时） | 允 | 允 | **CLOSED R28** |
| B6 | `vec_extend(v1, v2)` 值传递（Vec<W2>；复制语义） | 拒 | `extend` 移动允 | **FP（保守；R27 已有；建议冻结）** |
| B7 | `vec_extend(vv, &[inner])`（Vec<i64> 元素） | 拒 | `extend_from_slice` Clone 允 | **FP（低价值；建议冻结）**；P36a 探针 |
| B8 | `vec_extend(vw, &[iw])`（Vec<W2> 元素） | 拒 | E0599（非 Clone） | **CLOSED（保守对齐；Rust 不可编译）**；P36a |
| B9 | `vec_get` 值聚合元素（W2/Wn/元组；使用/忽略/实参/format） | 拒 | E0507 | **CLOSED R27**；verify R27 |
| B10 | `vec_get` 共享标量读链（字段/format/`+1`/共享引用/实参/return/tuple/读后 remove/push/`Vec<Wn>` 字段读） | 允 | 允 | **CLOSED R29**；verify R29 |
| B11 | `vec_get` 绑定整体/字段/传参/无使用/复制 `&mut`/format 整体 | 拒 | E0507/拒 | **CLOSED**；R29/R30 |
| B12 | `vec_get(vv,0).arr[0].inner.r.a`（字段后 Index 只读；含动态下标/format/`+1`） | 允 | 允 | **CLOSED R30**；verify R30 |
| B13 | `vec_get(...).inner.r.bump(1)`/`&mut *vec_get(...)`（可变借用） | 拒 | 允 | **FP（保守；复制 &mut；建议冻结）**；R29/R30/verify |
| B14 | 写 `vec_get(...).arr[0].inner.r.a = 9` | 拒（E-NOT-A-PLACE） | 允 | **FP-STRUCT（结构规则；建议冻结/ack）**；verify R30 ad-hoc |
| B15 | `Vec<&mut i64>` 重借用（`&mut *q`+`&mut *vec_get`）、标量 `vec_get`、`vec_remove`/`vec_pop` 聚合 | 允 | 允 | **CLOSED**；R27/R29/R30/verify |
| B16 | 嵌套 `Vec<Vec<W2>>`/`Vec<Vec<i64>>` 的 `vec_get`（绑定/忽略/使用） | 拒 | E0507 | **CLOSED（R32 实测；报告原标未跟踪）**；P36a 探针 |
| B17 | 嵌套 `Vec<Vec<..>>` 的 `vec_push`/赋值/源再用跟踪 | 拒源再用/允合法 | E0382/允 | **CLOSED（R32 实测）**；P36a 探针 |
| B18 | `HashMapInsert`/`HashMapGetOrInsert` 字段来源 | **N/A（类型层 E-UNSUPPORTED）** | 不可构造（仅 `HashMap<i64,i64>`） | **N/A（R33 H33 实测；非 FN；非已验证：HashMap 聚合值当前类型层不支持→未来 GAP）**；R26 代码为防御性 |
| B19 | `HashMapGet` 路径 | **N/A（同上）** | 不可构造 | **N/A（R33 H33 实测；同上）** |

## 3. 部分移动 / 字段与元组跟踪（R22–R26）

| # | 模式 | Man R32 | Rust | 状态/证据 |
|---|---|---|---|---|
| C1 | 裸局部聚合移动后源再用 | 拒 | E0382 | **CLOSED R22** |
| C2 | 字段/元组部分移动（`let h: Wn=sa.w.inner`/`sa.w`/`w2.inner`/`t.0`；源不用） | 允 | 允 | **CLOSED R25**；verify R25 |
| C3 | 源再用/祖先/根/二次移出/祖先 move（`let g: W2=sa.w` after inner） | 拒 | E0382 | **CLOSED R25**；verify R25 |
| C4 | `sa.w=W2(..)` 重初始化祖先后使用；`sa.w.inner=Wn(..)` 重初始化自身 | 允 | 允 | **CLOSED R25**；P36a 探针 |
| C5 | 重初始化子字段（`sa.w.inner=..` after `sa.w` moved）/移出后写子字段 | 拒 | E0382 | **CLOSED R25/R26** |
| C6 | 分支互斥字段移出/else 用；两分支各移一次；双分支重初始化；单分支重初始化后使用 | 允/允/允/拒 | 允/允/允/E0382 | **CLOSED R25**；verify R25 |
| C7 | 分支移出后 join 使用/写子字段 | 拒 | E0382 | **CLOSED R25** |
| C8 | 同语句重复移动（`take_two(sa.w,sa.w)`、`(sa.w,sa.w)`、`take_mix`） | 拒 | E0382 | **CLOSED R26**；P35f |
| C9 | 跨局部源再用（`sa.arr[0]=sb.w` 后 `sb.w` 用） | 拒（E-BORROW-CONFLICT/字段） | E0382 | **CLOSED（保守对齐）**；R23/R24 |
| C10 | 字段目标←字段来源（`o2.w=sa.w`/`ow.w=sa.w.inner`）允/再用拒；元素目标←字段来源允/再用拒；字段→元素目标允/再用拒 | 允/拒 | 允/E0382 | **CLOSED R24–R26**；P35e/f |
| C11 | `vec_push(vv,sa.w)` 后 `sa.w=W2(..)` 再 push；`sa.w.inner=..` 后使用 | 允/拒 | 允/E0382 | **CLOSED R26**；P35f |
| C12 | 复杂/循环内重初始化组合 | 保守 | 视 | **UNVERIFIED/保守（→R41+ 或 P36b 抽验）**；报告 §4 |
| C13 | 闭包整根 env 字段部分移出（R28） | 已修 | 允 | **CLOSED R31/R32**；见 §1 |

## 4. 索引 / 解引用（R21–R30）

| # | 模式 | Man R32 | Rust | 状态/证据 |
|---|---|---|---|---|
| D1 | 元素来源→具名局部（`let h: Wn=sa.arr[0].inner`/`let h=sa.arr[0]`/`a[0]`） | 拒 | E0508/E0507 | **CLOSED R25** |
| D2 | `*r` 移出值聚合（`let h: W2=*r`） | 拒 | E0507 | **CLOSED R25**；verify R25 |
| D3 | 元素/解引用进实参/聚合（`take_w2(sa.arr[0])`、`O2(sa.arr[0])`、`take_w2(*r)`） | 拒 | E0508/E0507 | **CLOSED R21/R26**；verify R26 |
| D4 | 字段/元组部分移动进实参/聚合（`take_wn(sa.w.inner)`、`O2(sa.w)`、`take_w2(t.0)`、`(sa.w.inner,5)`） | 允 | 允 | **CLOSED R26**；P35f |
| D5 | `vec_get(vv,0).arr[0].inner.r.a`/`ix[1]`/`w.inner.r.a` 只读 | 允 | 允 | **CLOSED R30**；verify R30 |
| D6 | 直接索引读 `vv[0].inner.r.a`/`vs[0].arr[0].inner.r.a`（含 `Vec`/数组） | 允 | 允 | **CLOSED（R32 探针；与 Rust 一致）** |
| D7 | 直接索引写 `vv[0].arr[0].inner.r.a=9`（读后写） | 允 | 允 | **CLOSED（P35j 探针）** |
| D8 | `*r` 共享/可变借用、字段链重借用（`&mut *sa.w.inner.r`、`&mut *vec_get`） | 允 | 允 | **CLOSED（R25/R27/R29）** |
| D9 | 元素目标←元素来源（`sa.arr[0]=sa.arr[1]`） | 拒 | E0508 | **CLOSED R26** |
| D10 | 把 `&mut` 字段移出到局部（`let g: &mut Pair = sa.w.r`；捕获/非捕获） | 拒 | 允 | **FP（既有；冻结/必修待评估）**；P36a |
| D11 | `let r: &mut Pair = sa.w.inner.r`（复制 `&mut` 出 index/field） | 拒 | E0507（index）/部分允 | **CLOSED（R29/R30 探针）** |

## 5. 分支 / 循环 / 重初始化 / 返回

| # | 模式 | Man R32 | Rust | 状态/证据 |
|---|---|---|---|---|
| E1 | CFG 路径敏感 may-moved（if/else 互斥、双分支移出、join、loop 重初始化） | 对齐主要例；近似 | 视 | **CLOSED R24/R25（主要例）；复杂/循环 UNVERIFIED** |
| E2 | `loop` move-once-break / reinit-then-cond-break / if-return-else-reinit | 允（R24 探针） | 允 | **CLOSED R24** |
| E3 | while/loop move then join use / single-branch reinit | 拒 | E0382 | **CLOSED R24/R25** |
| E4 | `return` 标量/局部 | 允 | 允 | **CLOSED** |
| E5 | **`return t.0`/`return w`（返回含 `&mut` 聚合）** | 拒 | 允 | **GAP-03（v1 无生命周期；非 FN；不写成已实现）**；R21–R32 |
| E6 | 返回 `&mut`/共享引用（v1 无生命周期） | 拒 | 允（借出需生命周期） | **GAP-03 边界** |
| E7 | 入口块重初始化/调用实参移动（R23） | 对齐 | 视 | **CLOSED R23** |

## 6. 基线借用/别名（R1–R20；P33/P34 已收口；verify R1–R20 10/10）

- **已收口（不重开）**：死亡持有者借用（R11）；活跃共享借用+只读（R12）；Vec 共享+读（R13）；结构兄弟字段/同字段名跨数组（R14/R15）；Vec 死亡可变持有者（R16）；字段引用链兄弟区/嵌套兄弟/下标后嵌套兄弟/深层写兄弟矩阵（R17–R20）；array X3/X4（R7）；动态下标 RB4（R8）；字段读下标无关根（R9）；无关根实参（R10）。**verify R1–R20 10/10；无新 P0/新 IR。**
- 本矩阵不重审 R1–R20；仅列作基线状态。

## 7. 汇总：FN / 必修 / 未验证 / 冻结候选 / GAP

- **FN（已确认；2B 更正）**：**1 族 = 闭包体内元素来源（预存 ≥R24–R32；IR-83 同族；必修）**：见 §9.1（`take_wn(sa.arr[0].inner)`/`take_w2(sa.arr[0])` 在闭包体调用实参/条件/format/聚合 `O2(sa.arr[0])`/tuple/本地数组 `la[0]`/嵌套闭包/`arr[0]` 覆写后；Man 允/Rust E0507/E0508；闭包外正确拒）。**其余 FN 已修**：P35e A–E（R26）；R22 A/B（R23）；R23 C（R24）；R21 裸局部/元素（R22/R23）。P36a R31/R32 新增 FP 修复未引入 FN（28+17 例 + Rust 对照）。
- **必修（P36b/P36c；不写成已验证）**：
  1. ~~`HashMapInsert`/`HashMapGetOrInsert` 字段来源~~ → **N/A（R33 H33 独立复核：HashMap 第一刀仅 `HashMap<i64,i64>`；`HashMap<i64,W2>`/`<i64,Wn>` → E-UNSUPPORTED；非 FN、非已验证；未来 HashMap 聚合值支持另立 GAP；R26 防御性代码保留）**；
  2. ~~`HashMapGet` 路径~~ → **N/A（同上）**；
  3. `VecExtend`/`VecGet` 残余路径（部分已核：B16/B17/B7/B8）；
  4. 部分 Rvalue 变体（Format/VecGet/VecSet 等剩余）；
  5. 复杂/循环重初始化组合；
  6. 闭包经函数/间接读 env、多 cap 嵌套剩余；
  7. `&mut` 引用字段移出到局部（A16/D10）——已确认 Rust 允/Man 拒；**评估冻结 vs 必修**（保守拒绝，非 FN）。
- **R33 复核（2026-12-27 15:3x；`b9-r33-p36-rust-diff-matrix-hashmap-na-2026-12-27.md`；主线矩阵 `docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}` 69 行）**：我独立复跑 `docs/l9.5/p36-rust-diff-probes/H33_*`（R32 构建）：`H33_hashmap_i64`/`H33_hashmap_i64_get_or_insert` exit 0；`H33_hashmap_w2_insert`/`H33_hashmap_wn_insert`/`H33_hashmap_agg_get_or_insert` exit 1 且 `E-UNSUPPORTED: HashMap 第一刀只支持 HashMap<i64,i64>`；**B18/B19=N/A**；主线矩阵分类（CLOSED 53/FP 9/FP+UNVERIFIED 1/FP-STRUCT 1/N/A 2/UNVERIFIED 1/GAP-03 2）与本矩阵一致；R33 无运行时改动（仅矩阵/探针/分类）；R33 未 clean（P36b 波次未结束；门/CI 于 R36）；R34 WIP；**CI 仍账单阻塞（D321）；R32 未 clean；P36a 阻塞**。
- **低价值保守 FP（建议冻结文档化；R41+/post-Gate-L；待 Lead 决定）**：A13 捕获后共享读；A14 嵌套闭包；A15 FnMut 写 env；A16/D10 移出 `&mut` 字段；A17 间接读 env；A18 根 `&mut` 写；B6 `vec_extend(v1,v2)`；B7 `vec_extend` Vec<i64> 元素；B13 `vec_get` 可变/`&mut *vec_get`；B14 `vec_get` 写（E-NOT-A-PLACE 结构规则）；C12 复杂/循环重初始化；E5/E6 返回引用 GAP（GAP-03，单独登记；非冻结 FP）。
- **GAP**：E5/E6（返回含引用聚合/引用；v1 无生命周期）→ GAP-03 边界；**非 FN**；1.0 前是否需生命周期设计由 Lead/用户决定；本矩阵不宣称已支持。
- **IR-83**：**保持 OPEN（不关闭；不新开 IR）**；本矩阵为 P36b 前差分清单；FN/P0/未验证必修项在 P36b/P36c 收敛后由 Lead/verify 决定 IR-83 关闭时机。
- **R31/R32 状态（本矩阵时点；D321 `5cd3e7eb`）**：R31 `4bd0e45c`/回填 `5e65507f`（门 954.0s/1893；CI `52069690900` 4/4；borrow 161）；**R32 `e22917c6` 门 `15:10:01–15:24:18`（853.4s；1894 passed/0 failed/6 ignored/146 行；QEMU 8/8；contract-all warn=1）PASS**；**CI 基础设施阻塞**：`e22917c6` run `52073235904` attempt1/2 均 4 job 3–8 秒瞬失败无步骤（`recent account payments have failed or your spending limit needs to be increased`）；同时段 docs/回填提交同因；**最后成功=R31 `4bd0e45c` run `52069690900` 4/4**；**非 R32 代码/非 D306 磁盘**；**R32 未 clean**；P36a 阻塞；R33 未起（15:26 观察）；verify 先核 R31、R32 待 CI；待用户决定（修 GitHub 账单/临时公开/替代 CI）；不跳 CI/不伪造通过。

## 8. 证据与限制

- 独立探针目录：`%TEMP%\ir-p36a-probe{,2,3,4}`（闭包 28+ 例）、`ir-p36a-nested{,2}`（嵌套容器）、`ir-p36a-rust{,2}`、`ir-p36a-nested-rust`、`ir-p36a-nested2-rust`；R31/R32 临时构建 `ir-p34-r31-target`/`ir-p34-r32-target`（非 `target/debug`）；R31/R32 门/CI/borrow 记录复用 verify/主线路；未重跑全量门/QEMU/VM。
- **限制**：非形式化等价证明；未 fuzz；HashMap 相关已判 N/A（R33）；部分探针曾因语法（闭包返回类型、`&[W2;2]` 索引）或构造冲突重写，均已以合法对照重测；R32 CI 受账单阻塞未绿，R32 代码层结论以本地门+探针+verify 待办为限；**不写成已验证/不关 IR/不预判 v57**。

## 9. 2B 必须项探针结果（2026-12-27 15:3x–16:0x；R32 构建 + Rust 1.100.1；D320 必修验证）

> 探针目录：`%TEMP%\ir-p36b-mustverify`、`ir-p36b-closure-fn{,2,3,4}`（Man）、`ir-p36b-closure-fn-rust{,2,3,4}`、`ir-p36b-mustverify` Rust 对照；历史构建 `ir-p34-r24..r32-target`。**结论：确认 1 族 FN（§9.1）；其余为 FP/对齐；必修项清单更新如下。**

### 9.1 【FN 确认】闭包体内元素来源按值复制/移出未拒（IR-83 同族；预存 ≥R24–R32；必修）

| 例（Rust 2021） | Man R32 | Rust | 判定 |
|---|---|---|---|
| `let f=|| -> i64 { return take_wn(sa.arr[0].inner) }; f()` | 允 | E0507 | **FN**（R24–R32 均 0；预存） |
| `|| take_w2(sa.arr[0])`；`let z = take_wn(sa.arr[0].inner); z` | 允 | E0507 | **FN** |
| `if take_wn(sa.arr[0].inner) > 0i64 {…}`；`print("@{take_wn(sa.arr[0].inner)}")` | 允 | E0507 | **FN** |
| `take_o2(O2(sa.arr[0]))`；`let t: (Wn,i64) = (sa.arr[0].inner,1i64)` | 允 | E0507 | **FN** |
| 本地数组 `la[0]` 实参；嵌套闭包内 `take_w2(sa.arr[0])`；`sa.arr[0]=sa.w` 后 `take_w2(sa.arr[0])` | 允 | E0507 | **FN** |
| **闭包外**同写法（`take_wn(sa.arr[0].inner)`/条件/format/tuple/`la[0]`/`O2(sa.arr[0])`/赋值） | **拒** | E0508/E0507 | ✅ 正确拒 |
| 闭包内 `let h: Wn = sa.arr[0].inner`、`let x: W2 = sa.arr[0]`（绑定） | 拒 | E0507 | ✅ |
| 闭包内 `vec_push(vv,sa.arr[0])`/`vec_push(vv,*r)` | 拒 | E0507 | ✅ |
| 闭包内 `take_w2(*r)`/`O2(*r)`/`(*r,1i64)` | 拒 | E0507 | ✅ |
| 闭包内 `o2.w = sa.arr[0]` | 拒 | E0507 | ✅ |
| 闭包内 `take_wn(sa.w.inner)`（字段来源；未移出 w） | 允 | 允 | ✅ 正确允（partial move） |
| 闭包内 `return sa.arr[0]` | 拒（E-BORROW-ESCAPE） | E0507 | ✅ 拒（诊断不同，方向正确） |

- **风险**：`take_wn(sa.arr[0].inner)` 复制含 `&mut` 的 `Wn` 出数组元素、源仍可用→两个独占别名；`take_w2(sa.arr[0])` 复制 `W2` 同理；`O2`/tuple 同上。
- **历史**：`cl_elem_arg_wn`/`cl_elem_arg_w2` 在 **R24、R25、R26、R27、R28、R29、R30、R31、R32 构建均为 0**（预存；非 R31/R32 引入；R21 ① 元素来源检查在闭包体未生效）。
- **根因假设（供 R35/R36 修复参考）**：闭包体 env 经 `cap`/内部 temp 访问，`cap.arr[0]` 的 Index 被拆为 temp 复制（`_t = copy cap.arr`；`_u = copy _t[0]`），调用实参源变成字段链 `_u.inner`/聚合字面量，R21 ① 的 Index/Deref 来源判定未命中；`vec_push`/绑定/赋值另有规则覆盖故仍拒；`*r` 经 Deref 规则命中故拒。
- **必修（D320）**：R34–R36 内修（建议在闭包体对元素来源/聚合字面量中的元素来源统一按 R21 ① 处理；回归 R31/R32 闭包 FP）；修复后我复测上述 10+ 例并补 Rust 对照；IR-83 保持 OPEN（同族；不新开 IR）。

### 9.2 复杂/循环重初始化（C12；→FP 冻结候选/ R41+）

- `loop { if c>0 { break } sa.arr[0]=sa.w; sa.w=W2(...); c=1 }` 后 `sa.w` 使用：Man **拒** / Rust 允 → **FP（保守）**；`while c==0 { sa.arr[0]=sa.w; sa.w=W2(...); c=1 }` 后使用同 → **FP**。
- `loop { if c>0 break; sa.arr[0]=sa.w; c=1 }` 后使用：Man 拒 / Rust E0382 → ✅；`while c==0 { sa.arr[0]=sa.w; c=1 }` 后使用：拒/E0382 ✅；`if c==0 { reinit } else { move }` 后使用：拒/E0382 ✅。
- → 归 C12 **FP-frozen（循环内重初始化不消除 moved）**；不写成已验证。

### 9.3 多 cap 闭包 + 不相交移出（A13/A14 族；→FP）

- `let f=|| -> i64 { return sa.arr[0].inner.r.a + w2.inner.r.a }; let g: W2 = sa.w; f()`：Man **拒** / Rust 允（闭包捕获 `sa.arr`、`w2.inner`；移 `sa.w` 不相交）→ **FP**（多 cap/多根时未按路径放行；单 cap 已放行 R32）。
- `let g: W2 = w2; f()`（移被捕获根）：Man 拒 / Rust E0505 ✅。
- `f=|| read_sa(sa)`（整根传入函数）：Man 拒 / Rust E0382 ✅；`f=|| take_i64(sa.arr[0].inner.r.a)` 允/Rust 允 ✅；嵌套闭包 `f=|| { let g=|| sa.arr[0]...; g() }`：Man 拒 / Rust 允 → FP（已知）。
- → 归 A13/A14/A17 **FP-frozen**（多 cap/嵌套/间接；低价值）。

### 9.4 `&mut` 字段移出评估（A16/D10；FP-frozen，有替代写法）

- `let g: &mut Pair = sa.w.r`：Man 拒 / Rust 允 → FP；`let g: &mut Pair = sa.w.inner.r`：Man 拒 / Rust 允 → FP（既有规则）。
- **替代写法（Rust/Man 均允）**：`let g: &mut Pair = &mut *sa.w.r`（Man 0/Rust 0）；`sa.w.r.bump(1i64)`（Man 0/Rust 0）；`let g: &mut Pair = &mut *sa.w.inner.r`（Man 0/Rust 0）。
- → 建议 **冻结**（直接 `&mut` 字段移出到局部；用户可用 `&mut *` 显式重借或方法调用；低影响；不写成已验证）；若 Lead 认为高价值可列 R41+ 修复。
- 注：`let g: &mut Pair = sa.w.inner.r`（复制 `&mut` 出嵌套字段）Man 拒/Rust 允；`copy_mutref_reject`（R29/R30）同类；归此 FP。

### 9.5 VecExtend/VecGet 残余（B族）

- `vec_get` on `Vec<[W2;2]>`（数组聚合元素）：Man **拒** / Rust E0507 → ✅（B16 扩展；R32 实测）；`Vec<Vec<..>>` 已核（B16/B17）；`Vec<i64>`/`Vec<&mut i64>`/`vec_remove`/`vec_pop` 已核。
- `vec_extend(v1, v2)` 值传递、`vec_extend` Vec<i64> 元素：FP-frozen（B6/B7）；`vec_extend` Vec<W2> 元素：E0599 对齐（B8）；聚合切片/标量已核（B4/B5）。
- `vec_prefix` 无新 FN；`HashMap` N/A（R33）。

### 9.6 Rvalue 变体（条件/二元/一元/返回/格式/聚合/赋值）

- 条件/二元/while 条件/一元中的字段移动后源再用：`if take_wn(sa.w.inner) > 0`、`take_wn(sa.w.inner)+1`、`while take_wn(sa.w.inner)>0`、`0-take_wn(sa.w.inner)` → Man **拒** / Rust E0382 ✅（R32 实测）。
- `return take_wn(sa.w.inner)`（返回标量）：Man 允 / Rust 允 ✅；移动后兄弟字段读：Man 允 / Rust 允 ✅。
- 闭包体内元素来源→**FN（§9.1）**；闭包外条件/format/tuple/赋值均拒 ✅。
- 剩余未覆盖 Rvalue（Format/VecGet/VecSet 等残余）→ **冻结/未验证（不写成已验证）**；未发现新 FN（除 §9.1）。

### 9.7 结论/下一步

- **FN=1 族（§9.1 闭包体元素来源；IR-83 同族；预存 ≥R24–R32；必修）**；矩阵原“FN 无已确认”已更正；主线矩阵“FN 0”需同步更正（已报 Lead D324 后）。
- **FP 新增/确认（冻结候选）**：多 cap 闭包移出不相交（§9.3）；循环内重初始化（§9.2）；直接移出 `&mut` 字段（§9.4，有 `&mut *`/方法替代）；既有 A13/A14/A15/A17/A18/B6/B7/B13/B14/C12。
- **R34 现状**：R34 WIP 仅 `crates/lanc/tests/borrow_soundness.rs` 改动（15:35 观察；未见 `check.rs`）；R34 报告未出；**R34–R36 内修 §9.1 为 D320 FN 必修**；R35/R36 复核；P36b 波次复核待 R36 收口 + 门/CI（CI 仍账单阻塞 D321）；R32/P36a 仍待 CI；不伪造 clean/不自行关 IR。
- **证据/复现**：`ir-p36b-closure-fn*`（Man）、`ir-p36b-closure-fn*-rust`（Rust）；`ir-p36b-mustverify`；R24–R32 构建对比；`cl_elem_arg_wn.man`/`cl_elem_arg_w2.man` 在 R24–R32 全 0。
