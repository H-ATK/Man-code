# B9-R28（`vec_extend` 聚合切片复制出 E0507/E0508 + 闭包 env 字段读取边界；P35=B9 R21–R30）——2026-12-27

> **状态**：实现/测试完成；门/CI 回填 §6；**D301：R25/R26 clean 由 Lead 记（verify R25–R26 `7fecac60`；R25 门 820.3s/1887/CI `52043234024`；R26 门 796.1s/1888/CI `52045956329`）**；**D302/D303：GitHub 11 非 fork 仓转私有（含 Man-code）+ 2 公开（`dsh-usage`、fork `awesome-dsh-plugin`）；CI 经本机已存 GitHub 凭据查询**；**D293：状态文件瘦身；D291/D296–D299：Gitee 镜像（`man-lang` 私有；`dsh-usage` 公开 6 releases/11 assets）**；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；**B9 27/40；B9-R28 WIP→本报告收口**；**P35=B9 R21–R30（R21–R26 clean；R27 完成待核；R28 本轮；R29–R30 待）**；**B9-R28 未 clean/未独立复核**；**P35 复核 R27/verify R27、复核 R28/verify R28 待**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS**；**P34=B9 R11–R20 收口 10/10（终稿 `c2c632e2`；verify 354 checks）**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；D179/D180；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs`（`VecExtend` 值聚合元素拒）+ `crates/lanc/tests/borrow_soundness.rs`（新 R28 测试）；测试 **1889→1890**；`borrow_soundness` 157→**158**；`checks` 406 不变；诊断码 102。

## 1. 背景（B9-R28；基线 B9-R27 `5037e4ca`；R27 残留 + 新探针）
- **`vec_extend` 聚合切片 FN（IR-83 同族；rustc E0507/E0508）**：`let mut v1: Vec<W2> = vec_new(); vec_extend(v1, &sa.arr)` 旧允（Man 0；rustc E0507/E0508：切片元素不可按值移出；复制 `&mut` 进容器→与源切片元素别名）；源不再用亦允。标量 `Vec<i64>` 的 `vec_extend(v, &a)`/`&si.a` 允（Rust 允）；`Vec<&mut i64>` 的 `vec_extend` 已由既有规则拒（`不能用 vec_extend 复制 &mut 引用元素`）。
- **闭包字段读取边界（探针确认；既有规则）**：闭包正常读字段（`|| -> i64 { return sa.w.inner.r.a }`）允；字段移出后闭包读源字段 → 拒（字段路径）；闭包先捕获后移出 → 拒（既有闭包 env 规则）。**FP 边界**：Man 闭包 env 复制**整根**聚合（既有设计）；`sa.arr[0]=sa.w` 后闭包读目标 `sa.arr[0].inner.r.a`（Rust 2021 不相交捕获允）→ Man 因整根拷贝判「已移动字段」拒（保守 FP→R29+）。
- **`return t.0`/`return w`**：仍为「函数不能返回引用（v1 无生命周期）」GAP（非本族 FN；见 §4）。

## 2. 修（`crates/l-borrow/src/check.rs` R28）
- **`VecExtend` 值聚合元素拒**：`Rvalue::VecExtend { elem, .. }` 且 `is_agg_val(*elem)` → 拒「不能按值把含 `&mut` 的聚合从切片复制进容器（`vec_extend`）：会得到两个独占别名（rustc E0507/E0508）」；源不再用亦拒（切片元素不可移出）；标量 `Vec<i64>` 保持允；`Vec<&mut i64>` 保持既有拒；`vec_push` 逐个移动/重组聚合与只借用元素保持允。
- 保持：R21 ① 仅拒元素/解引用来源；R21 ② 已移除；R22–R27 字段路径 CFG/容器字段来源/实参聚合字段部分移动/`vec_get` 聚合元素/格式字段读取；`O12(w)`；`sort_heap`/`real_bench`；IR-83 不关闭；不新开 IR；诊断码 102；`checks` 406。

## 3. 行为（实测；rustc 1.100.1）
| 用例 | R28 前 | R28 后 | rustc |
|---|---|---|---|
| `vec_extend(v1, &sa.arr)`（`Vec<W2>`；使用/忽略）；本地 `[W2;2]`/`[Wn;2]` 切片 | 允（FN） | **拒**（E0507/E0508；`is_agg_val` 元素） | E0507/E0508 |
| 标量 `Vec<i64>` 的 `vec_extend(v, &[i64;2])`/`&si.a`；`vec_push`/`vec_get` 标量 | 允 | **保持允** | 允 |
| 闭包正常读字段；闭包读已移动源字段；闭包先捕获后移出 | 允/拒/拒 | **保持一致** | 允/E0382/E0505 |
| 闭包读**目标**（`sa.arr[0]`，移出 `sa.w` 后） | 拒（FP） | **保持拒（FP→R29+）** | 允（不相交捕获） |
| R7–R27 全部；`sort_heap`/`real_bench`；R-12；示例 19 | — | 保持一致 | — |

## 4. 边界（诚实）
- **R28 收口**：`vec_extend` 值聚合切片复制出拒（E0507/E0508）；闭包字段读取边界探针确认（正常读允/移出后源读拒/先捕获后移出拒）。
- **仍为保守 FP/边界（→R29+）**：
  - `return t.0`/`return w` 等**返回含引用聚合**函数由「函数不能返回引用（v1 无生命周期）」拒（rustc 允；**GAP-03 边界，非本族 FN**）；
  - **闭包整根 env 捕获**：字段部分移出后闭包读目标/兄弟字段被拒（Man env 复制整根；Rust 2021 不相交捕获允）→ 保守 FP；修复需细分闭包捕获路径（跨闭包规则，R29+）；
  - Vec-of-agg 嵌套（`Vec<Vec<W2>>`，元素为堆容器非 `is_agg_val`）/`HashMapGet`/`VecSet` 等其余容器路径；更细部分重初始化/循环内重初始化；未覆盖 Rvalue 变体；
  - `Vec<&mut i64>` 的 `vec_extend` 保持既有拒（正确）；`vec_remove`/`vec_pop` 聚合移出保持允（正确）。
- 无其它新 FP/FN；R7–R27 全部保持；`borrow_soundness` 158/158；`checks` 406；`real_bench`/`sort_heap` 通过；17 套件全绿；R-12 11/11；示例 19 正确。

## 5. 测试
- 新增 `aggregate_vec_extend_slice_and_closure_r28`（**4 允 + 6 拒**）：允标量 `vec_extend`（本地/字段数组）、闭包正常读、标量 `vec_push`/`vec_get`；拒 `vec_extend` 聚合切片（`&sa.arr` 使用/忽略、本地 `[W2;2]`/`[Wn;2]`）、闭包读已移动字段、闭包先捕获后移出。
- R21–R27 测试保持（R27 6+5；R26 9+12；R25 10+10；R24 7+5；R23 5+8；R22 3+7；R21 8+5）。
- `borrow_soundness` 157→**158**；总测试 1889→**1890**（1894/6/1888/1890）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 158/158；`l-borrow` 6/6；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；`real_bench` 通过；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 158/checks 406）。
- 探针：`%TEMP%\b9r28-probe`（vec_extend 聚合/标量、字段切片、闭包正常/移出后/先捕获后移出/目标读、Vec<&mut i64> extend）；rustc 对照（`vec_extend` on `&[W2]` E0507/E0508；闭包字段捕获与不相交捕获）。

## 6. 全量门/CI（回填）
- 全量门：**通过：尝试1 `11:31:44–11:47:17`（929.2s ≈15.5min；exit 0；1890 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；contract-all warn=1（0 fail；诊断码 102/属性/关键字/CLI PASS；docs/格式 Step PASS）；孤儿 0）**；开跑 HEAD `f0c8a803`；门期间无新提交；门/CI 针对 `f0c8a803`。
- CI：**CI 清盘修复后成功 head `41b8d0ff`（含 `f0c8a803` R28 代码 + `2f97fb82` ci.yml 清盘 + docs）run `52055687562` = completed/success 4/4（linux-full 绿、windows/ubuntu/arm 绿；D308 记录）；`2f97fb82` 自身 run `52055653146` linux-full 绿（windows 仍在收尾）；失败记录：`f0c8a803` run `52051057658` attempt1（windows Tests `dap_pause_during_step_into_long_call_then_continue` DAP 时序偶发 + linux-full runner 磁盘满/LLVM 下载）；attempt2（rerun failed）windows/ubuntu/arm 绿、linux-full 仍卡 LLVM 步骤；attempt3 linux-full 于 `cargo test --workspace` 因 `No space left on device` 失败（D306 根因：私有 runner 磁盘）；修复 `2f97fb82`（.github/workflows/ci.yml linux-full 清盘：释放 .NET/Android/GHC/Boost/apt 缓存；LLVM 解压后删 2.0GB 归档；QEMU 后清 apt；df -h）→ 解除（D308；保持私有）**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **IR-83 [P0] OPEN（D282/D287/D289/D292；v56 83/OPEN 8：P0 4 IR-01/02/03/83；P2 4；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；closed 67；P0 45/41 闭；不变；不关闭、不新开 IR）**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS**；**P34=B9 R11–R20 收口 10/10（终稿 `c2c632e2`；verify 354 checks；R20 clean）**；**P35=B9 R21–R30（R21–R26 clean；R27 完成待核；R28 本轮；R29–R30 待；P35 复核 R27/verify R27、复核 R28/verify R28 待）**；**array X3/X4 已收口（R7）；动态下标 RB4 已收口（R8）；字段读下标无关根放行（R9）；无关根实参 R10 已修；死亡借用根 R11 已修；活跃共享借用 R12 已修；Vec 共享+读 R13 已修；结构兄弟字段 R14 已修；同字段名跨数组字段 R15 已修；Vec 死亡可变持有者 R16 已修；字段引用链兄弟区 `&mut` R17 已修；嵌套兄弟字段 R18 已修；下标后嵌套兄弟字段 `&mut` R19 已修；深层兄弟/写兄弟矩阵锁定 R20；含 `&mut` 嵌套聚合复制出地点 R21 保守部分收口（IR-83 OPEN）；裸局部聚合移出后源再用 R22 收口；元素来源→字段/元素目标 + 调用实参移动 + 条件/循环重初始化 R23 收口；元素目标←字段来源 + 路径敏感 may-moved R24 收口；字段/元组部分移动 + 容器 API 裸局部移动 + 字段路径 CFG 敏感 R25 收口；实参/聚合字段部分移动 + 容器字段/元素/解引用来源移动 R26 收口；`vec_get` 聚合元素 + 格式字段读取 R27 收口；`vec_extend` 聚合切片 + 闭包边界 R28 收口（IR-83 OPEN）**；**B8/P32 归档（R22–R29；R30–R31 未跑）**；B8 归档 29/40；B7 归档 29/40；**B9 28/40**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；无发布；L2。

## 7. 边界（诚实）
- **P35h 2A/verify 补记（D308 后；R28 收口）**：P35h 2A `c1318172`（复核 R28 WIP：保守部分收口通过；闭包整根 env FP 目标/兄弟/arg-move 后读→R29+；`vec_get(...).inner` 字段读 FP→R29+）；verify R28 待；R29 已收口 `vec_get` 只读链（见 `b9-r29-vec-get-read-through-2026-12-27.md`）。
- **R28 性质**：`vec_extend` 聚合切片复制出（E0507/E0508）+ 闭包字段读取边界；**IR-83 保持 OPEN（未关闭；Lead/verify 决定关闭）**；闭包整根 env 捕获 FP、return-ref 生命周期 GAP、Vec-of-agg/复杂重初始化 → R29+；不自行关闭 IR、不新开 IR、不宣称 v57；不重开 verify/P34；不代签。
- R7–R27 全部保持；`borrow_soundness` 158/158；`checks` 406；`real_bench` 通过；R-12 11/11；示例 19 正确；clippy 通过；evidence OK（B2 158/checks 406）。
- IR-78/IR-79/IR-80/IR-81/IR-82 保持 CLOSED_BY_REVIEW（不重开）；S7 保持允；R25–R29 保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R28 未 clean/未独立复核**（`f0c8a803` 门 929.2s/1890；CI 清盘修复 `2f97fb82`；成功 head `41b8d0ff` run `52055687562` 4/4；回填）；**IR-83 保持 OPEN（D282/D287/D289/D292；未关闭）**；**P35=B9 R21–R30（R21–R27 clean（R27 clean D307；verify R27 `da260a35`）；R28 完成待核；R29–R30 待；P35h 2A/verify R28 待）**；**B9-R29–R40 待**。
