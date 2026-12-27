# 独立评审 P36 Rust 差分矩阵（P36b 前提交；D320）——Man（B9 R1–R32/P36a）vs rustc 1.100.1（Rust 2021）借用/移动/别名规则差分：**FN/FP/GAP/未验证/冻结** 全清单（2026-12-27；D282–D320）

> 角色：独立评审 AI `independent-review`（P36 task-110；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：**D320（`825d0aff`）**：P36 加速波次（P36a=R31–R32；P36b=R33–R36；P36c/final=R37–R40）；**P36b 前先交 Rust 差分矩阵**（闭包/容器/部分移动/索引/解引用/分支循环/return-ref；列全 FP/FN/必修/接受）；FN/P0/未验证必修；低价值保守 FP 冻结文档化（不写成已验证）；残 FP/GAP→R41+/post-Gate-L；IR-83 OPEN、不自行关；新 P0 族/新 IR 报 Lead；不预判 v57；不发布/P0 不 waiver/L2。
> **结论摘要（含 2C 更正与 R34 复核；2026-12-27 15:3x–16:2x）**：
> - **FN（D325 1 族；已由 R34 修复；2C 复核确认）**：**闭包体内元素来源按值复制/移出未被拒**——`take_wn(sa.arr[0].inner)`/`take_w2(sa.arr[0])`/`O2(sa.arr[0])`/tuple/format/条件/本地数组/嵌套闭包/覆写后：**R24–R32 均允（预存；非 R31/R32 回归）→ R34 修（`closure_body` 不复用 `facts.is_empty()` 早退→R21 ① 生效）→ 我独立复测 16/16 例 R32=0→R34=1；闭包外/绑定/vec_push/`*r`/赋值保持拒；无回归**；IR-83 保持 OPEN（同族；不新开 IR）。**R34 起已确认 FN=0（待 P36b 波次 verify）**；**FN-2（16:03 新确认；D332；IR-83 同族；真实运行时别名；R35–；预存 R24–R35；必修 R36/P36c；见 §10）；**R37 后仍残留嵌套 FnA/FnB（A43 同族；真实运行时别名；R37–R38 预存；R39 必修；见 §12）**→ R37 修复（`1fa3347d`；我独立复测旧 FN-2 例 R35→R37 全 0→1、零回归；R37 起已确认 FN=0 待 verify；见 §11）**；**A40 族 FP 扩展（if/else 各一次、提前返回守卫等；Rust 允/Man 拒；安全；冻结候选/R38 可选；见 §11.2）**；**C23 FN-DIFF**（循环内字段重借用；Rust E0499 保守/Man 允/运行时安全/非 P0）经 **Lead D329 判定接受并文档化、不修**；我独立复核未发现真实别名/运行时问题（见 §9.2/§9.8）。
> - **2C 更正（对我 2B 两处 FP 判断的纠正）**：**(a) 循环/while 重初始化**：Rust 实测 **E0499**（非“允”）→ Man 拒**与 Rust 对齐**，**不是 FP**；原 2B §9.2 “FP”与 D327 的 C12 冻结应更正（见 §9.8）。**(b) 多 cap 闭包移出不相交字段**：clean 探针下 Man 允/Rust 允（**对齐**）；原 2B §9.3 的“FP”系探针基数中 `w2` 已先被 `vec_push(vv,w2)` 移走（误拒非 FP）；同根两 cap/移被捕获/移数组元素均 Man 拒/Rust E0505-E0508 对齐（见 §9.8）。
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

- **FN（已确认→已修；2C 复核）**：**1 族 = 闭包体内元素来源（预存 ≥R24–R32；IR-83 同族；D325 确认；R34 修复）**：见 §9.1/§9.8（R34 后 16/16 例拒；无回归；**R34 起已确认 FN=0**；**R35 后新确认 FN-2（真实运行时别名；IR-83 同族；必修；见 §10）**→ 现 FN=2 族（FN-1 已修 R34；FN-2 open））。**C23 FN-DIFF**（Man 允/Rust E0499；运行时安全；非 P0）**Lead D329 接受文档化、不修**；C23b（非循环同对 g 未使用）同类；**未发现真实别名/运行时问题**（§9.8）。**其余 FN 已修**：P35e A–E（R26）；R22 A/B（R23）；R23 C（R24）；R21 裸局部/元素（R22/R23）。P36a R31/R32 新增 FP 修复未引入 FN（28+17 例 + Rust 对照）。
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

### 9.1 【FN 确认→R34 修复】闭包体内元素来源按值复制/移出未拒（IR-83 同族；预存 ≥R24–R32；D325 必修；R34 修；2C 独立复测 16/16 修复）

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

