# B9-R23（IR-83 残留 5/5 收口——元素来源→字段/元素目标/return + 调用实参移动 + 条件/循环重初始化；P35b A/B；P35=B9 R21–R30）——2026-12-27

> **状态**：实现/测试完成；门/CI 回填 §6；**D285：B9-R22 收口 22/40（`57d4ac22`/回填 `9bc74c9f`；门 850.7s/1884 PASS；CI `52032601148` success 4/4 attempt1；borrow 152；测试 1884；IR-83 残留 2/5 + `sa.w=w`/`sa.arr[0]=w`/`sa.w.inner=w` 已修；更正 R22 报告残留②；P35b 新 FN A/B→R23+；IR-83 保持 OPEN、不新开 IR；R22 未 clean）**；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；**B9 22/40；B9-R23 WIP→本报告收口**；**P35=B9 R21–R30（R21 完成/clean；R22 完成；R23 本轮；R24–R30 待）**；**B9-R23 未 clean/未独立复核**；**P35b 报告/verify R22 待**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS**；**P34=B9 R11–R20 收口 10/10（终稿 `c2c632e2`；verify 354 checks）**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；D179/D180；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs`（`check_aggregate_move_uses` 扩展） + `crates/lanc/tests/borrow_soundness.rs`；测试 **1884→1885**；`borrow_soundness` 152→**153**；`checks` 406 不变；诊断码 102。

## 1. 背景（B9-R23；基线 B9-R22 `57d4ac22`；P35b 复核）
- **IR-83 残留（P35b 实测）**：① 元素来源 → 字段/元素目标（`sa.w = sa.arr[0]`、`sa.arr[0] = sa.arr[1]`、跨局部同族；rustc **E0508**；R20–R22 均允）；③ 同族元素→元素目标。
- **P35b 新 FN（报告未列；IR-83 同族；R22 仍允；Rust 拒）**：
  - **A. 调用实参移动未跟踪**：`take_w2(w2); w2.inner.r.bump(1)`、`let z=take_w2(w2); w2.inner.r.a`、（Rust E0382）→ R22 允；归因：`check_aggregate_move_uses` 仅从 `Rvalue::Use`/`Aggregate` 字段记 moved，`Rvalue::Call` 实参只在「使用」侧检查。
  - **B. 条件/循环重初始化清 moved 过宽**：`let h: W2=w2; if c==1 { w2=W2(…) } w2.inner.r.bump(1)`、`while c==1 { w2=W2(…); c=0 } w2…` → R22 允（Rust E0382；if/while 可能不执行，w2 仍为已移动）；归因：线性扫描对任何 `tgt_bare` 重初始化 `moved.remove(&tgt)`，无路径敏感。
- **R22 报告残留②更正**：P35b 实测 R22 已拒 `sa.w = w`（W2）/`sa.arr[0] = w`/`sa.w.inner = w`（Wn）源再用——R22 报告 §4「字段目标 ← 裸局部 `o.w = w` 残留」过保守；R23 报告与 P-275 更正（② 实为 R22 已收口）。
- **R22 之后仍残留（→R23）**：仅 ①③ 元素来源 → 字段/元素目标/return + A/B。

## 2. 修（`crates/l-borrow/src/check.rs` R23；`check_aggregate_move_uses` 内扩展）
- **①③ 元素来源 → 字段/元素目标/return**：
  - `Rvalue::Use(src)`：源含 `Index` 投影、源根为含 `&mut` 用户局部聚合、目标为**投影**（字段/元素）、非闭包 env → 拒「不能从元素按值移出含 `&mut` 的聚合（`…`）到字段/元素目标：数组/容器元素不可移出（rustc E0508/E0507）」；
  - `Terminator::Return`：返回值地点含 `Index` 投影、根为含 `&mut` 用户局部聚合 → 拒同族消息（`return sa.arr[0]`）。
  - 具名局部目标仍由 R21 拦、实参/聚合字段由 R21 ① 拦；字段到字段移动（`o.w = sa.w`、`sa.a = sb.a`）保持允（既有重挂）。
- **P35b A（调用实参移动）**：`Rvalue::Call { args, .. }` 实参为裸局部**值聚合**（结构/元组/数组/枚举含 `&mut`，`is_agg_val`；**不含裸 `&mut` 引用**——调用实参的 `&mut` 引用是隐式重借用，既有 `g(q); g(q)` 保持）→ 记源 moved；随后使用/再移动源 → 拒（E0382）。
- **P35b B（条件/循环重初始化）**：仅**入口块**（`bi == 0`，直线代码）的裸局部重初始化才 `moved.remove`；条件/循环块中的重初始化可能不执行 → 不清除（后续使用仍拒）。
- 保持：R22 裸局部移动/字段/元素目标裸局部源；R21 投影复制拒与 4 保守 FP；闭包 env 捕获/闭包值；R7–R22 全部保持；IR-83 不关闭；不新开 IR；诊断码 102；`checks` 406。

## 3. 行为（实测；rustc 1.100.1）
| 用例 | R23 前 | R23 后 | rustc |
|---|---|---|---|
| `o.w = sa.arr[0]`；`ow.w = sa.arr[0].inner`；`aw[0] = sa.arr[0].inner`；`a[0] = sa.arr[0]`；`return sa.arr[0]` | 允（FN） | **拒**（元素不可移出） | E0508/E0507 |
| `let z=take_w2(w2); w2.inner.r.a`；`take_w2(w2); … w2…`；`let z=take_w2(w2); let h: W2=w2` | 允（FN） | **拒**（使用/再次移动已移动源） | E0382 |
| `let h=w2; if c==1 { w2=W2(..) } w2.inner.r.bump(1)`；`while c==1 { w2=W2(..); c=0 } w2…` | 允（FN） | **拒** | E0382 |
| `let z=take_w2(w2); return z`（合法调用移动）；`let h=w2; w2=W2(..); w2.inner.r.bump(1)`（入口块重初始化）；`o.w=sa.w`；`o.w=w2; o.w.inner.r.bump(1)` | 允 | **保持允** | 允 |
| `sa.w=w` / `sa.arr[0]=w` / `sa.w.inner=w` 源再用（R22）；`let h: W2=w2; …w2…`；`take_val(sa.arr[0].inner)`；`let h=sa.arr[0]`（R21） | 拒 | 保持拒 | E0382/E0508 |
| 闭包 env 捕获/闭包值/字段到字段移动/`O12(w)`/`O94(w)`；R7–R22 全部 | — | 保持一致 | — |

## 4. 边界（诚实）
- **R23 收口（IR-83 残留 5/5 + P35b A/B；IR-83 仍 OPEN，不关闭）**：① 元素来源→字段/元素目标/return；② 调用实参移动；③ 条件/循环重初始化。
- **仍为保守 FP（→R24+）**：
  - **分支/循环路径不敏感**：`if c { let h=w2; z=h.inner.r.a } else { z=w2.inner.r.bump(1) }`（互斥路径）→ R23 仍拒（Rust 允）；`if c { let h=w2 }` 后 join 使用按保守拒；块序不同可能允/拒不一致；
  - **入口块外重初始化**：`loop { w2=W2(..); break } w2…` 等确定执行但非入口块的重初始化 → 保守拒；
  - **R21 4 FP 保持**：`sa.w.inner`/`sa.w`/`w2.inner`/`let h=t.0`（合法局部部分移动转拒）；`let h: Wn=w` 已允（R22）。
- **其他未纳入**：经 `VecPush`/`VecSet`/`HashMapInsert` 等容器 API 的移动未跟踪（`v.push(w2)` 等；GAP-03 余项）；函数返回值 `return w2`（裸局部，已移动）由 R22 moved 守卫拒；`return sa.arr[0]` 已由 R23 拦；`o.w = w2`（裸局部→字段）已由 R22 收口。
- 无其它新 FP/FN；R7–R22 全部保持；`borrow_soundness` 153/153；`checks` 406；17 套件全绿；R-12 11/11；示例 19 正确。

## 5. 测试
- 新增 `aggregate_move_call_arg_and_reinit_rejected_r23`（**5 允 + 8 拒**）：允合法调用实参移动、入口块重初始化、字段到字段移动、字段目标裸局部移动、经 `&mut Vec<i64>` 的下标读写（`sort_heap` 真实负载；门尝试1 暴露后补）；拒调用实参移动后源再用/再移动、if/while 重初始化后源再用、元素来源→字段（W2/Wn）/元素（Wn/W2）目标。
- R7–R22 测试保持；新增仅本测试。
- `borrow_soundness` 152→**153**；总测试 1884→**1885**（1889/6/1883/1885）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 153/153；`l-borrow` 6/6；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 153/checks 406）。
- 门尝试1 失败与修：见 §6（`sort_heap` 误伤；按来源地点类型判定；`sort_heap --check` 0、`real_bench` 通过）。
- 探针：`%TEMP%\b9r23-probe`（R23/A23 系列：字段/元素目标、调用实参、if/while/入口重初始化、元素来源 W2/Wn）；rustc 对照（R22 探针：`copy_elem_unused`/`copy_local_array_elem` E0508；`copy_local_w2_alias` E0382；`copy_field_unused`/`copy_w2_field_unused`/`copy_tuple_move`/`aggregate_arg_bare` exit 0）。

## 6. 全量门/CI（回填）
- 全量门尝试1：**门尝试1 失败（`650a1863`；679.5s；exit 1；1401 通过/1 失败/5 ignored；`QUALITY GATE FAILED`）：`real_bench::real_workloads_match_expected_checksums_and_c_baseline`——`sort_heap` `--check` 新报 E-BORROW-CONFLICT「不能从元素按值移出含 `&mut` 的聚合（`v.*.ptr.*[…]`）到字段/元素目标」；根因：R23 元素来源规则用**根局部类型**判 `is_agg_mut`（`v: &mut Vec<i64>` 为真）误伤 `v[i]` 标量读写（真实负载 `sort_heap`/`v[i]`）；修：改按**来源地点类型** `place_ty_of(f, src)` 判 `is_agg_val`（`v[i]` 为 i64→不拒；`sa.arr[0]` 为 W2→仍拒）；`return` 同改；加 allow 用例 `b9r23_vec_i64_index_allowed`（`vec_push`/`v[0]` 读/`v[0]=v[1]`/`v[0]`）；`sort_heap --check` exit 0、`real_bench` 通过；borrow 153 保持；R23 测试 5 允+8 拒；**门尝试2 重跑**。**
- 全量门尝试2：**通过：尝试2 `09:18:09–09:33:18`（905.1s ≈15.1min；exit 0；1885 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；contract-all warn=2（0 fail；诊断码 102/属性/关键字/CLI PASS；docs/格式 Step PASS）；孤儿 0）**；开跑 HEAD `622dd121`；门期间无新提交（HEAD 保持 `622dd121`）；B9-R23 只跑 CI。
- CI：**`622dd121` CI run `52037024022` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`；attempt1）**；release 未触发；**B9-R23 CI/回填完成**；尝试1 `650a1863` CI `52035541707` = failure（与门尝试1 `real_bench` `sort_heap` 失败一致；已修）；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **IR-83 [P0] OPEN（D282；v56 83/OPEN 8：P0 4 IR-01/02/03/83；P2 4；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；closed 67；P0 45/41 闭；不变；不关闭、不新开 IR）**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS**；**P34=B9 R11–R20 收口 10/10（终稿 `c2c632e2`；verify 354 checks；R20 clean）**；**P35=B9 R21–R30（R21 完成/clean；R22 完成；R23 本轮；R24–R30 待；P35b/verify R22 待）**；**array X3/X4 已收口（R7）；动态下标 RB4 已收口（R8）；字段读下标无关根放行（R9）；无关根实参 R10 已修；死亡借用根 R11 已修；活跃共享借用 R12 已修；Vec 共享+读 R13 已修；结构兄弟字段 R14 已修；同字段名跨数组字段 R15 已修；Vec 死亡可变持有者 R16 已修；字段引用链兄弟区 `&mut` R17 已修；嵌套兄弟字段 R18 已修；下标后嵌套兄弟字段 `&mut` R19 已修；深层兄弟/写兄弟矩阵锁定 R20；含 `&mut` 嵌套聚合复制出地点 R21 保守部分收口（IR-83 OPEN）；裸局部聚合移出后源再用 R22 收口；元素来源→字段/元素目标 + 调用实参移动 + 条件/循环重初始化 R23 收口（IR-83 残留 5/5；仍 OPEN）**；**B8/P32 归档（R22–R29；R30–R31 未跑）**；B8 归档 29/40；B7 归档 29/40；**B9 23/40**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；无发布；L2。

