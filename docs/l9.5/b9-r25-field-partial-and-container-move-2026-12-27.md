# B9-R25（字段/元组部分移动 FP 修复（R21 4 FP）+ 容器 API 移动（P35d）+ 字段路径 CFG 敏感（P35d a/b/c）；P35=B9 R21–R30）——2026-12-27

> **状态**：实现/测试完成；门/CI 回填 §6；**D292：R24 verify `3135f624` + R24 clean 由 Lead 记（门 871.4s/1886；CI `52039860571` 4/4；borrow 154；P35d `7e682e8f`；58/58；Rust 29=11+18）；容器 API FN→R25+；IR-83 保持 OPEN；v56 不变**；**D291：Gitee 私有镜像 `CopperCoin/man-lang`（仅 main；无 tag/Release；origin GitHub 不变；D291）**；**D290：B9-R24 收口 24/40（`7948b14d`/回填 `425bf856`）；P35d 新 FP (a)(b)(c)→R25+；IR-83 保持 OPEN**；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；**B9 24/40；B9-R25 WIP→本报告收口**；**P35=B9 R21–R30（R21/R22/R23/R24 clean；R25 本轮；R26–R30 待）**；**B9-R25 未 clean/未独立复核**；**P35e/verify R25 待**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS**；**P34=B9 R11–R20 收口 10/10（终稿 `c2c632e2`；verify 354 checks）**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；D179/D180；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs`（`check_mut_ref_copy_out` 移除 R21 ② 一律拒；`check_aggregate_move_uses`：容器 API 移动、Deref 移出拒、字段移动改 CFG 路径敏感）+ `crates/lanc/tests/borrow_soundness.rs`（R21 测试更新 + 新 R25 测试）；测试 **1886→1887**；`borrow_soundness` 154→**155**；`checks` 406 不变；诊断码 102。

## 1. 背景（B9-R25；基线 B9-R24 `7948b14d`；P35d 复核）
- **R21 4 保守 FP（P35c/P35d 保持）**：字段/元组**部分移动**（源此后不用）被 R21 ② 一律拒——`let h: Wn = sa.w.inner`、`let h: W2 = sa.w`、`let h = w2.inner`、`let h = t.0`（rustc 允；原 R21 保守 FP）。
- **容器 API 移动 FN（P35d/D289 确认）**：`vec_push(vv, w2); w2.inner.r.bump(1)`、`vec_set(vv, 0, w2); w2…` 旧允（rustc E0382；元素聚合按值移入容器后源不可再用）；`vec_push(vv,w2)` 合法（源不再用）允。
- **P35d 新 FP（a)(b)(c)；R24 字段跟踪线性块序）**：
  - (a) 字段移出在分支、另一分支使用：`if c { sa.arr[0]=sa.w } else { sa.w.inner.r.bump(1) }` → R24 拒/Rust 允（互斥路径）；
  - (b) 两分支各移一次（无再用）：`if c { sa.arr[0]=sa.w } else { sa.arr[0]=sa.w }` → R24 拒/Rust 允；
  - (c) 重写已移动字段本身后使用：`sa.arr[0]=sa.w; sa.w=W2(…); sa.w.inner.r.bump(1)` → R24 拒/Rust 允（重初始化后应清除 moved 字段）。
- **`return t.0`/`return w` FP**：非本族规则——`fn f(w: W2) W2 { return w }`/`fn f(t:(W2,i64)) W2 { return t.0 }` 由既有「**函数不能返回引用（含结构体/枚举/容器/闭包里的引用）：v1 没有生命周期**」拒（GAP/语言限制；非本条移动规则；见 §4 边界）。

## 2. 修（`crates/l-borrow/src/check.rs` R25）
- **R21 ② 移除**：删除 `check_mut_ref_copy_out` ②「具名局部目标 ← 投影来源一律拒」块；字段/元组来源改由字段路径跟踪（移出后源字段/整根再用拒；目标/兄弟字段允）；元素来源/经解引用移出由 `check_aggregate_move_uses` 拒（E0508/E0507）。
- **元素来源扩展到具名局部目标**：`Use` 源含 `Index` 投影、来源地点类型 `is_agg_val` → 拒（`let h = sa.arr[0].inner`、`let h = sa.arr[0]`、`let h = a[0]`）。
- **经解引用移出拒**：`Use` 源含 `Deref` 投影、来源地点类型 `is_agg_val` → 拒（`let h: W2 = *r`；rustc E0507）。
- **容器 API 移动（P35d）**：`VecPush`/`VecSet`/`VecInsert`/`HashMapInsert` 的 value 与 `HashMapGetOrInsert` 的 default 为裸局部**值聚合**（含 `&mut`，`is_agg_val`）→ 记 moved；合法 push/set 后不再用源 → 允；裸 `&mut` 引用入 Vec 仍由既有规则拒（`q` 源再用拒）。
- **字段移动改 CFG 路径敏感（P35d a/b/c）**：`(root, field_path)` 的 may-moved 数据流——块内转移（字段来源 `Use(字段链)→任意目标` 插入；目标恰为已移动字段或其祖先 → 清除）；join 取前驱并集；`agg_block_succs` 不动点；诊断每块从 in 集出发；使用/写子字段按路径前缀命中拒；分支互斥字段移出/使用、两分支各移一次、字段重初始化后使用 → 允；分支移出后 join 使用/写子字段 → 拒。
- 保持：R21 ① 实参/聚合字段投影来源拒（元素/字段/元组；含 `g(a[0])`、`O(sa.w)`）；R22 裸局部移动；R23 调用实参移动/入口块重初始化由 CFG 取代；R24 元素目标←字段来源/CFG 局部 may-moved；闭包 env/值；`O12(w)`；`sort_heap`/`real_bench`；IR-83 不关闭；不新开 IR；诊断码 102；`checks` 406。

## 3. 行为（实测；rustc 1.100.1）
| 用例 | R25 前 | R25 后 | rustc |
|---|---|---|---|
| `let h: Wn = sa.w.inner; h…`；`let h: W2 = sa.w; h…`；`let h = w2.inner; w2.r…`（兄弟字段）；`let h = t.0; t.1…` | 拒（R21 FP） | **允** | 允 |
| `let h = sa.w.inner; …; sa.w.inner…`；`sa.w` / `w2.inner` / `t.0` 源再用；`o.w=sa.w; …; sa.w…` | 拒/部分允 | **拒**（字段路径命中；E0382） | E0382 |
| `if c { sa.arr[0]=sa.w } else { sa.w.inner.r.bump(1) }`；两分支各移一次；`sa.arr[0]=sa.w; sa.w=W2(..); sa.w…` | 拒（P35d a/b/c FP） | **允** | 允 |
| `if c { sa.arr[0]=sa.w } sa.w…`（分支移出后 join 使用）；`sa.arr[0]=sa.w; sa.w.inner.r.a=9`（写子字段） | 拒 | **保持拒** | E0382 |
| `vec_push(vv, w2); w2.inner.r.bump(1)`；`vec_set(vv,0,w2); w2…` | 允（FN） | **拒**（E0382） | E0382 |
| `vec_push(vv, w2)` / `vec_set(vv,0,w2)`（源不再用）；`let h = w2.inner; w2.r…`（兄弟字段） | 允/拒 | **保持允** | 允 |
| `let h: W2 = *r`（r: `&mut W2`）；`let h = sa.arr[0].inner`（元素来源局部） | 允/拒 | **拒**（E0507/E0508） | E0507/E0508 |
| 裸 `&mut` 引用入 Vec（`vec_push(vv, q)`）；R7–R24 全部；`sort_heap`/`real_bench` | — | 保持一致 | — |

## 4. 边界（诚实）
- **R25 收口**：R21 4 FP（字段/元组部分移动）；P35d 容器 API FN（`vec_push`/`vec_set`/`vec_insert`/`hashmap_insert`/`hashmap_get_or_insert` 默认值）；P35d a/b/c 字段路径 FP（CFG 敏感字段跟踪）；经解引用移出/元素来源局部移动拒。
- **仍为保守 FP（→R26+）**：
  - R21 ① **实参/聚合字段投影来源**（`take_val(sa.w.inner)`、`O(sa.w)`、`(t.0,..)`、`take_val(sa.arr[0].inner)`）仍一律拒（字段/元组合法部分移动 FP；元素为 Rust 拒）；`O12(w)` 裸局部移入保持允；
  - `agg_collect_place_paths` 未覆盖的 Rvalue 变体（Format/VecGet/VecSet 等）中的字段使用保守忽略；
  - 容器 API：`VecExtend` 等非元素值聚合路径未跟踪；经 `vec_get` 取出/元素重初始化未建模；`HashMapInsert` 的值聚合已跟踪；
  - 字段跟踪 CFG 但重初始化只在「目标恰为已移动字段或其祖先」时清除（更细部分重初始化/循环内重初始化组合按保守拒）；
  - R21 既有保守 FP（`let h: Wn = w` 已允 R22；`let h: Wn = *r` 拒为正确 E0507）。
- **GAP/语言限制（非本轮 FN；→GAP-03 边界）**：`fn f(w: W2) W2 { return w }`、`fn f(t:(W2,i64)) W2 { return t.0 }` 等**返回含引用聚合**函数由既有「函数不能返回引用（v1 无生命周期）」拒（rustc 允）；需生命周期/返回引用设计（GAP-03 余项）。
- 无其它新 FP/FN；R7–R24 全部保持；`borrow_soundness` 155/155；`checks` 406；`real_bench`/`sort_heap` 通过；17 套件全绿；R-12 11/11；示例 19 正确。

## 5. 测试
- 更新 `aggregate_mut_copy_out_of_place_rejected_r21`：4 字段/元组部分移动由拒改允（`b9r21_copy_wn_from_field_allowed`/`copy_w2_from_field_allowed`/`copy_wn_tuple_field_allowed`/`copy_wn_local_field_allowed`）→ **8 允 + 5 拒**（元素来源/本地数组/实参仍拒）。
- 新增 `aggregate_move_field_partial_and_container_api_r25`（**10 允 + 10 拒**）：允字段/元组部分移动、兄弟字段/其余元组成员、裸局部移动、合法 `vec_push`/`vec_set`、P35d a/b/c（分支互斥/两分支各移/字段重初始化）；拒源字段再用（同/跨局部/元组）、容器 API 源再用、解引用移出、元素来源局部移动、分支移出后 join 使用、写已移动字段子字段。
- R7–R24 测试保持。
- `borrow_soundness` 154→**155**；总测试 1886→**1887**（1891/6/1885/1887）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 155/155；`l-borrow` 6/6；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；`real_bench` 通过；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 155/checks 406）。
- 探针：`%TEMP%\b9r25-probe`（A25/R25 系列：field_partial、field_partial_sibling、tuple_partial_sibling、bare_wn_move、deref_move、element_local_move、vec_push_legal/reuse、vec_set_reuse、field_branch_exclusive、both_branches_move、reinit_then_use、branch_move_join_use、subfield_write）；rustc 对照（P35d：字段部分移动允；`vec_push(vv,w2); w2…` E0382；`if c {…} else {…}` 互斥允）。

## 6. 全量门/CI（回填）
- 全量门：**通过：尝试1 `10:17:00–10:30:44`（820.3s ≈13.7min；exit 0；1887 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；contract-all warn=2（0 fail；诊断码 102/属性/关键字/CLI PASS；docs/格式 Step PASS）；孤儿 0）**；开跑 HEAD `c91b5f27`；门期间 Lead 提交 3 个 docs-only（`5be0671d` D293 状态文件瘦身、`3de57985`/`916f518c` D294 Gitee PAT；未触代码；`AGENTS` 9.1KB/`HANDOFF` 4.2KB/`manifest` 8.2KB）；门/CI 针对 `c91b5f27`。
- CI：**`c91b5f27` CI run `52043234024` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`；attempt1）**；release 未触发；**B9-R25 CI/回填完成**；后续 `3de57985`/`916f518c`（D294 docs-only）CI 运行中（docs-only、未触代码）；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **IR-83 [P0] OPEN（D282/D287/D289/D292；v56 83/OPEN 8：P0 4 IR-01/02/03/83；P2 4；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；closed 67；P0 45/41 闭；不变；不关闭、不新开 IR）**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS**；**P34=B9 R11–R20 收口 10/10（终稿 `c2c632e2`；verify 354 checks；R20 clean）**；**P35=B9 R21–R30（R21/R22/R23/R24 clean；R25 本轮；R26–R30 待；P35e/verify R25 待）**；**array X3/X4 已收口（R7）；动态下标 RB4 已收口（R8）；字段读下标无关根放行（R9）；无关根实参 R10 已修；死亡借用根 R11 已修；活跃共享借用 R12 已修；Vec 共享+读 R13 已修；结构兄弟字段 R14 已修；同字段名跨数组字段 R15 已修；Vec 死亡可变持有者 R16 已修；字段引用链兄弟区 `&mut` R17 已修；嵌套兄弟字段 R18 已修；下标后嵌套兄弟字段 `&mut` R19 已修；深层兄弟/写兄弟矩阵锁定 R20；含 `&mut` 嵌套聚合复制出地点 R21 保守部分收口（IR-83 OPEN）；裸局部聚合移出后源再用 R22 收口；元素来源→字段/元素目标 + 调用实参移动 + 条件/循环重初始化 R23 收口；元素目标←字段来源 + 路径敏感 may-moved R24 收口；字段/元组部分移动 + 容器 API 移动 + 字段路径 CFG 敏感 R25 收口（IR-83 OPEN）**；**B8/P32 归档（R22–R29；R30–R31 未跑）**；B8 归档 29/40；B7 归档 29/40；**B9 25/40**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；无发布；L2。