### 9.2 复杂/循环重初始化（2C 更正：对齐 + C23 接受为 Rust 保守差异；**不是普通 FP**）

- **2C 更正**：2B 原写 `loop`/`while` 重初始化后使用 “Man 拒/Rust 允→FP” 有误（当时未跑 Rust 对照）；**R32 构建实测 Rust 为 E0499**（循环内字段重借/重赋被 rustc 保守拒绝）：`loop { if c>0 break; sa.arr[0]=sa.w; sa.w=W2(...); c=1 }` 后使用、`while c==0 { sa.arr[0]=sa.w; sa.w=W2(...); c=1 }` 后使用：**Man 拒 / Rust E0499 → 对齐（CLOSED）**；`loop { if c>0 break; sa.arr[0]=sa.w; c=1 }` 后使用 Man 拒/Rust E0382 对齐；`if c==0 { move+reinit } else { move }` 后使用 Man 拒/Rust E0382 对齐；`if` 双分支重初始化 Man 允/Rust 允对齐（R34 M5/M8/M9）。
- **C23（M10）**：`while i<2 { sa.w=W2(fresh13); let g: W2=sa.w; sa.w=W2(fresh15); i+=1 }; sa.w.inner.r.a`（fresh13/fresh15 **不同对**、与初始 sa.w 不相交）：**Man 允 / Rust E0499**；逐次执行无重叠（换入 fresh 对；g 每轮末 drop；旧值先移出/覆盖）→ **运行时安全、非 unsoundness、非 P0**；**Lead D329：Rust 保守差异，接受并文档化，不修**；我独立复核（§9.8）确认无真实别名。
- **C23b（同类）**：非循环 `sa.w=freshA; let g=sa.w; sa.w=freshA（同一对）; use sa.w`（g 未使用）：Man **允** / Rust E0499；g 未再访问（若 g 后续使用，Man 拒：`same_pairs_use_after` R34=1）；运行时无访问别名→同 C23 保守差异；**不写成已验证**。
- **对齐的拒**：`while { sa.w=freshA; let g=sa.w; sa.w=freshA; use g }`（同对+用 g）：Man 拒/Rust E0499；`while { sa.w=freshA; let g=sa.w; sa.w=freshB; use g }`（g 用）：Man 拒/Rust E0499；`while` 移后重初始化 fresh 根（M1/M3）：Man 拒/Rust E0499；`while` 每轮移出（M2）：Man 拒/Rust E0382。**注：C23b 与 C23 为 Rust 保守差异族；不属冻结 FP 清单**（不写成已验证；文档化）。
- → **C12 原“循环/while 重初始化 FP 冻结”更正为：对齐（非 FP）；仅 C23/C23b 为 Rust 保守差异（Lead D329 接受，非 Man FN/P0，不修）**；复杂重初始化其余组合仍**未穷尽（不写成已验证）**。

### 9.3 多 cap 闭包 + 不相交移出（2C 更正：clean 探针对齐；非 FP）

- **2C 更正**：2B §9.3 的“多 cap 移出不相交→FP”系探针基数错误——原基数 `vec_push(vv, w2)` 已把 `w2` 移走，闭包再读 `w2.inner` 被正确拒（E-BORROW-CONFLICT “已移动的聚合 w2”），并非多 cap FP。
- **clean 探针（w2/sb 未被移走）**：`let f=|| -> i64 { return sa.arr[0].inner.r.a + w2.inner.r.a }; let g: W2=sa.w; f()`：**Man 允 / Rust 允 → 对齐**；`sa.arr[0]+sb.arr[0]` 移 `sa.w`：Man 允/Rust 允对齐；`sa.arr[0]+w2.r.a` 移 `sa.w`：Man 允/Rust 允对齐（R34 M34 亦允）。
- **对齐的拒**：同根两 cap（`sa.arr[0]`+`sa.w.inner.r.a`）移 `sa.w`：Man 拒/Rust E0505；移 `sa.arr[1]`（被捕获 arr）：Man 拒/Rust E0505；移被捕获 `w2`：Man 拒/Rust E0505。
- **仍为 FP**：嵌套闭包 `f=|| { let g=|| sa.arr[0]...; g() }`：Man 拒/Rust 允（A14）；闭包经函数/间接读 env 的保守情况（A17，含 `read_sa(sa)` 整根→Man 拒/Rust E0382 对齐；仅未见字段路径的间接读可能保守拒）；捕获后共享读被捕获路径（A13）。→ **A13/A14/A17（窄化）冻结；多 cap 移出不再列 FP**。

