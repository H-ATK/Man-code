# B9-R32（闭包捕获后使用按「捕获路径重叠」判定——捕获后移出不相交字段允；D318 FP 收口；P36）——2026-12-27

> **状态**：实现/测试完成；门/CI 回填 §6；**D319：docs task-109 验收 `f17cad11`；B9 30/40；R31 收口 `4bd0e45c`/回填 `5e65507f`（门 954.0s/1893；CI attempt1 `52069690900` 4/4；D318 预报告）；R32 未起**；**D317：P35 终稿 `e5dcab73` 验收（B9 R21–R30 10/10；verify 10/10；IR-83 OPEN）**；**D316：R30 clean；B9 30/40 clean；P35 verify 10/10**；**D313：R28/R29 clean（verify `16839a90`）**；**D311：R29 收口（`9f29ef6b`/回填 `7cad988a`）**；**D310：命名 ManTerm（`manterm`/`mterm`）、ManShell（`mansh`）；`CLI` 仅通用术语；未实现/未冻结**；**D308：CI 清盘修复验证（`2f97fb82`→`41b8d0ff` 4/4；D306 私有 runner 磁盘满；保持私有）**；**D307：R27 clean（verify `da260a35`）**；**D301：R25/R26 clean（verify `7fecac60`）**；**D293：状态文件瘦身**；**D291/D296–D299 Gitee 镜像；D302/D303 GitHub 11 私有+2 公开**；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；**B9 31/40；B9-R32 WIP→本报告收口（P36）**；**P35=B9 R21–R30 完成/clean 10/10（P35 终稿 `e5dcab73` 验收；verify 10/10）**；**P36=B9 R31–R40（R31 完成；R32 本轮；P36a 待 R31–R32；verify R31/R32 待；R33–R40 待；tasks 110–112）**；**B9-R32 未 clean/未独立复核**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS**；**P34=B9 R11–R20 收口 10/10（终稿 `c2c632e2`；verify 354 checks）**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；D179/D180；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs`（`check_closure_mut_capture` 接收 `fns`；`closure_paths`；`stmt_paths_for_root`/`place_field_prefix`/`paths_overlap`；捕获源为含 `&mut` 聚合时按路径重叠判定）+ `crates/lanc/tests/borrow_soundness.rs`（新 R32 测试）；测试 **1893→1894**；`borrow_soundness` 161→**162**；`checks` 406 不变；诊断码 102。

## 1. 背景（B9-R32；基线 B9-R31 `4bd0e45c`；D318 新 FP）
- **D318 新 FP（捕获后移出不相交字段）**：`let f = || -> i64 { return sa.arr[0].inner.r.a }; let g: W2 = sa.w; f()`——闭包只捕获 `sa.arr`；之后移动不相交 `sa.w` 到局部；rustc 2021 不相交捕获允；Man `check_closure_mut_capture` 按整根 `sa` 捕获一律拒。
- **仍应拒**：闭包读 `sa.arr` 后写 `sa.arr[..]`（E0506）；闭包读 `sa.w` 后移动 `sa.w`（E0505）；同时读目标+源后移源；整根捕获（`take_sa(sa)`）后移 `sa.w`；R28 捕获后移出（源/目标）。
- **R31 已做**：`check_aggregate_move_uses` 的 env 捕获路径精确化；`check_closure_mut_capture` 仍是整根捕获 → 本次 R32 续修。

## 2. 修（`crates/l-borrow/src/check.rs` R32）
- **`check_closure_mut_capture(f, fns, types, diags)`**：新增 `fns: &[MirFn]`（`check_fn` 已有）；调用点同步。
- **`closure_paths: ClosureCapturePaths`**（`HashMap<(usize,usize), Vec<(u32, Vec<String>)>>`）：对每个 `aggregate closure { fn#id, copy env }`，找 env 定义 `aggregate (T...) { copy cap_src... }` 与闭包体 `fns[id]`；`closure_capture_paths` 给出各 cap 的字段前缀 → 映射为 `(cap_src_root, path)`；未见读取→整根 `[]`。
- **捕获后使用判定**：`check_closure_mut_capture` 第一循环（捕获源 `q`）中，若 `local_is_aggregate(f, types, q)`（含 `&mut` 聚合，如 `sa`）→ 用 `stmt_paths_for_root(f, stmt, q)` 收集该语句对 `q` 的所有使用路径（目标写/值读取/聚合/调用/二元/格式/容器值/Drop/Asm；未覆盖变体按整根保守），与 `closure_paths[(cb,cs)]` 中 `q` 的捕获路径做 `paths_overlap`（空=整根；互为前缀）；无重叠→允许；裸 `&mut` 引用局部（`r`）保持整根拒绝；第二循环（根写/读）保持。
- **辅助**：`place_field_prefix`（根后连续 Field 直到首个 Index/Deref）、`paths_overlap`、`stmt_paths_for_root`；type alias `ClosureCapturePaths`（clippy type_complexity）。
- 保持：R21–R31 全部；R31 闭包 env 精确捕获（`check_aggregate_move_uses`）；`sort_heap`/`real_bench`；IR-83 不关闭；不新开 IR；诊断码 102；`checks` 406。

## 3. 行为（实测；rustc 1.100.1）
| 用例 | R32 前 | R32 后 | rustc |
|---|---|---|---|
| `let f=|| sa.arr[0].inner.r.a; let g: W2 = sa.w; f()`；arr[1]/格式化读同 | 拒（D318 FP） | **允** | 允（2021 不相交捕获） |
| 闭包读 `sa.arr` 后 `sa.arr[1] = sa.w`；`let g=sa.w; sa.arr[1]=g` | 拒 | **保持拒**（写被捕获 arr；E0506） | E0506 |
| 闭包读 `sa.w` 后 `let g: W2 = sa.w`；同时读 arr+w 后移 w | 拒 | **保持拒**（移动被捕获 w；E0505） | E0505 |
| 闭包整根捕获 `take_sa(sa)` 后 `let g: W2 = sa.w`；R28 捕获后移出（源/目标） | 拒 | **保持拒** | E0382/E0505 |
| 闭包正常读；R7–R31 全部；`sort_heap`/`real_bench` | 允 | **保持允** | 允 |

## 4. 边界（诚实）
- **R32 收口**：捕获后使用按捕获路径重叠判定（D318 捕获后移出不相交字段 FP 修复）；写被捕获字段/移动被捕获字段/整根捕获后动字段保持拒。
- **仍为保守 FP/边界（→R33+）**：
  - 闭包捕获后**共享读**同一字段（`sa.arr[0]`；Rust 共享+共享允）仍保守拒（路径重叠不区分读/写）；
  - 闭包捕获后经根 `&mut`（`p1` 等）写仍拒（第二循环整根；保守）；
  - 嵌套闭包/多 cap 保守整根；FnMut/写 env；闭包体经函数调用/间接读 env（未见字段→整根）；
  - `return t.0`/`return w` 等返回含引用聚合函数由「函数不能返回引用（v1 无生命周期）」拒（**GAP-03 边界，非本族 FN**）；
  - Vec-of-agg 嵌套 `Vec<Vec<W2>>`/`HashMapGet`/`VecExtend` 其余路径；更细部分重初始化/循环内重初始化；其余未覆盖 Rvalue 变体。
- 无其它新 FP/FN；R7–R31 全部保持；`borrow_soundness` 162/162；`checks` 406；`real_bench`/`sort_heap` 通过；17 套件全绿；R-12 11/11；示例 19 正确。

## 5. 测试
- 新增 `closure_capture_path_precise_after_capture_r32`（**4 允 + 5 拒**）：允捕获后移动不相交 `sa.w`（arr[0]/arr[1]/格式化读）、无移动；拒写被捕获 arr、move 到 arr、移动被捕获 w、同时读目标+源后移源、整根捕获后移 w。
- R21–R31 测试保持（R31 4+5；R30 5+5；R29 5+5；R28 4+6；R27 6+5；R26 9+12；R25 10+10；R24 7+5；R23 5+8；R22 3+7；R21 8+5）。
- `borrow_soundness` 161→**162**；总测试 1893→**1894**（1898/6/1892/1894）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 162/162；`l-borrow` 6/6；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；`real_bench` 通过；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 162/checks 406）。
- 探针：`%TEMP%\b9r32-probe`（A32/R32 系列：捕获后移出不相交/捕获字段移动/写捕获 arr/移到 arr/同时读目标+源/整根捕获/direct take_sa）；rustc 对照（闭包读 `sa.arr` 后移动 `sa.w` 允；写 `sa.arr` E0506；移动 `sa.w` 若闭包读它 E0505；整根 move 后动 E0382）。

## 6. 全量门/CI（回填）
- 全量门：**通过：尝试1 `15:10:01–15:24:18`（853.4s ≈14.2min；exit 0；1894 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；contract-all warn=1（0 fail；诊断码 102/属性/关键字/CLI PASS；docs/格式 Step PASS）；孤儿 0）**；开跑 HEAD `e22917c6`；门期间无新提交；门/CI 针对 `e22917c6`。
- CI：**⚠️ CI 基础设施阻塞（非代码）**：`e22917c6` run `52073235904` attempt1 = failure（4 个 job 全部在 3–8 秒内失败、无任何步骤执行）；**attempt2（rerun failed）同样 2–7 秒内 4/4 失败、无步骤**；同时段 `825d0aff`（D320 docs）及 `df48c448`/`5e65507f`/`b6ca4251`/`f17cad11`/`742e3f64` 等 docs/回填提交均同样瞬失败；**最后成功 = `4bd0e45c`（R31）run `52069690900` 4/4（06:57Z）**；现象符合**私有仓 Actions 分钟/账单/账户限制或平台故障**（非本波代码；本地全量门通过）；**需用户/Lead 决策：核查 GitHub Actions 账单/额度，或临时将 Man-code 转公开（Actions 免费）后重跑；不得跳过 CI**；**R32 CI 未绿→R32 未 clean；P36a 待 CI+复核/verify+Rust 差分矩阵**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；linux-full 清盘修复已生效（D308；保持私有；API 经已存凭据）；无发布；P0 不 waiver；L2。
- **IR-83 [P0] OPEN（D282/D287/D289/D292；v56 83/OPEN 8：P0 4 IR-01/02/03/83；P2 4；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；closed 67；P0 45/41 闭；不变；不关闭、不新开 IR）**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS**；**P34=B9 R11–R20 收口 10/10（终稿 `c2c632e2`；verify 354 checks；R20 clean）**；**P35=B9 R21–R30 完成/clean 10/10（D316/D317；P35 终稿 `e5dcab73` 验收；verify 10/10；verify R30 `ba776101`）**；**P36=B9 R31–R40（R31 完成；R32 本轮；P36a 待 R31–R32；verify R31/R32 待；R33–R40 待；tasks 110–112）**；**array X3/X4 已收口（R7）；动态下标 RB4 已收口（R8）；字段读下标无关根放行（R9）；无关根实参 R10 已修；死亡借用根 R11 已修；活跃共享借用 R12 已修；Vec 共享+读 R13 已修；结构兄弟字段 R14 已修；同字段名跨数组字段 R15 已修；Vec 死亡可变持有者 R16 已修；字段引用链兄弟区 `&mut` R17 已修；嵌套兄弟字段 R18 已修；下标后嵌套兄弟字段 `&mut` R19 已修；深层兄弟/写兄弟矩阵锁定 R20；含 `&mut` 嵌套聚合复制出地点 R21 保守部分收口（IR-83 OPEN）；裸局部聚合移出后源再用 R22 收口；元素来源→字段/元素目标 + 调用实参移动 + 条件/循环重初始化 R23 收口；元素目标←字段来源 + 路径敏感 may-moved R24 收口；字段/元组部分移动 + 容器 API 裸局部移动 + 字段路径 CFG 敏感 R25 收口；实参/聚合字段部分移动 + 容器字段/元素/解引用来源移动 R26 收口；`vec_get` 聚合元素 + 格式字段读取 R27 收口；`vec_extend` 聚合切片 + 闭包边界 R28 收口；`vec_get` 值聚合只读链 R29 收口；`vec_get` 只读链 Index 读 R30 收口；闭包 env 精确捕获 R31 收口；闭包捕获后使用按路径重叠判定 R32 收口（IR-83 OPEN）**；**B8/P32 归档（R22–R29；R30–R31 未跑）**；B8 归档 29/40；B7 归档 29/40；**B9 32/40**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；无发布；L2。

## 7. 边界（诚实）
- **R32 性质**：闭包捕获后按路径判定（D318 FP）收口；**IR-83 保持 OPEN（未关闭；Lead/verify 决定关闭）**；`return t.0`/`return w` GAP、Vec-of-agg/复杂重初始化、嵌套闭包/FnMut → R33+；不自行关闭 IR、不新开 IR、不宣称 v57；不重开 verify/P34；不代签。
- R7–R31 全部保持；`borrow_soundness` 162/162；`checks` 406；`real_bench` 通过；R-12 11/11；示例 19 正确；clippy 通过；evidence OK（B2 162/checks 406）。
- IR-78/IR-79/IR-80/IR-81/IR-82 保持 CLOSED_BY_REVIEW（不重开）；S7 保持允；R25–R31 保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R32 未 clean/未独立复核**（`e22917c6` 门 853.4s/1894 PASS；**CI 基础设施阻塞**（4 job 瞬失败/无步骤；attempt2 同；最后成功 R31）；回填）；**IR-83 保持 OPEN（D282/D287/D289/D292；未关闭）**；**P35=B9 R21–R30 完成/clean 10/10（D316/D317；P35 终稿 `e5dcab73` 验收；verify 10/10）**；**P36=B9 R31–R40（R31 完成；R32 完成待核；P36a 待 CI+复核/verify+Rust 差分矩阵；R33–R40 待；P36b=R33–R36 先交矩阵）**。
