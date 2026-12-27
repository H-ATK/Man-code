# B9-R35（P36b 第 3 轮）——D325 同族 FN 修复：闭包体按值移出字段 → 外层源字段移出（G1/G2）；H7/H8 重初始化 = Rust 保守 FN-DIFF——2026-12-27

> **状态**：D320 三波（P36a=R31–R32；P36b=R33–R36；P36c=R37–R40）；**D325（R34 已修 A26）**；**D329/D330：C23/C23b=Rust 保守差异、非 Man FN/P0、接受文档化不修；C12 更正对齐；R34 起 FN=0（2C 32cf8fa2；独立 16/16）**；**D331：函数定位条六点定稿（仅设计、未实现；编辑器首期 EMB/DRV/LIB 不变）**；**D326/D327/D328：编辑器首期仅 EMB/DRV/LIB + 项目中心；函数定位条草案/补；语言 Gate-L 全量不变；现在不写编辑器**；**D321/D324：CI 账单阻塞（Actions job 未启动；最后成功 R31）；离线推进 P36b；R32 未 clean；P36a 阻塞**；**D322：矩阵 8b4d800a 验收；R31 clean（verify `50571964`）**；**D319：docs task-109 验收 `f17cad11`**；**D317：P35 终稿 `e5dcab73` 验收**；**D310：ManTerm/ManShell（未实现）**；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；**B9 34/40；B9-R35 本轮（P36b 第 3 轮）**；**P36=B9 R31–R40（P36a=R31–R32；P36b=R33–R36；P36c=R37–R40；R31 clean；R32 待 CI；R33 矩阵；R34 D325 A26 修复；R35 本轮；R36–R40 待；tasks 110–112）**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS**；**P34=B9 R11–R20 收口 10/10（终稿 `c2c632e2`；verify 354 checks）**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；D179/D180；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. R35 新 FN 与修复（D325 同族；`crates/l-borrow/src/check.rs`）
- **FN（G1/G2；R34 后仍允；R29–R34 预存）**：
  - `let f = || -> i64 { return take_wn(sa.w.inner) }; let z = f(); let t = sa.w.inner.r.a;`
  - `let f = || -> i64 { return take_w2(sa.w) }; let z = f(); let t = sa.w.inner.r.a;`
  - 闭包体把字段**按值移入闭包 env**（Rust 闭包按值捕获）；闭包最后使用后外层再用该字段 → **Rust E0382**（`sa.w.inner`/`sa.w` 已移入闭包；外层只剩一份？不——Man env 复制整根 `sa`，闭包体再从 env 副本移出字段；外层 `sa` 仍持原 `&mut` 副本 → 两份 `&mut` 别名风险）；R34 前允（FN）；F12 仅测闭包单独使用，未测外层再用。
- **根因**：R31/R32 的 `env_cap_paths` 只把捕获字段当**读取/捕获使用**（用于 field_hit 与闭包存活期冲突），闭包体对字段的**按值移动**未回写到外层 moved 状态；闭包最后使用后（NLL 窗口外）外层再用不再被拦。
- **修**：
  - 新 `closure_capture_moves(body, types) -> Vec<(usize, Vec<String>)>`：按 cap 局部映射收集闭包体**按值移入 env** 的字段路径（Call 实参/Aggregate 字段/Use 聚合/容器值/Return；仅叶为含 `&mut` 聚合；标量读/共享借用/可变写 env 字段不算移动）。
  - `env_cap_moves: HashMap<u32, Vec<(u32, Vec<String>)>>`（env 局部 → (捕获源根, 移动路径)）；在 `check_aggregate_move_uses` 的 env 聚合语句处并入 `state`（**diag 循环**与 **CFG `transfer_fields`** 均如此；`env_agg` 优先于 `env_target` 分支）。
  - 效果：G1/G2 拒（「不能使用已移动的字段/聚合（`sa.w.inner`/`sa.w`）」）；闭包存活期间再用/再移出/重赋值仍由闭包捕获规则拒；读后读、兄弟字段/不相交 `sa.arr` 仍允。