### 9.4 `&mut` 字段移出评估（A16/D10；FP-frozen，有替代写法；2C 复核维持）

- `let g: &mut Pair = sa.w.r`：Man 拒 / Rust 允 → **FP**；`let g: &mut Pair = sa.w.inner.r`：Man 拒 / Rust 允 → **FP**（既有规则）；`let g: &mut Pair = sa.w.r` 在闭包捕获后（A16）同 → **FP**。
- **替代写法（Rust/Man 均允）**：`let g: &mut Pair = &mut *sa.w.r`（Man 0/Rust 0）；`sa.w.r.bump(1i64)`（Man 0/Rust 0）；`let g: &mut Pair = &mut *sa.w.inner.r`（Man 0/Rust 0）。
- → **冻结**（直接移出 `&mut` 字段；用户可用 `&mut *` 显式重借或方法调用；低影响；不写成已验证）；直接 FP 仍列 A16/D10。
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

### 9.7 结论/下一步（2C 更新）

- **FN**：D325 FN 1 族已由 **R34 `5319ccc9` 修复**；我独立复测 **16/16 例 R32=0→R34=1**；R21–R32 gate/旧探针/闭包 FP 允许例 **0 diff**；**R34 起已确认 FN=0**（待 P36b 波次 verify）；**FN-2（R35–；D332；必修；见 §10）**；IR-83 保持 OPEN（同族；不新关/不新开）。
- **FN-DIFF（非 FN/P0）**：**C23/C23b**（Rust E0499 保守/Man 允/运行时安全）→ **Lead D329 接受并文档化、不修**；我独立复核未发现真实别名（§9.8）。
- **FP-frozen（2C 更正后）**：A13 捕获后共享读被捕获路径；A14 嵌套闭包；A15 FnMut 写 env；A16/D10 直接移出 `&mut` 字段（有 `&mut *`/方法替代）；A17 间接读 env（窄化）；A18 根 `&mut` 写；B6 `vec_extend(v1,v2)`；B7 `vec_extend` Vec<i64> 元素；B13 `vec_get` 可变/`&mut *vec_get`；B14 `vec_get` 写（E-NOT-A-PLACE 结构规则）；C12 **更正：循环/while 重初始化=对齐（非 FP）**；多 cap 移出 **更正：对齐（非 FP）**；剩余复杂重初始化未穷尽（不写成已验证）。
- **R34/R35 状态**：R34 `5319ccc9` 收口 34/40（门/CI 波次 R36）；R35 WIP（`check.rs` 已改，15:48 观察）；R34 未 clean；R35 未 clean；P36b 波次复核待 R36 收口 + 门/CI（CI 仍账单阻塞 D321）；R32/P36a 仍待 CI；不伪造 clean/不自行关 IR。
- **证据/复现**：`ir-p36b-closure-fn*`（Man）、`ir-p36b-closure-fn*-rust`（Rust）；`ir-p36b-mustverify`；`ir-p36b-c23*`；`ir-p36b-mc*`；R24–R34 构建对比；`cl_elem_arg_wn.man`/`cl_elem_arg_w2.man` 在 R24–R32 全 0、R34 全 1。

### 9.8 R34 修复独立复核 + C23 独立复核（2026-12-27 15:46–16:2x；2C）