## 7. 边界（诚实）
- **P35c 补记（D287；R24 收口）**：R23 报告 §4「其他未纳入」未列 C——**元素目标 ← 字段来源（同局部，源再用）**：`sa.arr[0] = sa.w; …; sa.w.inner.r.bump(1)` R22/R23 均允（FN；rustc E0382）；R24 以字段路径跟踪 + CFG may-moved 收口（详见 `b9-r24-path-sensitive-field-move-2026-12-27.md`）。R23 的「残留 5/5」不含 C，故实际残留 6/6；R24 收 C + 路径 FP。
- **R23 性质**：IR-83 残留 5/5 + P35b A/B 收口（保守方向）；**IR-83 保持 OPEN（未关闭；Lead/verify 决定关闭）**；分支/循环路径不敏感 FP 与 R21 4 FP 保持 → R24+；容器 API 移动未跟踪（R24+）；不自行关闭 IR、不新开 IR、不宣称 v57；不重开 verify/P34；不代签；**更正 R22 报告残留②**（P35b 实测 R22 已收口字段/元素目标裸局部源）。
- R7–R22 全部保持；`borrow_soundness` 153/153；`checks` 406；R-12 11/11；示例 19 正确；clippy 通过；evidence OK（B2 153/checks 406）。
- IR-78/IR-79/IR-80/IR-81/IR-82 保持 CLOSED_BY_REVIEW（不重开）；S7 保持允；R25–R29 保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R23 未 clean/未独立复核**（尝试2 `622dd121` 门 905.1s/1885/CI `52037024022` success/回填）；**IR-83 保持 OPEN（D282/D286；未关闭）**；**P35=B9 R21–R30（R21/R22 完成/clean；R23 完成；R24–R30 待；P35 复核/终稿待）**；**B9-R24–R40 待**。

