# B9-R26（R21 ① 实参/聚合字段部分移动 FP 修复 + P35e A–E 容器 API 字段/元素来源移动；P35=B9 R21–R30）——2026-12-27

> **状态**：实现/测试完成；门/CI 回填 §6；**D296：P35e 复核 `c91b5f27`（R25 保守部分收口通过；R21 4 FP/a/b/c/裸局部容器 API 修复；新残留 FN A–E 容器 API 字段/元素来源实参未跟踪→R26+；R21 ① 实参投影 FP 保持→R26+；`return t.0`/`return w` GAP 非 FN）**；**D294：R25 收口 25/40（`c91b5f27`/回填 `5325e630`；门 820.3s/1887；CI `52043234024` success 4/4；borrow 155；R25 未 clean；P35e/verify R25 待）**；**D293：状态文件瘦身（AGENTS 9.1KB/HANDOFF 4.2KB/manifest 8.2KB；历史留 19/台账/`Man大文件\\token-slim-2026-12-27\\`）；加速规则（门前预检、门/CI 并行、复核每 2 轮批次、同族 IR-83 直记）**；**D292：R24 clean**；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；**B9 25/40；B9-R26 WIP→本报告收口**；**P35=B9 R21–R30（R21–R24 clean；R25 完成待核；R26 本轮；R27–R30 待）**；**B9-R26 未 clean/未独立复核**；**P35e/verify R25 待**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS**；**P34=B9 R11–R20 收口 10/10（终稿 `c2c632e2`；verify 354 checks）**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；D179/D180；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs`（R21 ① 仅拒元素/解引用来源；字段移动扩展到 Call 实参/Aggregate 字段/容器 value 字段链；容器元素/解引用来源拒；同语句重复移动拒）+ `crates/lanc/tests/borrow_soundness.rs`（新 R26 测试）；测试 **1887→1888**；`borrow_soundness` 155→**156**；`checks` 406 不变；诊断码 102。

## 1. 背景（B9-R26；基线 B9-R25 `c91b5f27`；P35e 复核）
- **P35e 新残留 FN A–E（IR-83 同族；R25 仍允；Rust 拒；→R26+）**：**容器 API 字段/元素来源实参未跟踪**——
  - (A) `vec_push(vv, sa.w); …; sa.w…` → Rust **E0382**；
  - (B) `vec_push(vv, sa.w.inner)`（`Vec<Wn>`）后 `sa.w.inner` 再用 → **E0382**；
  - (C) `vec_push(vv, sa.arr[0])` → Rust **E0508**（元素不可移出；源不用也拒）；
  - (D) `vec_set(vv, 0, sa.w); …; sa.w…` → **E0382**；
  - (E) `vec_insert(vv, 0, sa.w); …; sa.w…` → **E0382**。
  R25 容器 API 仅跟踪**裸局部**值聚合；根因：字段/元素来源实参未跟踪；R21 ① 不覆盖容器内建调用。源不用时字段来源 `vec_push(vv, sa.w)`/`vec_push(vv, sa.w.inner)` 允（Rust 允）。
- **R21 ① 实参/聚合字段投影来源 FP（P35e 保持）**：`take_wn(sa.w.inner)`、`(sa.w.inner, 5)`、`O2(sa.w)`、`take_w2(t.0)` 等字段/元组部分移动（源此后不用）R25 仍拒（rustc 允：移动）；`take_val(sa.arr[0].inner)` 为 Rust E0508=正确拒。
- **`return t.0`/`return w`**：系「函数不能返回引用（v1 无生命周期）」GAP（非本轮 FN；见 §4）。

## 2. 修（`crates/l-borrow/src/check.rs` R26）
- **R21 ① 收窄**：`check_mut_ref_copy_out` ① 仅对**元素/解引用**投影来源（`Index`/`Deref`）拒（`take_val(sa.arr[0].inner)`、`O2(sa.arr[0])`、`take_w2(*r)` → E0508/E0507）；**字段/元组**来源（`take_val(sa.w.inner)`、`O2(sa.w)`、`take_w2(t.0)`、`(sa.w, 5i64)`）改由字段路径跟踪（移出后源/整根再用拒；目标/兄弟字段允）。
- **字段移动扩展到实参/聚合字段/容器 value**：`field_key_of`（Field 链 + 用户局部 + 值聚合）替代 `field_source`；`field_moves_of_value` 收集 `Use`/`Call{args}`/`Aggregate{fields}`/`VecPush`/`VecSet`/`VecInsert`/`HashMapInsert` 的 value、`HashMapGetOrInsert` 的 default 中的**字段链来源**；CFG `transfer_fields`/诊断同源；同语句顺序移动（`take_two(sa.w, sa.w)`、`(sa.w, sa.w)`）→ 第二次命中「不能再次移动已移动的字段/聚合」；目标恰为已移动字段或其祖先重初始化仍清除；闭包 env 聚合同步跳过（`is_closure_env_temp`）。
- **P35e C：容器元素/解引用来源拒**：`VecPush`/`VecSet`/`VecInsert`/`HashMapInsert` 的 value、`HashMapGetOrInsert` default 中来源含 `Index`/`Deref` 且为值聚合 → 拒「不能从元素/解引用按值移出含 `&mut` 的聚合（`src`）到容器…（rustc E0508/E0507）」。
- 保持：R21 ② 已移除（R25）；R22 裸局部移动；R23 调用实参裸局部移动；R24 元素目标←字段来源/CFG 局部；R25 容器裸局部移动/字段路径 CFG/元素/解引用移出；闭包 env/值；`O12(w)`；`sort_heap`/`real_bench`；IR-83 不关闭；不新开 IR；诊断码 102；`checks` 406。

## 3. 行为（实测；rustc 1.100.1）
| 用例 | R26 前 | R26 后 | rustc |
|---|---|---|---|
| `take_val(sa.w.inner)`、`O2(sa.w)` 后只用 `o.w`、`take_w2(t.0)` 后 `t.1`、局部 `take_val(w2.inner)`、`(sa.w,5i64)` | 拒（R21 ① FP） | **允** | 允 |
| 实参/聚合字段移动后源字段再用（`sa.w.inner`/`sa.w`/`w2.inner`）；同语句重复移动（`take_two(sa.w,sa.w)`、`(sa.w,sa.w)`） | 允/拒 | **拒**（字段路径/再次移动） | E0382 |
| `vec_push(vv, sa.w); …; sa.w…`、`vec_push(vv, sa.w.inner)` 再用、`vec_set(vv,0,sa.w)` 再用、`vec_insert(vv,0,sa.w)` 再用 | 允（P35e A/B/D/E FN） | **拒**（E0382） | E0382 |
| `vec_push(vv, sa.w)` / `vec_push(vv, sa.w.inner)`（源不再用） | 允 | **保持允** | 允 |
| `vec_push(vv, sa.arr[0])`、`vec_push(vv, sa.arr[0].inner)`、`vec_push(vv, *r)` | 允（P35e C FN） | **拒**（E0508/E0507） | E0508/E0507 |
| `take_val(sa.arr[0].inner)`、`O2(sa.arr[0])`、`take_w2(*r)`（元素/解引用进实参） | 拒 | **保持拒** | E0508/E0507 |
| 移出后兄弟字段（`sa.arr[0]`）、合法字段/元组部分移动、R7–R25 全部；`sort_heap`/`real_bench` | — | 保持一致 | — |

## 4. 边界（诚实）
- **R26 收口**：P35e A–E（容器 API 字段/元素/解引用来源）；R21 ① 字段/元组来源进实参/聚合字段（部分移动 FP）；同语句重复移动拒；局部字段进实参；元素/解引用进实参/容器保持拒（E0508/E0507）。
- **仍为保守 FP/边界（→R27+）**：
  - `return t.0`/`return w` 等**返回含引用聚合**函数由既有「函数不能返回引用（v1 无生命周期）」拒（rustc 允；**GAP-03 边界，非本族 FN**；需生命周期/返回引用设计）；
  - `agg_collect_place_paths` 未覆盖的 Rvalue 变体（Format/VecGet/VecSet 等）中的字段使用保守忽略；`VecExtend`/`VecGet`/`HashMapGet` 等未跟踪；
  - 更细部分重初始化/循环内重初始化组合；闭包 env 字段捕获保持既有闭包规则（未纳入字段跟踪）；
  - 字段/元组来源经**元素**目标（`sa.arr[0] = sa.w.inner` 等）已由 R24/R26 字段跟踪（允/再用拒）；`sa.arr[0] = sa.arr[1]` 元素来源仍拒（E0508）。
- 无其它新 FP/FN；R7–R25 全部保持；`borrow_soundness` 156/156；`checks` 406；`real_bench`/`sort_heap` 通过；17 套件全绿；R-12 11/11；示例 19 正确。

## 5. 测试
- 新增 `aggregate_move_arg_and_aggregate_field_partial_r26`（**9 允 + 12 拒**）：允实参字段/元组部分移动、聚合字段移动、局部字段进实参、容器字段（W2/Wn）合法、移出后兄弟字段；拒源字段再用（实参/聚合/局部/容器）、同语句重复移动（实参/元组聚合）、元素/解引用进实参、容器元素/元素内字段/解引用来源。
- R21–R25 测试保持（R21 8 允+5 拒；R25 10 允+10 拒；R24 7+5；R23 5+8；R22 3+7）。
- `borrow_soundness` 155→**156**；总测试 1887→**1888**（1892/6/1886/1888）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 156/156；`l-borrow` 6/6；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；`real_bench` 通过；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 156/checks 406）。
- 探针：`%TEMP%\b9r26-probe`（A26/R26 系列：arg_field_partial/reuse、agg_field_move/reuse、tuple_arg_partial、dup_arg、sibling_after_arg、vec_push_field_ok/reuse、elem/deref arg、container elem/deref）；rustc 对照（P35e：A/B/D/E E0382；C E0508；`take_wn(sa.w.inner)`/`(sa.w.inner,5)` 允）。

## 6. 全量门/CI（回填）
- 全量门：**通过：尝试1 `10:42:34–10:55:54`（796.1s ≈13.3min；exit 0；1888 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；contract-all warn=2（0 fail；诊断码 102/属性/关键字/CLI PASS；docs/格式 Step PASS）；孤儿 0）**；开跑 HEAD `58bb550b`；门期间无新提交（HEAD 保持 `58bb550b`）；门/CI 针对 `58bb550b`。
- CI：**`58bb550b` CI run `52045956329` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`；attempt1）**；release 未触发；**B9-R26 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **IR-83 [P0] OPEN（D282/D287/D289/D292；v56 83/OPEN 8：P0 4 IR-01/02/03/83；P2 4；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；closed 67；P0 45/41 闭；不变；不关闭、不新开 IR）**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS**；**P34=B9 R11–R20 收口 10/10（终稿 `c2c632e2`；verify 354 checks；R20 clean）**；**P35=B9 R21–R30（R21–R24 clean；R25 完成；R26 本轮；R27–R30 待；P35e/verify R25 待）**；**array X3/X4 已收口（R7）；动态下标 RB4 已收口（R8）；字段读下标无关根放行（R9）；无关根实参 R10 已修；死亡借用根 R11 已修；活跃共享借用 R12 已修；Vec 共享+读 R13 已修；结构兄弟字段 R14 已修；同字段名跨数组字段 R15 已修；Vec 死亡可变持有者 R16 已修；字段引用链兄弟区 `&mut` R17 已修；嵌套兄弟字段 R18 已修；下标后嵌套兄弟字段 `&mut` R19 已修；深层兄弟/写兄弟矩阵锁定 R20；含 `&mut` 嵌套聚合复制出地点 R21 保守部分收口（IR-83 OPEN）；裸局部聚合移出后源再用 R22 收口；元素来源→字段/元素目标 + 调用实参移动 + 条件/循环重初始化 R23 收口；元素目标←字段来源 + 路径敏感 may-moved R24 收口；字段/元组部分移动 + 容器 API 裸局部移动 + 字段路径 CFG 敏感 R25 收口；实参/聚合字段部分移动 + 容器字段/元素来源移动 R26 收口（IR-83 OPEN）**；**B8/P32 归档（R22–R29；R30–R31 未跑）**；B8 归档 29/40；B7 归档 29/40；**B9 26/40**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；无发布；L2。