- **R34 构建**：`ir-p34-r34-target`（worktree `5319ccc9`；构建 exit 0）；R32 构建对照；Rust 1.100.1 对照。
- **D325 FN 修复（16/16）**：`ir-p36b-closure-fn`（`cl_elem_arg_wn`/`w2` 0→1）、`fn2`（`cl_agg_arg_o2`/`cl_tuple_elem`/`cl_elem_arg_wn_then_source` 0→1）、`fn3`（`cl_cond_elem`/`cl_format_elem`/`cl_local_arr_elem`/`cl_nested_elem`/`cl_elem_after_arr_overwrite`/`cl_elem_arg_*` 0→1 共 8）、`fn4`（`cl_local_arr_arg`/`cl_local_let_arg` 0→1）、`mustverify`（`D_closure_elem_arg_reject` 0→1）→ **16/16 拒**（E-BORROW-CONFLICT/E-BORROW-ESCAPE 方向正确）；`cl_assign_elem_ok`/`cl_ret_elem`/`cl_o2_deref`/`cl_tuple_deref` 保持拒；`cl_arg_wn_field_ok`/`cl_o2_deref_ok`/`D_closure_indirect_scalar_ok` 保持允。
- **零回归**：R32→R34：R21–R32 gate 集合全 0 diff（R32 gate 9、R31 9、R30 10、R29 10、R28 10、R27 11、R26 20、R25 20、R24 12、R23 13、R22 10、R21 13）；`b9r31`/`b9r32` 探针 0 diff；P35a–P35j 全部探针 0 diff；`ir-p36a-*` 0 diff；`ir-p36b-mustverify` 仅 `D_closure_elem_arg_reject` 0→1；`ir-p36b-closure-fn*` 仅 §9.1 各例 0→1。**闭包 FP 允许例（捕获后读目标/兄弟/format、捕获后移出不相交、多 cap clean、字段来源）全部保持允**。
- **C23 独立复核（§9.2）**：`ir-p36b-c23d/e`：Man R34：`c23_distinct_loop` **允**（=M10/C23）；`c23_same_loop` 拒（同对+循环）；`c23_distinct_nonloop` 允；`c23_same_nonloop`（g 未使用）允；`c23_distinct_loop_g_used` 允（不同对+g 用，无别名）；`c23_same_loop_g_used`/`same_nonloop_used` 拒。Rust：`distinct_loop` **E0499**；`same_loop` E0499；`distinct_nonloop` **允**；`same_nonloop_unused` E0499；`same_nonloop_used` E0499；`distinct_loop_g_used` E0499；`same_loop_g_used` E0499。**结论**：Man 仅放行无重叠实际使用的 C23C23b（fresh 不同对；g 每轮 drop；或 g 不再使用）；同对且 g 后续使用被 Man 拒（与 Rust 一致）；**未发现真实别名/运行时问题**；C23/C23b 为 Rust 保守差异；**Lead D329 接受并文档化、不修**；不写成已验证（不宣称 Rust 等价）。
- **另**：`E_mutref_field_direct`（Man 拒/Rust 允）为 A16/D10 既定 FP（`&mut *`/方法替代允）；`mc_w2_inner_move_saw`/`mc_sb_move_saw`（clean 多 cap）Man 允/Rust 允；`mc_sa_two_caps_move_w`/`mc_w2_move_saw_arr1`/`mc_w2_move_w2` Man 拒/Rust E0505 对齐。
- **状态**：R34 未 clean（波次）；R35 WIP；R32 未 clean/P36a 阻塞；R33 收口；R31 clean；CI 仍账单阻塞；IR-83 OPEN；v56 不变；不预判 v57。

## 10. 2D：R35 修复复核 + **FN-2（FnOnce 闭包重复调用/复制；真实运行时别名；D332；必修）**

### 10.1 R35 修复独立复核（`d07cb22b`；D325 同族 A29；G1/G2）

- **构建**：`ir-p34-r35-target`（worktree `d07cb22b`；exit 0）；R34 构建对照；Rust 1.100.1。
- **G1/G2 修复确认**：R34→R35 仅 `G1_closure_move_wn_then_use` 与 `G2_closure_move_w_then_use` 0→1（R35 探针 13；其余 11 不变）；我自建 8 个变体 **R34=0→R35=1**：`let h: Wn = sa.w.inner`（bind）、`(sa.w.inner,1i64)`（tuple）、`take_o2(O2(sa.w))`、闭包未调用但外层再用、`sa.arr[1]=sa.w`（祖先）、`let g: Wn = sa.w.inner`、`take_w2(w2)`（他根）、分支内调用后外层用。
- **零回归**：R34→R35：R32/R31 gate、R24–R33 gate 集合、P35a–P35j 全部探针、`ir-p36a-*`、`ir-p36b-*`（mustverify/closure-fn*/c23*/mc*）**全 0 diff**；闭包允例保持允（只读/共享借用后外层用、`sa.w` 兄弟/`arr` 不相交）。
- **对齐**：闭包内同体重复移动（`vec_push(vv,sa.w); o2.w=sa.w`；`let a=sa.w.inner; let b=sa.w.inner`；`take_wn(...)+take_wn(...)`；`take_w2(sa.w)+take_w2(sa.w)`）→ Man 拒/Rust E0382；只读闭包两次调用、共享借用闭包两次调用、单次 move 调用、`let g=f; g()`（仅调 g）→ Man 允/Rust 允（对齐）；`let g=f; f()` → Man 允/Rust E0382（FN-2 族；运行时安全）。
- **H7/H8 复核（FN-DIFF；同 C23 类）**：`let f=|| take_wn(sa.w.inner); f(); sa.w=W2(fresh)`（H7）/`sa.w.inner=Wn(fresh)`（H8）→ Man 允/Rust E0499；闭包 FnOnce 调用后 env 已消耗、重初始化 fresh 对无重叠→**未见真实别名**；归 A32 FN-DIFF（D329/D330 先例接受文档化、不修；不写成已验证）。
- **结论**：A29 修复独立确认；无回归；verify R35 报告已现（待核）；R35 未 clean（P36b 波次）。

