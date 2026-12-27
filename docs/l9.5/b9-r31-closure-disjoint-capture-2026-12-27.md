# B9-R31（闭包 env 精确捕获：按闭包体实际字段路径检查——Rust 2021 不相交捕获；P35h/P35j 闭包整根 env FP 收口；P36 首轮）——2026-12-27

> **状态**：实现/测试完成；门/CI 回填 §6；**D314：R30 收口 30/40（`2a3996de`/回填 `2b6f35ea`；门 967.2s/1892；CI attempt2 `52064220697` 4/4；P35j `d82aa4ba`；P35j/P35 终稿与 verify R30 待）；R31–R40 属 P36（最后 10 轮）**；**D313：R28/R29 clean（verify R28–R29 批次 `16839a90`；P35h/P35i 2A `89376923`）**；**D311：R29 收口 29/40（`9f29ef6b`/回填 `7cad988a`；P35i 预报告 `1a26b2d8`）**；**D310：命名 ManTerm（`manterm`/`mterm`）、ManShell（`mansh`）；`CLI` 仅通用术语；未实现/未冻结**；**D308：CI 清盘修复验证（`2f97fb82`→`41b8d0ff` run `52055687562` 4/4；D306 根因=私有 runner 磁盘满；保持私有）**；**D307：R27 clean（verify `da260a35`）**；**D301：R25/R26 clean（verify `7fecac60`）**；**D293：状态文件瘦身**；**D291/D296–D299 Gitee 镜像；D302/D303 GitHub 11 私有+2 公开**；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；**B9 30/40；B9-R31 WIP→本报告收口（P36 首轮）**；**P35=B9 R21–R30 完成（R21–R29 clean；R30 待核；P35j `d82aa4ba`；P35j/P35 终稿与 verify R30 待）**；**P36=B9 R31–R40（R31 本轮；R32–R40 待）**；**B9-R31 未 clean/未独立复核**；**P36 复核 R31/verify R31 待**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS**；**P34=B9 R11–R20 收口 10/10（终稿 `c2c632e2`；verify 354 checks）**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；D179/D180；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs`（`check_aggregate_move_uses` 接收 `fns`；`closure_capture_paths`；env 定义语句用精确捕获路径参与 `field_hit`）+ `crates/lanc/tests/borrow_soundness.rs`（新 R31 测试）；测试 **1892→1893**；`borrow_soundness` 160→**161**；`checks` 406 不变；诊断码 102。

## 1. 背景（B9-R31；P36 首轮；基线 B9-R30 `2a3996de`；P35h/P35j 闭包 FP）
- **P35h/P35j 观察的 FP**：`sa.arr[0] = sa.w; let f = || -> i64 { return sa.arr[0].inner.r.a }; f()`——Man 闭包 env 复制**整根** `sa`；`sa.arr[0]=sa.w` 后 env 整根捕获被「已移动字段 `sa.w`」命中 → 拒；rustc 2021 不相交捕获只捕获 `sa.arr` → 允。
- **现状（R28–R30）**：`env` 聚合语句 `_34 = aggregate (SA,) { copy _13 }` 的 `agg_collect_place_paths` 产生 `(sa, [])`（整根）→ `field_hit` 被 `(sa, ["w"])` 命中。
- **Rust 语义**：闭包捕获是**按路径**的（`sa.arr[0]` 读只捕获 `sa.arr`）；移出 `sa.w` 后闭包只读 `sa.arr[0]` 允；读 `sa.w` 拒（E0382）；捕获后移出仍拒（E0505）；闭包内 `let x: W2 = sa.arr[0]` 仍拒（E0508）。

## 2. 修（`crates/l-borrow/src/check.rs` R31）
- **`check_aggregate_move_uses(f, fns, types, diags)`**：新增 `fns: &[MirFn]`（`check_fn` 已有）；`check_fn` 调用点同步。
- **`closure_capture_paths(body: &MirFn) -> Vec<(usize, Vec<String>)>`**：闭包体入口把 env 各 `capK` 载入临时（`_1 = _0.*.capK`，可能复制传递）；随后按字段访问（`_1.arr[0]...`）。收集 `(cap_idx, 字段前缀)`：字段前缀 = 根后连续 `Field` 名直到首个 Index/Deref；整根使用（`return _1`/传参）→ 空前缀；未见读取由调用方按整根保守。覆盖 Use/Ref/Aggregate/Call/Binary/Unary/Cast/Format/Print/Kprint/FormatInto/容器值/Drop/SwitchInt/Return。
- **env 精确路径**：在 `check_aggregate_move_uses` 内建 `env_cap_paths`：对每个 `aggregate closure { fn#id, copy env_temp }`，找 `env_temp` 定义 `aggregate (T0,T1,...) { copy cap_src... }` 与闭包体 `fns[id]`；env 第 i 字段的捕获路径 = 闭包体中 `cap i` 的路径（未见→整根 `[]`）。诊断循环中 env 聚合语句改用该路径表参与 `field_hit`（其余语句仍 `agg_collect_place_paths`）。
- 效果：`(sa, ["arr"])` 不被 `(sa, ["w"])` 命中 → 目标读允；`(sa, ["w"])` 命中 → 源读拒；闭包捕获后移出仍由 `check_closure_mut_capture` 拒；闭包内元素聚合绑定仍由 E0508 规则拒。
- 保持：R21–R30 全部；非闭包聚合/字段移动追踪不变；`sort_heap`/`real_bench`；IR-83 不关闭；不新开 IR；诊断码 102；`checks` 406。

## 3. 行为（实测；rustc 1.100.1）
| 用例 | R31 前 | R31 后 | rustc |
|---|---|---|---|
| `sa.arr[0]=sa.w; let f=|| -> i64 { sa.arr[0].inner.r.a }; f()`（target 读）；arr[1]；格式化读 | 拒（FP） | **允** | 允（2021 不相交捕获） |
| `sa.arr[0]=sa.w; || { sa.w.inner.r.a }`（源读）；目标+源同读 | 拒 | **保持拒** | E0382 |
| `let f=|| { sa.w.inner.r.a }; sa.arr[0]=sa.w; f()`；`let f=|| { sa.arr[0].inner.r.a }; sa.arr[0]=sa.w; f()`（捕获后移出） | 拒 | **保持拒**（`check_closure_mut_capture`） | E0505 |
| 闭包内 `let x: W2 = sa.arr[0]`（元素聚合绑定） | 拒 | **保持拒**（E0508/E0507） | E0508 |
| 闭包正常读字段；R7–R30 全部；`sort_heap`/`real_bench` | 允 | **保持允** | 允 |

## 4. 边界（诚实）
- **R31 收口**：闭包 env 按闭包体实际字段路径检查（不相交捕获 FP 修复）；源读/捕获后移出/闭包内元素聚合绑定保持拒。
- **仍为保守 FP/边界（→R32+）**：
  - 闭包体经**函数调用/间接**访问 env 字段（闭包体未见字段路径→整根保守→可能误拒；如 `|| use_ref(&sa.w)` 捕获路径经 `Ref` 可识别；经自定义函数取 env 根→整根）；
  - 闭包体**写** env 字段/`&mut` 捕获（`FnMut`）→ 既有 `check_closure_mut_capture` 语义；复杂多 cap 嵌套闭包 → 保守整根；**捕获后移出不相交字段**（闭包只读 `sa.arr`，随后移动 `sa.w` 到无关目标；`check_closure_mut_capture` 按整根捕获 → 保守 FP）→ R32+；
  - `return t.0`/`return w` 等返回含引用聚合函数由「函数不能返回引用（v1 无生命周期）」拒（**GAP-03 边界，非本族 FN**）；
  - Vec-of-agg 嵌套 `Vec<Vec<W2>>`/`HashMapGet`/`VecExtend` 其余路径；更细部分重初始化/循环内重初始化；其余未覆盖 Rvalue 变体；
  - `Vec<&mut i64>` 重借用/标量 `vec_get`/`vec_remove`/`vec_pop` 保持既有语义。
- 无其它新 FP/FN；R7–R30 全部保持；`borrow_soundness` 161/161；`checks` 406；`real_bench`/`sort_heap` 通过；17 套件全绿；R-12 11/11；示例 19 正确。

## 5. 测试
- 新增 `closure_disjoint_capture_after_move_r31`（**4 允 + 5 拒**）：允移出 `sa.w` 后闭包只读 `sa.arr[0]`/`sa.arr[1]`/格式化读、闭包正常读；拒源读、目标+源同读、捕获后移出（源/目标）、闭包内元素聚合绑定。
- R21–R30 测试保持（R30 5+5；R29 5+5；R28 4+6；R27 6+5；R26 9+12；R25 10+10；R24 7+5；R23 5+8；R22 3+7；R21 8+5）。
- `borrow_soundness` 160→**161**；总测试 1892→**1893**（1897/6/1891/1893）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 161/161；`l-borrow` 6/6；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；`real_bench` 通过；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 161/checks 406）。
- 探针：`%TEMP%\b9r31-probe`（C31 系列：捕获后移出、移出后源读、移出后目标读、捕获后移出目标、简单闭包；A31/R31 系列：目标读/目标+源/arr1/格式化读/闭包内元素绑定）；rustc 对照（`let f=|| sa.arr[0].inner.r.a` 在 `sa.arr[0]=sa.w` 后允；读 `sa.w` E0382；捕获后移出 E0505；`let x=sa.arr[0]` E0508）。

## 6. 全量门/CI（回填）
- 全量门：**通过：尝试1 `14:35:27–14:51:24`（954.0s ≈15.9min；exit 0；1893 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；contract-all warn=2（0 fail；诊断码 102/属性/关键字/CLI PASS；docs/格式 Step PASS）；孤儿 0）**；开跑 HEAD `4bd0e45c`；门期间无新提交；门/CI 针对 `4bd0e45c`。
- CI：**`4bd0e45c` run `52069690900` = completed/success 4/4（windows/linux-full/ubuntu/arm 全绿；attempt1 一次通过）**；release 未触发；**B9-R31 CI/回填完成**；**P36/R31 预报告（D318；4bd0e45c；无新 FN；新 FP 捕获后移出不相交字段/嵌套闭包/FnMut→R32+）**；**P36a 待 R31–R32；verify R31 待；R32 未起；R32–R40 待**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；linux-full 清盘修复已生效（D308；保持私有；API 经已存凭据）；无发布；P0 不 waiver；L2。
- **IR-83 [P0] OPEN（D282/D287/D289/D292；v56 83/OPEN 8：P0 4 IR-01/02/03/83；P2 4；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；closed 67；P0 45/41 闭；不变；不关闭、不新开 IR）**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS**；**P34=B9 R11–R20 收口 10/10（终稿 `c2c632e2`；verify 354 checks；R20 clean）**；**P35=B9 R21–R30 完成（R21–R29 clean（D301/D307/D313；verify R28–R29 `16839a90`）；R30 收口待核；P35j `d82aa4ba`；P35j/P35 终稿与 verify R30 待）**；**P36=B9 R31–R40（R31 本轮；R32–R40 待）**；**array X3/X4 已收口（R7）；动态下标 RB4 已收口（R8）；字段读下标无关根放行（R9）；无关根实参 R10 已修；死亡借用根 R11 已修；活跃共享借用 R12 已修；Vec 共享+读 R13 已修；结构兄弟字段 R14 已修；同字段名跨数组字段 R15 已修；Vec 死亡可变持有者 R16 已修；字段引用链兄弟区 `&mut` R17 已修；嵌套兄弟字段 R18 已修；下标后嵌套兄弟字段 `&mut` R19 已修；深层兄弟/写兄弟矩阵锁定 R20；含 `&mut` 嵌套聚合复制出地点 R21 保守部分收口（IR-83 OPEN）；裸局部聚合移出后源再用 R22 收口；元素来源→字段/元素目标 + 调用实参移动 + 条件/循环重初始化 R23 收口；元素目标←字段来源 + 路径敏感 may-moved R24 收口；字段/元组部分移动 + 容器 API 裸局部移动 + 字段路径 CFG 敏感 R25 收口；实参/聚合字段部分移动 + 容器字段/元素/解引用来源移动 R26 收口；`vec_get` 聚合元素 + 格式字段读取 R27 收口；`vec_extend` 聚合切片 + 闭包边界 R28 收口；`vec_get` 值聚合只读链 R29 收口；`vec_get` 只读链 Index 读 R30 收口；闭包 env 精确捕获（不相交字段读）R31 收口（IR-83 OPEN）**；**B8/P32 归档（R22–R29；R30–R31 未跑）**；B8 归档 29/40；B7 归档 29/40；**B9 31/40**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；无发布；L2。

## 7. 边界（诚实）
- **R32 补记（R32 收口）**：R31 §4/D318 新 FP（捕获后移出不相交字段）——`let f=|| sa.arr[0].inner.r.a; let g: W2 = sa.w; f()` R31 拒；R32 以 `check_closure_mut_capture` 路径重叠判定（`closure_paths` + `stmt_paths_for_root` + `paths_overlap`）收口（见 `b9-r32-closure-capture-path-precise-2026-12-27.md`）；写/移动被捕获字段、整根捕获后动字段仍拒。
- **R31 性质**：闭包 env 精确捕获（P35h/P35j FP）收口；**IR-83 保持 OPEN（未关闭；Lead/verify 决定关闭）**；`return t.0`/`return w` GAP、Vec-of-agg/复杂重初始化 → R32+；不自行关闭 IR、不新开 IR、不宣称 v57；不重开 verify/P34；不代签。
- R7–R30 全部保持；`borrow_soundness` 161/161；`checks` 406；`real_bench` 通过；R-12 11/11；示例 19 正确；clippy 通过；evidence OK（B2 161/checks 406）。
- IR-78/IR-79/IR-80/IR-81/IR-82 保持 CLOSED_BY_REVIEW（不重开）；S7 保持允；R25–R30 保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R31 未 clean/未独立复核**（`4bd0e45c` 门 954.0s/1893；CI attempt1 4/4；回填）；**IR-83 保持 OPEN（D282/D287/D289/D292；未关闭）**；**P35=B9 R21–R30 完成/clean 10/10（D316/D317；P35 终稿 `e5dcab73` 验收；verify 10/10）**；**P36=B9 R31–R40（R31 完成待核；P36a 待 R31–R32；verify R31 待；R32 未起；R32–R40 待）**。