## 7. 边界（诚实）
- **P35f/verify 补记（D301；R26 clean）**：P35f 复核 R26 保守部分收口通过；verify R25–R26 `7fecac60`（R26 58/58）；**R25/R26 clean 由 Lead 记**；新残留/FP（`vec_get` 聚合元素 E0507、格式字段读取 E0382）→ R27 收口（见 `b9-r27-vecget-and-format-field-use-2026-12-27.md`）。
- **R26 性质**：P35e A–E + R21 ① 实参/聚合字段部分移动 FP 收口；**IR-83 保持 OPEN（未关闭；Lead/verify 决定关闭）**；return-ref 生命周期 GAP、未覆盖 Rvalue/`VecExtend`/复杂重初始化 → R27+；不自行关闭 IR、不新开 IR、不宣称 v57；不重开 verify/P34；不代签。
- R7–R25 全部保持；`borrow_soundness` 156/156；`checks` 406；`real_bench` 通过；R-12 11/11；示例 19 正确；clippy 通过；evidence OK（B2 156/checks 406）。
- IR-78/IR-79/IR-80/IR-81/IR-82 保持 CLOSED_BY_REVIEW（不重开）；S7 保持允；R25–R29 保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R26 未 clean/未独立复核**（`58bb550b` 门 796.1s/1888/CI `52045956329` success/回填）；**IR-83 保持 OPEN（D282/D287/D289/D292；未关闭）**；**P35=B9 R21–R30（R21–R24 clean；R25 完成；R26 完成；R27–R30 待；P35e/verify R25 待；P35f/verify R26 待）**；**B9-R27–R40 待**。