### 10.2 【FN-2 新确认】FnOnce 闭包重复调用/闭包复制 → 真实运行时别名（IR-83 同族；预存 R24–R35；D332；必修 R36/P36c）

- **Man 侧（R35 构建 `d07cb22b`；`%TEMP%\ir-p36b-r35rt`；`lanc --run`）**：
  - `rt_dc_push`：`let f = || -> i64 { vec_push(vv, sa.w); return 0i64 }; f(); f();` → **`--check` 0、`--run` exit 0**；输出 **`a0=33 a1=33 b1=99`**：`vv[0]`、`vv[1]` 是两份 `W2`（同一 `&mut Pair p16`）；`vv[0].inner.r.a=99` 后 `vv[1].inner.r.a` 变 99 → **两个独占别名同时可达**；Rust 等价 **E0382**（`use of moved value: f`）。
  - `rt_dc_copy`：`let g=f; f(); g();` → 同样 `a0=33 a1=33 b1=99`；Rust **E0382**。
  - 单次调用 `rt_single_push`：`a0=33 b0=99`（正常；Rust 允）；`f=|| take_w2(sa.w); f(); f()` 允（Rust E0382；无持久别名）；`let g=f; f()`/`f(); let g=f; g()` 允（Rust E0382；运行时安全）；`let g=f; g()` 允/Rust 允（对齐）；只读/共享借用闭包两次调用允/Rust Fn 允（对齐）；两个闭包移同字段拒/Rust E0382（对齐）；闭包内同体重复移动拒/Rust E0382（对齐）。
  - **历史**：`rt_dc_push`/`dc_push_runtime` 在 **R24/R25/R26/R27/R28/R29/R30/R31/R32/R34/R35 构建均 0（预存；非 R35 回归）**。
- **根因**：闭包调用不消费闭包、闭包变量可复制（`let g=f` 复制闭包/env）；闭包体按值移动 env 字段（R35 只把该移动回写外层 moved 状态），重复调用/复制→同一含 `&mut` 字段被重复移出→两份 `&mut` 别名（可同时放入容器/字段并分别访问/写）。R35 报告称“闭包为 FnOnce、调用后 env 已移出”，但检查器未强制 FnOnce 线性。
- **性质/定级**：**真实运行时别名/unsoundness**（非 Rust 保守差异、非 FP）；属 **IR-83** 同族 aliasing（Lead D332：不新开 IR/P0 族；IR-83 OPEN；P0 不 waiver）；**必修 R36 或 P36c**；修好+CI 前不 clean。
- **修复建议（供 R36/P36c）**：闭包值线性化——①调用闭包后标记该闭包已消费，再调用拒；②`let g=f` 等闭包赋值按移动处理并标记 f 已移（闭包不可 Copy），再使用 f/调 f 拒；③`f()` 后再 `let g=f`/`g()` 拒；④回归：单次 move 闭包允、只读/共享闭包多次调用允、`let g=f; g()` 允（Rust move 允）、两闭包移同字段拒、闭包内同体重复移动拒；复测 `rt_dc_push`/`rt_dc_copy` 应拒（不再输出 a1=33/b1=99）。
- **矩阵计数更新**：FN-1（A26）FIXED R34；**FN-2 新增（open；R35–；IR-83 同族；必修）**；D325 族 A29 FIXED R35；FN-DIFF C23/C23b/A32（H7/H8）接受；FP 冻结不变；**D332：R34 起 FN=0 更正为 FN=2 族（R34 后新确认 FN-2）**；不写成已验证；IR-83 OPEN。
- **R36 状态**：R36 报告（`92fdbcb6`）波末初稿；全量门 16:01:20 启动（R35 树 `d07cb22b`；本 FN-2 不在 R36 代码内，16:03 发现）；CI 仍 D321 账单阻塞；P36b 不 clean（门/CI/verify/FN-2 必修未清）；P36a 待 R32 CI；verify R35/R36 待；R37–R40 待。

## 11. 2E：R37 FN-2 修复独立复核 + **A40 族（if/else、提前返回）保守 FP 扩展**（2026-12-27 16:2x–16:4x；D339）

### 11.1 R37 修复复核（`1fa3347d`；D332/D333 FN-2；closure consumption/linearization）