## 7. 边界（诚实）
- **P35e 补记（D296；R26 收口）**：P35e 复核 R25 保守部分收口通过；新残留 FN A–E——容器 API 字段/元素来源实参未跟踪（`vec_push(vv,sa.w)`/`vec_push(vv,sa.w.inner)`/`vec_push(vv,sa.arr[0])`/`vec_set`/`vec_insert`）；另 R21 ① 实参/聚合字段投影来源仍拒（`take_wn(sa.w.inner)`、`(sa.w.inner,5)`）→ R26 收口（字段/元组来源进实参/聚合字段/容器值；容器元素/解引用来源拒；详见 `b9-r26-arg-aggregate-field-partial-2026-12-27.md`）；`return t.0`/`return w` 系 v1 无生命周期 GAP（非本族 FN）。
- **R25 性质**：R21 4 FP + P35d 容器 API FN + P35d a/b/c 字段路径 FP 收口（字段/局部移动语义更接近 rustc）；**IR-83 保持 OPEN（未关闭；Lead/verify 决定关闭）**；R21 ① 实参投影来源 FP、return-ref 函数生命周期 GAP、未覆盖 Rvalue 变体/容器路径、复杂重初始化 → R26+；不自行关闭 IR、不新开 IR、不宣称 v57；不重开 verify/P34；不代签。
- R7–R24 全部保持；`borrow_soundness` 155/155；`checks` 406；`real_bench` 通过；R-12 11/11；示例 19 正确；clippy 通过；evidence OK（B2 155/checks 406）。
- IR-78/IR-79/IR-80/IR-81/IR-82 保持 CLOSED_BY_REVIEW（不重开）；S7 保持允；R25–R29 保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R25 未 clean/未独立复核**（`c91b5f27` 门 820.3s/1887/CI `52043234024` success/回填）；**IR-83 保持 OPEN（D282/D287/D289/D292；未关闭）**；**P35=B9 R21–R30（R21–R24 clean；R25 完成待核；R26–R30 待；P35e/verify R25 待）**；**B9-R26–R40 待**。