- **验证（R35 构建；binary mtime 15:54；sha `D50A239CBACAC08B`）**：G1/G2 拒；G3/G5/G6/H9 拒（闭包捕获）；G4 允；H1/H2/H3/H5 允；H7/H8 允（见 §2）；F1–F12 回归与 Rust 一致。
- **回归测试**：新增 `closure_field_move_then_use_r35`（**5 允 + 6 拒**）；`borrow_soundness` 164→**165**；总测试 **1897**。

## 2. H7/H8 = FN-DIFF（rustc 保守；运行时安全；非 P0；D329 先例接受文档化）
- **H7**：`let f = || take_wn(sa.w.inner); let z = f(); sa.w = W2(&mut p5..);` → Rust **E0499**（闭包 env 类型仍含旧 `&mut` 根；NLL 保守），Man 允。
- **H8**：`let f = || take_wn(sa.w.inner); let z = f(); sa.w.inner = Wn(&mut p5..);` → Rust **E0499**，Man 允。
- **运行时安全**：闭包为 FnOnce；调用后 env 已移出、旧 `&mut` 已 drop；重初始化新 `&mut` 到 p5 无同时别名；与 C23/C23b 同类（D329 判为 Rust 保守差异、非 Man FN/P0，接受文档化不修）。矩阵 A32 记 FN-DIFF；不静默冻结；不宣称 Rust 等价。

## 3. 矩阵更新（R35 版；`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`）
- 94 行：`CLOSED 73 / FP 9 / FP+UNVERIFIED 1 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 2`；新增 A29–A33、C23b（C23 同族接受文档化）；A29=D325 同族 FN FIXED R35；A32=H7/H8 FN-DIFF；A30/A31/A33 对齐。
- 探针存档：`docs/l9.5/p36-rust-diff-probes/r35/`（G1–G6、H1–H9 + Rust 对照 + README）。
- **D325 族汇总**：A26（元素来源）FIXED R34；A29（闭包体按值移出字段后外层再用）FIXED R35；A27/A28/A30/A31/A33 对齐；A32 FN-DIFF；修复后 **FN 0（待 verify 独立复核）**。

## 4. 验证/证据
- 定向预检（R35 构建；sha `D50A239CBACAC08B`）：`borrow_soundness` **165/165**；`checks ref` 32/0；R-12 **11/11**（sha `D50A239C…`）；示例 19 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`）；`real_bench` 通过；17 套件无失败；`l-borrow` 6/6；`clippy --all-targets -- -D warnings` 通过；`evidence -Update`（129/1901/6/1895/1897）+ `-CheckOnly` OK（B2 165/checks 406）。
- 计数：总测试 1897；`borrow_soundness` 165；`checks` 406；bins 129；诊断码 102。
- 全量门/CI：D320 波次制——R33–R36 合 1 波，波末（R36）一次全量门+CI；**CI 仍受 D321 账单阻塞**（R31 最后成功；R32 未 clean）；不跳 CI/不 waiver；R35 未 clean（波内）；D325 同族 FN 修复待 verify。

## 5. 边界（诚实）
- **R35**：D325 同族 FN（A29）修复 + 回归（5 允+6 拒）；H7/H8 重初始化 = FN-DIFF（rustc 保守；接受文档化；非 P0）；A26 保持已修（R34）；无其它运行时改动；**冻结 FP 清单不含 FN**；A16/D10 等冻结待 Lead 确认。
- **IR-83 保持 OPEN（不关闭/不新开）**；**V56 不变**；不预判 v57；不宣称 Rust 等价；**P36a 阻塞（R32 CI）**；**P36b 进行中（R33–R36；R36 波末门/CI）**；**R36–R40 待**；**Gate-L NOT PASSED；1.0 未完成**；无发布；P0 不 waiver；L2；GAP-03/GL-11c/GAP-07/25 仍 OPEN；不代签/不发布。