- **构建**：`ir-p34-r37-target`（worktree `1fa3347d`；exit 0）；R35 构建对照；Rust 1.100.1。
- **FN-2 修复确认（全部旧 FN 例 R35→R37 0→1）**：`ir-p36b-r35rt`：`rt_dc_push`、`rt_dc_copy` 0→1（R37 `--check`=1、`--run`=1 拒；不再输出 `a1=33/b1=99`）；`ir-p36b-r35dc`：`dc_wn_twice`/`dc_w_twice`/`dc_bump_twice`/`dc_push_twice` 0→1；`ir-p36b-r35dc2`：`dc_copy_closure`/`dc_push_runtime` 0→1；`ir-p36b-r36fn`：`dc_g_then_f`/`dc_f_then_g_call` 0→1；`ir-p36b-r35`：`r35_call_twice` 0→1；R37 探针 N1/N2/N6/N8/N12/N14/N9/L1–L4/L7 0→1；**`let g=f; let h=g; h()`、`let g=f; g()`、单次 move、只读/共享两次、`if` 单分支一次、`loop { f(); break }`、`while { f(); break }`、`while f()>0 { break }`、`if f()>0`、短路、format/tuple 单次调用均保持允（Rust 允，对齐）**；`if c { f() }` + 早返回等 2 次静态使用见 §11.2（FP）。
- **闭包体 Let 绑定移动已覆盖**：`let h: Wn = sa.w.inner` / `let x: W2 = sa.w` / tuple / O2 / format / if 条件 / 一元 的两次调用全部 0→1 拒（`closure_capture_moves` 覆盖 Let）；**未发现 R37 新 FN**。
- **零回归**：R35→R37：R24–R36 gate/旧探针、P35a–j、ir-p36a/b 全部 0 diff（除上述 FN-2 例 0→1 与 r37 例）；R35/R34/d325 探针 0 diff；闭包 FP 允许例（R31/R32 不相交捕获/移出等）保持允。
- **运行时复核**：`rt_single_push` R37 允并 `--run` 正常（a0=33 b0=99；单次消费安全）；`read_only_loop`（只读闭包循环调用）`--run` 正常；`rt_dc_push`/`rt_dc_copy` 编译期拒（不再产生别名）。
- **计数**：R37 borrow 166/测试 1898；R37 未 clean（CI 账单；P36c 波次门/CI 在 R40）；verify R37 待补；R38 WIP（16:29 观察 check.rs+borrow_soundness.rs 已改）。

### 11.2 【A40 族；FP 扩展；非 FN】闭包“静态使用次数 >1”但路径互斥（Rust 允；Man 拒；安全）

| 模式（Rust 2021） | Man R37 | Rust | 判定 |
|---|---|---|---|
| `if c { f() } else { f() }`（每分支各一次） | 拒 | 允 | **FP（A40 已记；保守）** |
| **`if c { let q=f(); return q } let y=f(); return y`（提前返回守卫）** | 拒 | **允** | **FP（A40 族；新扩展；Rust 路径敏感；常见守卫写法）** |
| `if c { return f() } return f()` | 拒 | 允 | **FP（A40 族）** |
| `if c { return f() } else { return f() }` | 拒 | 允 | **FP（A40 族）** |
| `if c { let g=f; g() } else { f() }`；`if c { z=f() } else { z=f() }` | 拒 | 允 | **FP（A40 族）** |
| `if c { let g=f; return g() } return f()` | 拒 | 允 | **FP（A40 族）** |
| `if c { break; f() }`（不可达调用）、`loop { break; f() }` | 拒（若在循环） | 允 | FP（死代码/低价值；未单列） |
| `if c { f() } else { z=1 }`；`if c { f() }`；`if f()>0`；`if c>0 || f()>0`；`f()` 单次；`format`/tuple 单次调用；`if c { z=f(); return z } return 0` | 允 | 允 | 对齐 |
| `f()+f()`；同分支两次调用；`let g=f; let h=g; g()`；`let g=f; g(); f()`；`if c { f() }` 后无其它使用 | 拒 | E0382 | 对齐 |

- **性质**：安全（不会产生别名）；仅静态使用计数（>1）未做路径敏感；Rust 按 CFG 判定互斥分支允许；Man 保守拒。**非 FN/P0**；归 **A40 族 FP（冻结候选→R41+，或 R38–R39 若做路径敏感可收）**；**不写成已验证**。
- **R38 观察**：R38 WIP 已改 `check.rs`+`borrow_soundness.rs`（16:29）；若 R38 收 A40/提前返回 FP，我按 R38 构建复测上述 6 例；若冻结则记录。
- **证据**：`%TEMP%\ir-p36c-r37*`（Man/Rust 对照）；Rust：if/else both、early-return guard/both、if/else ret、branch alias 均 rc=0；loop_break/while_break/while_cond/if_cond/short-circuit/alias_chain/read_only 均 rc=0；loop_cond_break/two_uses/alias_g 为 E0382。

