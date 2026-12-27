# B9-R27（`vec_get` 聚合元素复制出 E0507 + Format/Print/Kprint/FormatInto 字段读取跟踪 E0382；P35=B9 R21–R30）——2026-12-27

> **状态**：实现/测试完成；门/CI 回填 §6；**D301：R25/R26 clean 由 Lead 记（verify R25–R26 `7fecac60`；R25 门 820.3s/1887/CI `52043234024`；R26 门 796.1s/1888/CI `52045956329`；borrow 155→156）**；**D296：P35e 复核 R25（新残留 A–E→R26）；D299：Gitee `dsh-usage` 公开镜像 6 releases/11 assets**；**D293：状态文件瘦身（AGENTS 9.1KB/HANDOFF 4.2KB/manifest 8.2KB）；加速规则**；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；**B9 26/40 clean；B9-R27 WIP→本报告收口**；**P35=B9 R21–R30（R21–R26 clean；R27 本轮；R28–R30 待）**；**B9-R27 未 clean/未独立复核**；**P35 复核 R27/verify R27 待**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS**；**P34=B9 R11–R20 收口 10/10（终稿 `c2c632e2`；verify 354 checks）**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；D179/D180；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs`（`VecGet` 值聚合元素拒；`agg_collect_place_paths` 增 Format/Print/Kprint/FormatInto 操作数）+ `crates/lanc/tests/borrow_soundness.rs`（新 R27 测试）；测试 **1888→1889**；`borrow_soundness` 156→**157**；`checks` 406 不变；诊断码 102。

## 1. 背景（B9-R27；基线 B9-R26 `58bb550b`；P35e 残留 + 新探针）
- **`vec_get` 聚合元素 FN（IR-83 同族；rustc E0507）**：`let w: W2 = vec_get(vv, 0usize)`（`vv: Vec<W2>`）旧允（Man 0；rustc E0507：不能从容器下标移出非 Copy 值；复制 `&mut` 出容器→别名）；忽略结果 `let w: W2 = vec_get(vv, 0usize); return 0` 旧亦允。`vec_remove`/`vec_pop` 把元素所有权移出（Rust 允）保持允；标量 `Vec<i64>` 的 `vec_get` 保持允；`Vec<&mut i64>` 的 `&mut *vec_get(v,i)` 重借用语义由 B7-R19/R25 既有规则保持允。
- **Format/Print 字段读取 FN（rustc E0382）**：`sa.arr[0] = sa.w; print("@{sa.w.inner.r.a}")` 旧允（R26 字段路径收集未含 `Format`/`Print`/`Kprint`/`FormatInto` 的格式实参）；`take_wn(sa.w.inner); print("@{sa.w.inner.r.a}")` 旧允。
- **`return t.0`/`return w`**：仍为「函数不能返回引用（v1 无生命周期）」GAP（非本族 FN；见 §4）。

## 2. 修（`crates/l-borrow/src/check.rs` R27）
- **`VecGet` 值聚合元素拒**：`Rvalue::VecGet { elem, .. }` 且 `is_agg_val(*elem)`（Struct/Tuple/Array/Enum 含 `&mut`；**不含裸 `&mut`**）→ 拒「不能按值从容器元素取出含 `&mut` 的聚合（`place` = `vec_get`）…（rustc E0507）」；使用/忽略均拒（`let w: W2 = vec_get(vv,0)` 绑定即为移动）；`vec_remove`/`vec_pop`/标量 `vec_get`/`Vec<&mut i64>` 重借用保持允。
  - **预检教训**：首版按 `ty_agg_contains_mut_ref(elem)` 拒，误拒 `Vec<&mut i64>` 的既有 `&mut *vec_get(...)` 重借用（7 个既有测试红）→ 收窄为 `is_agg_val`（仅值聚合）；R7–R26 全绿。
- **格式实参字段读取**：`agg_collect_place_paths` 增 `Rvalue::Format`/`Print`/`Kprint`（`parts` 中 `Int`/`Float`/`Bool`/`Str` 操作数）与 `FormatInto`（`buf` + `parts`）→ 格式读取已移动字段 → 拒「不能使用已移动的字段/聚合」；目标/兄弟字段格式读取保持允；`Lit` 无操作数。
- 保持：R21 ① 仅拒元素/解引用来源；R21 ② 已移除；R22–R26 字段路径 CFG/容器字段来源/实参聚合字段部分移动；`O12(w)`；`sort_heap`/`real_bench`；IR-83 不关闭；不新开 IR；诊断码 102；`checks` 406。

## 3. 行为（实测；rustc 1.100.1）
| 用例 | R27 前 | R27 后 | rustc |
|---|---|---|---|
| `let w: W2 = vec_get(vv, 0usize)`（使用/忽略）；`let h: Wn = vec_get(vv,0)` | 允（FN） | **拒**（E0507；`is_agg_val` 元素） | E0507 |
| `sa.arr[0] = sa.w; print("@{sa.w.inner.r.a}")`；`take_wn(sa.w.inner); print("@{sa.w.inner.r.a}")` | 允（FN） | **拒**（E0382；格式实参字段路径） | E0382 |
| 格式读取未移动字段/目标字段（`sa.arr[0].inner.r.a`）/兄弟字段（`sa.arr[1]`）；标量 `vec_get`；`vec_remove`/`vec_pop` 聚合移出；`Vec<&mut i64>` 的 `&mut *vec_get(v,i)` | 允 | **保持允** | 允 |
| R7–R26 全部；`sort_heap`/`real_bench`；R-12；示例 19 | — | 保持一致 | — |

## 4. 边界（诚实）
- **R27 收口**：`vec_get` 值聚合元素复制出拒（E0507）；Format/Print/Kprint/FormatInto 字段读取纳入移动后使用检查（E0382）；`Vec<&mut i64>` 重借用/标量 vec_get/vec_remove/vec_pop 保持允。
- **仍为保守 FP/边界（→R28+）**：
  - `return t.0`/`return w` 等**返回含引用聚合**函数由既有「函数不能返回引用（v1 无生命周期）」拒（rustc 允；**GAP-03 边界，非本族 FN**；需生命周期/返回引用设计）；
  - `VecExtend`/`VecGet`（Vec-of-agg 嵌套如 `Vec<Vec<W2>>` 元素为堆容器，非 `is_agg_val`）/`HashMapGet` 等容器路径未跟踪；`VecPop`/`VecRemove` 后容器内别名由既有容器规则管；
  - 更细部分重初始化/循环内重初始化组合；闭包 env 字段捕获保持既有闭包规则；`agg_collect_place_paths` 未覆盖的 Rvalue 变体（其余）保守忽略；
  - `VecGet` 对 `Vec<&mut i64>` 保持既有重借用语义（B7-R19/R25），不按 E0507 收窄。
- 无其它新 FP/FN；R7–R26 全部保持；`borrow_soundness` 157/157；`checks` 406；`real_bench`/`sort_heap` 通过；17 套件全绿；R-12 11/11；示例 19 正确。

## 5. 测试
- 新增 `aggregate_vec_get_and_format_field_use_r27`（**6 允 + 5 拒**）：允格式读取未移动/目标/兄弟字段、标量 `vec_get`、`vec_remove`/`vec_pop` 聚合移出；拒 `vec_get` 聚合元素（使用/忽略；`Vec<W2>`/`Vec<Wn>`）、格式读取已移动字段（字段移出/实参移动后）。
- R21–R26 测试保持（R26 9+12；R25 10+10；R24 7+5；R23 5+8；R22 3+7；R21 8+5）。
- `borrow_soundness` 156→**157**；总测试 1888→**1889**（1893/6/1887/1889）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 157/157；`l-borrow` 6/6；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；`real_bench` 通过；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 157/checks 406）。
- 探针：`%TEMP%\b9r27-probe`（VecGet 聚合使用/忽略、Vec<i64> get、vec_remove/vec_pop 聚合、格式读取移动前/后/目标/兄弟、实参移动后格式）；rustc 对照（`vec_get` on `Vec<W2>` E0507；`print` after move E0382；`vec_remove`/`vec_pop` 允；`Vec<&mut i64>` reborrow 允）。

## 6. 全量门/CI（回填）
- 全量门：**通过：尝试1 `11:06:39–11:21:38`（895.4s ≈14.9min；exit 0；1889 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；contract-all warn=2（0 fail；诊断码 102/属性/关键字/CLI PASS；docs/格式 Step PASS）；孤儿 0）**；开跑 HEAD `5037e4ca`；门期间 Lead docs-only 2 提交（`90c43bc0`/`6bd7c32c` D302/D303 GitHub 可见性：Man-code 转私有；未触代码）；门/CI 针对 `5037e4ca`。
- CI：**`5037e4ca` CI run `52048421279` = completed/success（4/4：linux-full、test(ubuntu-24.04-arm)、test(windows-latest)、test(ubuntu-latest)；仅 `ci`；attempt1；经本机已存 GitHub 凭据查询（D302 仓库转私有后匿名 API 404；令牌未打印/未落盘））**；release 未触发；**B9-R27 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **IR-83 [P0] OPEN（D282/D287/D289/D292；v56 83/OPEN 8：P0 4 IR-01/02/03/83；P2 4；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；closed 67；P0 45/41 闭；不变；不关闭、不新开 IR）**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS**；**P34=B9 R11–R20 收口 10/10（终稿 `c2c632e2`；verify 354 checks；R20 clean）**；**P35=B9 R21–R30（R21–R26 clean；R27 本轮；R28–R30 待；P35 复核 R27/verify R27 待）**；**array X3/X4 已收口（R7）；动态下标 RB4 已收口（R8）；字段读下标无关根放行（R9）；无关根实参 R10 已修；死亡借用根 R11 已修；活跃共享借用 R12 已修；Vec 共享+读 R13 已修；结构兄弟字段 R14 已修；同字段名跨数组字段 R15 已修；Vec 死亡可变持有者 R16 已修；字段引用链兄弟区 `&mut` R17 已修；嵌套兄弟字段 R18 已修；下标后嵌套兄弟字段 `&mut` R19 已修；深层兄弟/写兄弟矩阵锁定 R20；含 `&mut` 嵌套聚合复制出地点 R21 保守部分收口（IR-83 OPEN）；裸局部聚合移出后源再用 R22 收口；元素来源→字段/元素目标 + 调用实参移动 + 条件/循环重初始化 R23 收口；元素目标←字段来源 + 路径敏感 may-moved R24 收口；字段/元组部分移动 + 容器 API 裸局部移动 + 字段路径 CFG 敏感 R25 收口；实参/聚合字段部分移动 + 容器字段/元素/解引用来源移动 R26 收口；`vec_get` 聚合元素 + 格式字段读取 R27 收口（IR-83 OPEN）**；**B8/P32 归档（R22–R29；R30–R31 未跑）**；B8 归档 29/40；B7 归档 29/40；**B9 27/40**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；无发布；L2。

## 7. 边界（诚实）
- **P35g 补记（D304；R27 复核）**：P35g `24efdd55` 复核 R27 **无新残留 FN**；保守 FP：`vec_get(vv,0).inner.r.a`（字段读/格式化读；Rust 允）R26/R27 均拒（Man 按 `VecGet` 复制整聚合保守拒）→ R28+；`return t.0`/`return w` GAP；`VecExtend`/嵌套 `Vec<Vec<W2>>`/`HashMapGet`、复杂/循环重初始化、闭包 env 字段 → R28+。R28 已收口 `vec_extend` 聚合切片（见 `b9-r28-vec-extend-slice-and-closure-2026-12-27.md`）；`vec_get(...).inner` 字段读 FP 保持→R29+。
- **R27 性质**：`vec_get` 值聚合元素复制出（E0507）+ 格式实参字段读取（E0382）收口；**IR-83 保持 OPEN（未关闭；Lead/verify 决定关闭）**；return-ref 生命周期 GAP、未覆盖容器路径/复杂重初始化 → R28+；不自行关闭 IR、不新开 IR、不宣称 v57；不重开 verify/P34；不代签。
- R7–R26 全部保持；`borrow_soundness` 157/157；`checks` 406；`real_bench` 通过；R-12 11/11；示例 19 正确；clippy 通过；evidence OK（B2 157/checks 406）。
- IR-78/IR-79/IR-80/IR-81/IR-82 保持 CLOSED_BY_REVIEW（不重开）；S7 保持允；R25–R29 保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R27 未 clean/未独立复核**（`5037e4ca` 门 895.4s/1889/CI `52048421279` success/回填）；**IR-83 保持 OPEN（D282/D287/D289/D292；未关闭）**；**P35=B9 R21–R30（R21–R26 clean；R27 完成待核；R28–R30 待；P35 复核 R27/verify R27 待）**；**B9-R28–R40 待**。