## Lead correction（D287；P35c/R23 复核）

- **残留“5/5”应补 C → 6/6**：P35c 发现新残留 **C. 元素目标 ← 字段来源（同局部源再用）**：`sa.arr[0] = sa.w; …; sa.w.inner.r.bump(1)` → R22/R23 仍允；Rust **E0382**；R23 ① 只拒 Index 来源→投影目标，字段来源→元素目标未覆盖。源不用 `sa.arr[0]=sa.w` R22/R23 允（Rust 允）；`sa.arr[0]=sa.w.inner`、跨局部 `sa.arr[0]=sb.w` 已拒（不对称）。**C→R24+；IR-83 保持 OPEN、不新开 IR**。
- **R23 已修**：①③ 元素来源→字段/元素目标（5 例 R22 0→R23 1）；P35b A 调用实参移动（3 例 0→1；E0382）；P35b B if/while 重初始化（3 例 0→1；E0382）；`sort_heap --check` 0；`real_bench` 定向通过；`b9r23_vec_i64_index_allowed` 允许。
- **FP（→R24+）**：入口块外重初始化 `if/else`、`if` 后、`loop {…break}`、`{…}` 后 `w2…` R23 拒/Rust 允；分支移出/else 用（含 call 移动）R23 拒/Rust 允；R21 4 FP 保持；既存小 FP `return t.0`、`fn f(w: W2) W2 { return w }` 被拒（Rust 允）。
- **R23 未 clean**（P35c 报告/verify R23 待）；R24+ 覆盖 C + 入口块重初始化/路径敏感 + 容器 API 移动 + FP；v56 不变。

## Lead correction 2（D289；verify R23 `18a2c67c`）

- **R23 clean 由 Lead 记**：verify R23 18a2c67c 通过（28 探针×R22/R23=56/56；Rust 28=13+15）；门/CI 尝试1失败→修复→尝试2 通过；borrow 153；R-12 11/11；`real_bench` 定向复跑通过。
- **新确认 FN（→R25+）**：**容器 API 移动未跟踪**——`vec_push(vv,w2); w2` 源再用 R23 仍允（Rust E0382；合法 `vec_push`+读 `vv[0]` 允）；R24 报告 ack；容器 API（VecPush/VecSet/HashMapInsert 等）→R25+。
- **P35c 更正核实**：`sa.arr[0]=sa.w.inner` 系类型不匹配；干净 `aw[0]=sa.w.inner` 允；跨局部 `sa.arr[0]=sb.w` 源不用允、源再用拒；**C 仅同局部**；残留 5/5→6/6。
- **R24 进展**：`7948b14d` 覆盖 C + CFG 路径敏感；R24 未 clean/门/CI 待；ir-83 保持 OPEN；v56 不变。