## 12. 2F：R38 嵌套 Fn-2 复核 + **残留 FN（FnA 内层两次 / FnB 别名链后嵌套；真实运行时别名；R37–R38 预存）**（2026-12-27 16:37–16:4x；R39 WIP）

### 12.1 R38 修复复核（`701adcfa`；A43 嵌套 Fn-2；`closure_body_uses_caps`+不动点）

- **构建**：`ir-p34-r38-target`（worktree `701adcfa`；exit 0）；R37 对照；Rust 1.100.1。
- **A43 修复确认**：R37→R38 仅 `K1_nested_g_twice`/`K2_nested_g_twice2`/`K5_nested_h_and_g`/`K8_deep_nested`/`K10_nested_move_x` 0→1（R38 探针 13；其余 8 不变；其中 K6/K7/K12/K13 在 R37 已拒）；K3/K4/K9/K11 保持允；R37/R34/R35/d325 探针 0 diff；`ir-p36b-r35rt/r35dc/r35dc2/r36fn`、`ir-p36c-r37/r37b` 全 0 diff（零回归）；FN-2 直接例保持拒。
- **R38 计数**：borrow 167/测试 1899；R38 未 clean（CI 账单；P36c 波次门/CI 在 R40）；R39 WIP（16:38 观察 check.rs 已改）。
- **A43 根因/修**：R37 只标记“体按值移出含 &mut 聚合字段”的闭包可消费；g=||f() 未传递 → R38 `closure_body_uses_caps` 收集体使用 cap + 不动点，g/h/move-x 均可消费；外层使用计数 >1/循环拒。

### 12.2 【新确认 FN；A43 同族；IR-83 同族；真实运行时别名；预存 R37–R38；R39/R40 必修】R38 仍残留

- **FnA（外层闭包内同一可消费内层闭包调用两次；单次外调用）**：
  - `let f = || -> i64 { vec_push(vv, sa.w); return 1i64 }; let g = || -> i64 { let a: i64 = f(); let b: i64 = f(); return a + b }; g()` → Man R38 `--check` 0、`--run` 输出 **`a0=33 a1=33 b1=99`**（`vv[0]`/`vv[1]` 两份 W2 指向同一 `&mut Pair p16`；写 vv[0] 后 vv[1] 可见）；Rust **E0382**（`use of moved value: f`，g 体内 f 第二次使用）。
  - `take_w2(sa.w)` 版本（`g=|| { let a=f(); let b=f(); a+b }`）：Man 允 / Rust E0382。
  - **根因**：R38 `closure_body_uses_caps` 只收集“用到哪些 cap”，**未对闭包体内可消费 cap 的使用计数**；R37 的使用计数只在主函数语句层。
- **FnB（闭包别名链后嵌套）**：
  - `let f = || -> i64 { vec_push(vv, sa.w); return 1i64 }; let g = || -> i64 { return f() }; let x = g; let h = || -> i64 { return x() }; h(); h();` → Man 允、`--run` **`a0=33 a1=33 b1=99`**；Rust **E0382**（`use of moved value: h`）。
  - 三层别名链 `x=g; y=x; h=|| y(); h(); h()` 允（Rust E0382）；`h(); x()` 允（Rust E0382）；`let x=g; h=|| x(); h()`（单次）允/Rust 允；`h(); g()` 拒/Rust E0382（对齐）。
  - **根因**：R38 不动点未把“别名 x（g 的可消费别名）→ 其后嵌套 h”传播为可消费；单层直接 `x=f; g=||x(); g(); g()` 已拒，K5/K8 直接嵌套已拒，别名+嵌套组合漏。
- **历史**：FnA/FnB 在 **R37/R38 构建均 0（R37 已存在；R38 未覆盖）**；非 R38 回归；预存 R37–R38（更早 R24–R36 无消费检查亦允）。
- **定级**：**FN（IR-83 同族 aliasing；真实运行时别名；非新 IR/P0 族）**；R38 报告“FN-OPEN 0”需更正（R37「FN=0」→ R38 后又发现 FnA/FnB；R39 修后复测）；**必修 R39/R40**；修建议：①闭包体内对可消费 cap 使用计数 >1/循环→拒；②可消费别名传播与嵌套不动点合并迭代至不动点（覆盖 x=g; h=||x()）；③回归 K1–K13、FnA/FnB 拒、chain2_once/chain3_once 允、R37 直接 FN-2 保持拒；复测 `fn2_*_runtime` 应拒（不再 a1=33/b1=99）。
- **R39 观察**：R39 WIP 已改 check.rs（16:38）；待落地复测 FnA/FnB + K1–K13 + R37/R38 全探针 + Rust 对照；R38 未 clean；P36c/R40 final 待。

