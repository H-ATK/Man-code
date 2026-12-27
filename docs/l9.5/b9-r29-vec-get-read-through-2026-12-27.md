# B9-R29（`vec_get` 值聚合的共享标量读链收口——P35g FP；可变/整体使用保持拒；P35=B9 R21–R30）——2026-12-27

> **状态**：实现/测试完成；门/CI 回填 §6；**D308：CI 清盘修复验证（`2f97fb82`→`41b8d0ff` run `52055687562` 4/4；D306 根因=私有 runner 磁盘满；保持私有）**；**D307：R27 clean 由 Lead 记（verify R27 `da260a35`）；B9 27/40 clean；R28 未 clean**；**D301：R25/R26 clean（verify `7fecac60`）**；**D293：状态文件瘦身；D291/D296–D299 Gitee 镜像；D302/D303 GitHub 11 私有+2 公开**；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；**B9 28/40；B9-R29 WIP→本报告收口**；**P35=B9 R21–R30（R21–R27 clean；R28 完成；R29 本轮；R30 待）**；**B9-R29 未 clean/未独立复核**；**P35h 2A/verify R28、P35 复核 R29/verify R29 待**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS**；**P34=B9 R11–R20 收口 10/10（终稿 `c2c632e2`；verify 354 checks）**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；D179/D180；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs`（`vec_get_reads_only` 只读链分析；B7-R17 内部临时源放行）+ `crates/lanc/tests/borrow_soundness.rs`（新 R29 测试）；测试 **1890→1891**；`borrow_soundness` 158→**159**；`checks` 406 不变；诊断码 102。

## 1. 背景（B9-R29；基线 B9-R28 `f0c8a803`；P35g 报告）
- **P35g 保守 FP**：`let z: i64 = vec_get(vv, 0usize).inner.r.a`、`print("@{vec_get(vv,0).inner.r.a}")` 等 `vec_get` 值聚合的**字段读/格式化读** R26/R27 均拒（R27 对值聚合 `VecGet` 一律拒；rustc 允：`vv[0].inner.r.a` 只读；Man 按 `VecGet` 复制整聚合保守拒）→ R29+。
- **MIR 观察**：读嵌套字段时 lowering 会先把中间值聚合/`&mut` 字段复制进内部临时（`_t = vec_get`；`_u = copy _t.inner`；`_v = copy _u.r`；随后标量读 `_v.a` 等）；B7-R17「内部临时 ← 投影 `&mut`」原本一律拒，需对**内部临时源**（非用户可见）放行只读链。
- **仍应拒**：绑定/整体移动（`let w: W2 = vec_get(..)`、`let h: Wn = vec_get(..).inner`）、按值传参（`take_wn(vec_get(..).inner)`）、可变借用/方法（`vec_get(..).inner.r.bump(1)`；复制 `&mut` 进临时后可变借用会别名）、无使用绑定（`let w = vec_get..`）、索引读等（E0507 族）。

## 2. 修（`crates/l-borrow/src/check.rs` R29）
- **`vec_get_reads_only(root)` 只读链**：先求 `safe` 集——内部临时（`!user_local`）若由 `safe` 根的**字段链**（全 Field、非空）复制而来且叶为值聚合或 `&mut` 引用（`chain_leaf`），则加入 `safe`；不动点。再扫描全部语句/终结符：`safe` 根上只允许**标量读**（`Use`/`Ref` 共享且叶非值聚合/非 `&mut`、无 Index）与 `Format/Print/Kprint/FormatInto` 的标量操作数；绑定/整体/传参/可变借用/写 `safe` 根/Drop/return/switch/索引等一律判坏；至少一次读。`VecGet` 值聚合拒条件改为 `is_agg_val(*elem) && !(internal && vec_get_reads_only(root))`。
- **B7-R17 内部临时源放行**：`check_mut_ref_copy_out` 的「内部临时 ← 投影 `&mut`」仅当源为**用户可见**（`!is_internal_name(f, src)`）时拒；内部临时源（`_v = copy _u.r`）放行（与 B7-R14 对内部裸源的既有豁免对称）；用户可见复制仍拒。
- 保持：R21–R28 全部；`VecGet` 绑定/整体/传参/可变借用/无使用仍拒；`Vec<&mut i64>` 重借用保持允；`sort_heap`/`real_bench`；IR-83 不关闭；不新开 IR；诊断码 102；`checks` 406。

## 3. 行为（实测；rustc 1.100.1）
| 用例 | R29 前 | R29 后 | rustc |
|---|---|---|---|
| `let z: i64 = vec_get(vv,0).inner.r.a`；`print("@{vec_get(vv,0).inner.r.a}")`；`+ 1`；`&vec_get(vv,0).inner.r.a`（共享标量引用） | 拒（P35g FP） | **允** | 允 |
| `let w: W2 = vec_get(vv,0)`；`let h: Wn = vec_get(vv,0).inner`；`take_wn(vec_get(vv,0).inner)`；`vec_get(vv,0).inner.r.bump(1)`；`let w = vec_get..` 无使用 | 拒 | **保持拒**（E0507 族） | E0507 |
| 标量 `Vec<i64>` `vec_get`；`Vec<&mut i64>` 的 `&mut *vec_get(v,i)`；R7–R28 全部；`sort_heap`/`real_bench` | 允 | **保持允** | 允 |

## 4. 边界（诚实）
- **R29 收口**：`vec_get` 值聚合的共享标量读链（字段读/格式化读/共享标量引用）由拒改允（P35g FP 修复）；绑定/整体/传参/可变借用/无使用/索引读保持拒；B7-R17 内部临时源放行（用户可见复制仍拒）。
- **仍为保守 FP/边界（→R30+）**：
  - 闭包整根 env 捕获：字段部分移动后闭包读目标/兄弟字段被拒（Man env 复制整根；Rust 2021 不相交捕获允）→ 保守 FP；
  - `vec_get(vv,0).arr[0]`（字段后 Index）保守拒（P35g 仅标量链；R30+ 或记录为边界）；
  - `return t.0`/`return w` 等返回含引用聚合函数由「函数不能返回引用（v1 无生命周期）」拒（**GAP-03 边界，非本族 FN**）；
  - Vec-of-agg 嵌套 `Vec<Vec<W2>>`/`HashMapGet`/`VecExtend` 其余路径；更细部分重初始化/循环内重初始化；其余未覆盖 Rvalue 变体；
  - `Vec<&mut i64>` 重借用/标量 `vec_get`/`vec_remove`/`vec_pop` 保持既有语义。
- 无其它新 FP/FN；R7–R28 全部保持；`borrow_soundness` 159/159；`checks` 406；`real_bench`/`sort_heap` 通过；17 套件全绿；R-12 11/11；示例 19 正确。

## 5. 测试
- 新增 `aggregate_vec_get_read_through_r29`（**5 允 + 5 拒**）：允 `vec_get(vv,0).inner.r.a` 读、格式化读、`+1`、共享标量引用、标量 `vec_get`；拒绑定整体、绑定值聚合字段、按值传参、可变借用/方法、绑定无使用。
- R21–R28 测试保持（R28 4+6；R27 6+5；R26 9+12；R25 10+10；R24 7+5；R23 5+8；R22 3+7；R21 8+5）。
- `borrow_soundness` 158→**159**；总测试 1890→**1891**（1895/6/1889/1891）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 159/159；`l-borrow` 6/6；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；`real_bench` 通过；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 159/checks 406）。
- 探针：`%TEMP%\b9r29-probe`（字段读/格式化读/+1/共享标量引用/可变 bump/传参/绑定整体/绑定字段/索引读）；rustc 对照（`vv[0].inner.r.a` 读允；`let w = vv[0]` E0507；`vv[0].inner.r.bump()` 允但 Man 复制 &mut 后可变借用拒=保守）。

## 6. 全量门/CI（回填）
- 全量门：**通过：尝试1 `12:50:53–13:06:25`（928.6s ≈15.5min；exit 0；1891 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；contract-all warn=2（0 fail；诊断码 102/属性/关键字/CLI PASS；docs/格式 Step PASS）；孤儿 0）**；开跑 HEAD `9f29ef6b`；门期间无新提交；门/CI 针对 `9f29ef6b`。
- CI：**`9f29ef6b` run `52059086531`：attempt1 failure（仅 windows-latest Tests DAP 时序偶发；linux-full **绿**（D308 清盘生效）、ubuntu/arm 绿）→ attempt2（rerun failed）completed/success 4/4（windows/linux-full/ubuntu/arm 全绿）**；**后续 head `f1c06c70`（含 R29 代码 + D310/D311 docs）run `52060732333` = success 4/4（D311 note）**；release 未触发；**B9-R29 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；linux-full 清盘修复已生效（D308；保持私有；API 经已存凭据）；无发布；P0 不 waiver；L2。
- **IR-83 [P0] OPEN（D282/D287/D289/D292；v56 83/OPEN 8：P0 4 IR-01/02/03/83；P2 4；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；closed 67；P0 45/41 闭；不变；不关闭、不新开 IR）**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS**；**P34=B9 R11–R20 收口 10/10（终稿 `c2c632e2`；verify 354 checks；R20 clean）**；**P35=B9 R21–R30（R21–R27 clean；R28 完成；R29 本轮；R30 待；P35h 2A/verify R28、P35 复核 R29/verify R29 待）**；**array X3/X4 已收口（R7）；动态下标 RB4 已收口（R8）；字段读下标无关根放行（R9）；无关根实参 R10 已修；死亡借用根 R11 已修；活跃共享借用 R12 已修；Vec 共享+读 R13 已修；结构兄弟字段 R14 已修；同字段名跨数组字段 R15 已修；Vec 死亡可变持有者 R16 已修；字段引用链兄弟区 `&mut` R17 已修；嵌套兄弟字段 R18 已修；下标后嵌套兄弟字段 `&mut` R19 已修；深层兄弟/写兄弟矩阵锁定 R20；含 `&mut` 嵌套聚合复制出地点 R21 保守部分收口（IR-83 OPEN）；裸局部聚合移出后源再用 R22 收口；元素来源→字段/元素目标 + 调用实参移动 + 条件/循环重初始化 R23 收口；元素目标←字段来源 + 路径敏感 may-moved R24 收口；字段/元组部分移动 + 容器 API 裸局部移动 + 字段路径 CFG 敏感 R25 收口；实参/聚合字段部分移动 + 容器字段/元素/解引用来源移动 R26 收口；`vec_get` 聚合元素 + 格式字段读取 R27 收口；`vec_extend` 聚合切片 + 闭包边界 R28 收口；`vec_get` 值聚合只读链 R29 收口（IR-83 OPEN）**；**B8/P32 归档（R22–R29；R30–R31 未跑）**；B8 归档 29/40；B7 归档 29/40；**B9 29/40**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；无发布；L2。

## 7. 边界（诚实）
- **R30 补记（R30 收口）**：R29 §4 残留 FP——`vec_get(vv,0).arr[0].inner.r.a`（Index 字段元素读）/格式化读 R29 拒；R30 以 `scalar_read` 允许 Index + `safe` 边允许 Field|Index 收口（见 `b9-r30-vec-get-index-read-2026-12-27.md`）；绑定/传参/可变借用/整体仍拒。
- **R29 性质**：`vec_get` 值聚合共享标量读链（P35g FP 修复）；可变/整体/传参/绑定仍拒；**IR-83 保持 OPEN（未关闭；Lead/verify 决定关闭）**；闭包整根 env 捕获 FP、`vec_get(...).arr[0]` Index 读、return-ref 生命周期 GAP、Vec-of-agg/复杂重初始化 → R30+；不自行关闭 IR、不新开 IR、不宣称 v57；不重开 verify/P34；不代签。
- R7–R28 全部保持；`borrow_soundness` 159/159；`checks` 406；`real_bench` 通过；R-12 11/11；示例 19 正确；clippy 通过；evidence OK（B2 159/checks 406）。
- IR-78/IR-79/IR-80/IR-81/IR-82 保持 CLOSED_BY_REVIEW（不重开）；S7 保持允；R25–R29 保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R29 未 clean/未独立复核**（`9f29ef6b` 门 928.6s/1891；CI attempt2 4/4；回填）；**IR-83 保持 OPEN（D282/D287/D289/D292；未关闭）**；**P35=B9 R21–R30（R21–R27 clean；R28 完成；R29 完成；R30 待；P35h 2A/verify R28、P35i 预报告 `1a26b2d8`/verify R29 待）**；**B9-R30–R40 待**。
