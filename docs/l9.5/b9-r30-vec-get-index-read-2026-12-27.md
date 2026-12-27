# B9-R30（`vec_get` 只读链的 Index 读——`vec_get(vv,0).arr[0].inner.r.a`；R29 §4 FP；P35=B9 R21–R30）——2026-12-27

> **状态**：实现/测试完成；门/CI 回填 §6；**D311：R29 收口 29/40（`9f29ef6b`/回填 `7cad988a`；门 928.6s/1891；CI attempt1 windows DAP 偶发→attempt2 run `52059086531` 4/4；后续 `f1c06c70` run `52060732333` 4/4；P35i 预报告 `1a26b2d8`；R28/R29 verify 待）；R30 未起**；**D310：用户批准命名——终端 `ManTerm`（`manterm`/`mterm`）、Shell `ManShell`（`mansh`）；`CLI` 仅通用术语；未实现/未冻结**；**D308：CI 清盘修复验证（`2f97fb82`→`41b8d0ff` run `52055687562` 4/4；D306 根因=私有 runner 磁盘满；保持私有）**；**D307：R27 clean（verify `da260a35`）**；**D301：R25/R26 clean（verify `7fecac60`）**；**D293：状态文件瘦身**；**D291/D296–D299 Gitee 镜像；D302/D303 GitHub 11 私有+2 公开**；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；**B9 29/40；B9-R30 WIP→本报告收口**；**P35=B9 R21–R30（R21–R27 clean；R28 完成；R29 完成；R30 本轮；P35h 2A `c1318172`/verify R28、P35i 预报告 `1a26b2d8`/verify R29 待）**；**B9-R30 未 clean/未独立复核**；**P35 复核 R30/verify R30 待**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS**；**P34=B9 R11–R20 收口 10/10（终稿 `c2c632e2`；verify 354 checks）**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；D179/D180；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs`（`vec_get_reads_only`：`scalar_read` 允许 Index；只读链 `safe` 边允许 Field|Index）+ `crates/lanc/tests/borrow_soundness.rs`（新 R30 测试）；测试 **1891→1892**；`borrow_soundness` 159→**160**；`checks` 406 不变；诊断码 102。

## 1. 背景（B9-R30；基线 B9-R29 `9f29ef6b`；R29 §4 FP）
- **R29 §4 残留 FP**：`vec_get(vv, 0usize).arr[0].inner.r.a`、`print("@{vec_get(vv,0).arr[0].inner.r.a}")`（`SA2 { arr: [W2;2], w: W2, ix: [i64;2] }`）R29 拒；rustc 允：`vv[0].arr[0].inner.r.a` 只读。根因：`vec_get_reads_only` 的 `scalar_read` 与只读链（`safe` 边）拒绝 Index 投影。
- 标量数组读 `vec_get(vv,0).ix[1]`、字段读 `vec_get(vv,0).w.inner.r.a` R29 已允；绑定/传参/可变借用/整体仍拒（E0507 族）。

## 2. 修（`crates/l-borrow/src/check.rs` R30）
- **`scalar_read` 允许 Index**：标量读不再排除 `Projection::Index`（`vec_get(vv,0).arr[0].inner.r.a`、`ix[1]` 等只读）；仍要求非空投影、叶类型非值聚合/非 `&mut`。
- **只读链 `safe` 边允许 Field|Index**：`vec_get_reads_only` 的 `safe` 不动点与 `field_copy_def` 的投影条件由「全 Field」改为「`Field | Index`」——`_u = copy _t.arr`、`_v = copy _u[0]` 等中间复制仍只读追踪；写/可变借用/传参/绑定/整体仍判坏。
- 保持：R21–R29 全部；`vec_get` 绑定/元素聚合/整体/传参/可变借用/无使用仍拒；`Vec<&mut i64>` 重借用；`sort_heap`/`real_bench`；IR-83 不关闭；不新开 IR；诊断码 102；`checks` 406。

## 3. 行为（实测；rustc 1.100.1）
| 用例 | R30 前 | R30 后 | rustc |
|---|---|---|---|
| `vec_get(vv,0).arr[0].inner.r.a`；`print("@{vec_get(vv,0).arr[0].inner.r.a}")`；`+ 1` | 拒（R29 §4 FP） | **允** | 允 |
| `vec_get(vv,0).ix[1]`；`vec_get(vv,0).w.inner.r.a`；R29 只读链用例 | 允 | **保持允** | 允 |
| `let w: W2 = vec_get(vv,0).arr[0]`；`let w: SA2 = vec_get(vv,0)`；`let h: Wn = vec_get(vv,0).w.inner`；`take_w2(vec_get(vv,0).arr[0])`；`vec_get(vv,0).arr[0].inner.r.bump(1)` | 拒 | **保持拒**（E0507 族） | E0507 |
| `vec_get(..).arr[0].. = ..` 写（非地点） | 拒（E-NOT-A-PLACE） | 保持拒 | 拒 |
| R7–R29 全部；`sort_heap`/`real_bench`；R-12；示例 19 | — | 保持一致 | — |

## 4. 边界（诚实）
- **R30 收口**：`vec_get` 只读链的 Index 字段元素读（P35g/R29 §4 FP）；`scalar_read` 允许 Index；`safe` 边允许 Field|Index；绑定/传参/可变借用/整体/元素聚合保持拒。
- **仍为保守 FP/边界（→R31+）**：
  - 闭包整根 env 捕获：字段部分移动后闭包读目标/兄弟字段被拒（Man env 复制整根；Rust 2021 不相交捕获允）→ 保守 FP（需闭包细分捕获，跨闭包 lowering）；
  - `return t.0`/`return w` 等返回含引用聚合函数由「函数不能返回引用（v1 无生命周期）」拒（**GAP-03 边界，非本族 FN**）；
  - Vec-of-agg 嵌套 `Vec<Vec<W2>>`/`HashMapGet`/`VecExtend` 其余路径；更细部分重初始化/循环内重初始化；其余未覆盖 Rvalue 变体；
  - `Vec<&mut i64>` 重借用/标量 `vec_get`/`vec_remove`/`vec_pop` 保持既有语义。
- 无其它新 FP/FN；R7–R29 全部保持；`borrow_soundness` 160/160；`checks` 406；`real_bench`/`sort_heap` 通过；17 套件全绿；R-12 11/11；示例 19 正确。

## 5. 测试
- 新增 `aggregate_vec_get_index_read_through_r30`（**5 允 + 5 拒**）：允 `vec_get(vv,0).arr[0].inner.r.a` 读/格式化读/`+1`、标量数组读 `ix[1]`、字段读 `w.inner.r.a`；拒绑定元素聚合/整体/值聚合字段、按值传参、可变借用/方法。
- R21–R29 测试保持（R29 5+5；R28 4+6；R27 6+5；R26 9+12；R25 10+10；R24 7+5；R23 5+8；R22 3+7；R21 8+5）。
- `borrow_soundness` 159→**160**；总测试 1891→**1892**（1896/6/1890/1892）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 160/160；`l-borrow` 6/6；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；`real_bench` 通过；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 160/checks 406）。
- 探针：`%TEMP%\b9r30-probe`（A30/R30 系列：arr 元素字段读/格式化读、标量数组读、w 字段读、绑定元素聚合/整体/字段聚合、传参、可变 bump、写）；rustc 对照（`vv[0].arr[0].inner.r.a` 读允；`let w = vv[0].arr[0]` E0507；`bump` 允但 Man 复制后可变借用=保守拒）。

## 6. 全量门/CI（回填）
- 全量门：**通过：尝试1 `13:41:51–13:58:02`（967.2s ≈16.1min；exit 0；1892 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；contract-all warn=2（0 fail；诊断码 102/属性/关键字/CLI PASS；docs/格式 Step PASS）；孤儿 0）**；开跑 HEAD `2a3996de`；门期间无新提交；门/CI 针对 `2a3996de`。
- CI：**`2a3996de` run `52064220697`：attempt1 failure（仅 windows-latest Tests DAP 时序偶发；linux-full/ubuntu/arm 绿）→ attempt2（rerun failed）completed/success 4/4（windows/linux-full/ubuntu/arm 全绿）**；release 未触发；**B9-R30 CI/回填完成**；**B9-R28/R29 clean 由 Lead 记（D313；verify R28–R29 批次 `16839a90`；P35h/P35i 2A `89376923`）**；**P35j 报告 `d82aa4ba`（R30 代码层通过；非终稿）；P35j/P35 终稿与 verify R30 待；R31–R40 属 P36**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；linux-full 清盘修复已生效（D308；保持私有；API 经已存凭据）；无发布；P0 不 waiver；L2。
- **IR-83 [P0] OPEN（D282/D287/D289/D292；v56 83/OPEN 8：P0 4 IR-01/02/03/83；P2 4；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；closed 67；P0 45/41 闭；不变；不关闭、不新开 IR）**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS**；**P34=B9 R11–R20 收口 10/10（终稿 `c2c632e2`；verify 354 checks；R20 clean）**；**P35=B9 R21–R30（R21–R27 clean；R28 完成；R29 完成；R30 本轮；P35h 2A `c1318172`/verify R28、P35i 预报告 `1a26b2d8`/verify R29 待）**；**array X3/X4 已收口（R7）；动态下标 RB4 已收口（R8）；字段读下标无关根放行（R9）；无关根实参 R10 已修；死亡借用根 R11 已修；活跃共享借用 R12 已修；Vec 共享+读 R13 已修；结构兄弟字段 R14 已修；同字段名跨数组字段 R15 已修；Vec 死亡可变持有者 R16 已修；字段引用链兄弟区 `&mut` R17 已修；嵌套兄弟字段 R18 已修；下标后嵌套兄弟字段 `&mut` R19 已修；深层兄弟/写兄弟矩阵锁定 R20；含 `&mut` 嵌套聚合复制出地点 R21 保守部分收口（IR-83 OPEN）；裸局部聚合移出后源再用 R22 收口；元素来源→字段/元素目标 + 调用实参移动 + 条件/循环重初始化 R23 收口；元素目标←字段来源 + 路径敏感 may-moved R24 收口；字段/元组部分移动 + 容器 API 裸局部移动 + 字段路径 CFG 敏感 R25 收口；实参/聚合字段部分移动 + 容器字段/元素/解引用来源移动 R26 收口；`vec_get` 聚合元素 + 格式字段读取 R27 收口；`vec_extend` 聚合切片 + 闭包边界 R28 收口；`vec_get` 值聚合只读链 R29 收口；`vec_get` 只读链 Index 读 R30 收口（IR-83 OPEN）**；**B8/P32 归档（R22–R29；R30–R31 未跑）**；B8 归档 29/40；B7 归档 29/40；**B9 30/40**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；无发布；L2。

## 7. 边界（诚实）
- **R30 性质**：`vec_get` 只读链 Index 读（R29 §4 FP）收口；**IR-83 保持 OPEN（未关闭；Lead/verify 决定关闭）**；闭包整根 env 捕获 FP、return-ref 生命周期 GAP、Vec-of-agg/复杂重初始化 → R31+；不自行关闭 IR、不新开 IR、不宣称 v57；不重开 verify/P34；不代签。
- R7–R29 全部保持；`borrow_soundness` 160/160；`checks` 406；`real_bench` 通过；R-12 11/11；示例 19 正确；clippy 通过；evidence OK（B2 160/checks 406）。
- IR-78/IR-79/IR-80/IR-81/IR-82 保持 CLOSED_BY_REVIEW（不重开）；S7 保持允；R25–R29 保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R30 未 clean/未独立复核**（`2a3996de` 门 967.2s/1892；CI attempt2 4/4；回填）；**IR-83 保持 OPEN（D282/D287/D289/D292；未关闭）**；**P35=B9 R21–R30 完成（R21–R29 clean（D301/D307/D313；verify R28–R29 `16839a90`）；R30 完成待核；P35j `d82aa4ba`；P35j/P35 终稿与 verify R30 待）**；**B9-R31–R40 待（R31–R40 属 P36；最后 10 轮）**。