## 13. 2G：R39 FnA/FnB 修复独立复核 + A47/A40 族 FP（2026-12-27 16:47–17:0x；R40 final 门运行中）

### 13.1 R39 修复复核（`da7e29f5`；D344/D345 FnA/FnB；闭包体内可消费 cap 计数 + 别名/嵌套合并不动点）

- **构建**：`ir-p34-r39b-target`（worktree `da7e29f5`；exit 0）；R38 对照；Rust 1.100.1。
- **FnA/FnB 修复确认（R38→R39 0→1）**：FnA 内层两次单外调用（`n_inner_twice_one_call`、`fn_inner_twice_simple`、`fn2_inner_twice_runtime/simple`、`probes/r39 FnA_vecpush_inner_twice`）；FnB 别名链后嵌套（`n_alias_chain_twice`、`fn_alias_chain_simple/runtime`、`fn2_chain2_runtime`、`fn2_chain3_twice`、`probes/r39 FnB_alias_chain_take/vecpush/three_alias/h_then_x_ok`）；`fn2_chain2_hx`（`h(); x()`）0→1；R39 探针 P1/P2/P5/P6/P7 0→1；**`--run` 复测 FnA/FnB 均 `--check`=1（不再运行、不再输出 `a0=33 a1=33 b1=99`）**。
- **自建边界**：拒——`chain4_twice`、`alias_then_inner_twice`、`readonly_inner_twice_outer_once`（A47 FP）、`inner_if_else_in_outer`（A40 FP）、`nested_break_loop_inner` 允、`nested_loop_break_inner` 允、`alias_outside_twice`、`h_uses_inner_twice`、`outer_alias_twice`、`inner_x_twice_outer_once`、`two_roots_outer_twice`；允——`chain2_once`、`chain3_once`、`chain4_once`、`alias_then_nest`、`readonly_inner_one_outer_twice`、`nested_break_loop_inner`、`nested_loop_break_inner`、`two_roots_once`、`loop_inner_break_outer`、`K3/K4/K9/K11`；Rust 对照全部一致（除 A47/A40 FP）。
- **零回归**：R38→R39：`ir-p36b-r35rt`/`ir-p36c-r37/r37b`/`probes/r37`/`probes/r38` 全 0 diff；仅 FnA/FnB/别名链/P1/P2/P5/P6/P7 等预期 0→1；R24–R38 gate/旧探针保持（与 R38 一致）。R39 borrow 168/测试 1900。
- **R39 未 clean**（CI 账单；P36c 波次门/CI 于 R40）；R40 final 门 16:47:44 启动（R39 树）；`b9-r40-p36-final` 初稿 `545d8bff`；回填/CI/verify 待。

### 13.2 【A47 新 FP；非 FN】只读内层闭包在单次外调用中用两次（Rust 允；Man 拒；安全）

- `let f=|| -> i64 { return sa.w.inner.r.a }; let g=|| -> i64 { let a=f(); let b=f(); a+b }; g()` → Man R39 **拒** / Rust **允**（只读闭包 Fn 可多次调用）；R39 报告 A47；**非 FN（安全；保守）**；归 A40 族 FP 冻结候选（只读内层两次；→R41+）；不写成已验证。
- **A40 族（已冻结）**：`inner_if_else_in_outer`（`if c { return f() } let b=f(); b`）→ Man 拒 / Rust 允；`if/else` 各一次、提前返回守卫等（§11.2）同；安全；冻结。
- **对齐**：`nested_loop_break_inner`（while/return 无回边）Man 允/Rust 允；`nested_loop_break_inner`（loop{call;break}）Man 允/Rust 允；`two_roots_once` Man 允/Rust 允；`readonly_inner_one_outer_twice` Man 允/Rust 允；`chain2_once`/`chain3_once`/`chain4_once` Man 允/Rust 允；`alias_outside_twice`/`h_uses_inner_twice`/`outer_alias_twice`/`inner_x_twice_outer_once`/`two_roots_outer_twice` Man 拒/Rust E0382。
- **R39 起 FN=0（按我探针；+ A40/A47 FP；FN-DIFF C23/C23b/H7/H8 接受）**；R40 final 门/CI/verify 待；IR-83 OPEN；不写成已验证。
