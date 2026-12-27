# B9-R34（P36b 第 2 轮）——D325 FN 修复（闭包体元素来源按值复制/移出）+ 循环/分支重初始化与多 cap/间接闭包差分；C23 FN-DIFF 上报 Lead——2026-12-27

> **状态**：D320 三波（P36a=R31–R32；P36b=R33–R36；P36c=R37–R40）；**D325（Lead/独立确认）新增 FN（IR-83 同族；非新 P0/新 IR）**：闭包体元素来源按值复制/移出未被拒（Man 允/Rust E0507/E0508；R24–R32 预存；非 R31/R32 回归）；**必修 R34–R36**；R34 修复；修好+CI 前不 clean；IR-83 OPEN；冻结 FP 不含 FN；P0 不 waiver；**D322：矩阵 8b4d800a 验收；R31 clean（verify `50571964`）；R32 未 clean（CI 账单阻塞 D321）；P36a 阻塞；R33 矩阵/HashMap N/A**；**D321：CI 账单阻塞（Actions job 未启动：`recent account payments have failed or your spending limit needs to be increased`；最后成功 R31 `4bd0e45c`）**；**D320/D324：用户批准波次/“继续”离线推进**；**D319：docs task-109 验收 `f17cad11`**；**D317：P35 终稿 `e5dcab73` 验收**；**D310：ManTerm/ManShell（未实现）**；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；**B9 33/40；B9-R34 本轮（P36b 第 2 轮）**；**P36=B9 R31–R40（P36a=R31–R32；P36b=R33–R36；P36c=R37–R40；R31 clean；R32 待 CI；R33 矩阵；R34 本轮；R35–R40 待；tasks 110–112）**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS**；**P34=B9 R11–R20 收口 10/10（终稿 `c2c632e2`；verify 354 checks）**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；D179/D180；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. D325 FN 修复（`crates/l-borrow/src/check.rs` R34；必修）
- **FN**：闭包体内“元素来源”按值复制/移出未被拒（Man 允/Rust E0507/E0508）：`|| -> i64 { return take_wn(sa.arr[0].inner) }`、`|| take_w2(sa.arr[0])`、`if take_wn(sa.arr[0].inner)>0`、`print("@{take_wn(sa.arr[0].inner)}")`、`take_o2(O2(sa.arr[0]))`、`(sa.arr[0].inner,1i64)`、嵌套闭包、捕获后移出后 `take_w2(sa.arr[0])`；闭包外同一写法已拒（R21 ①）；R24–R32 预存，R32 构建实测；非 R31/R32 回归。
- **根因**：闭包体 `__closure_N` 无 `Ref` 事实/无引用局部 → 命中 `facts.is_empty()` 早退（`check.rs` R4302 区），绕过主语句循环中的 `check_mut_ref_copy_out`（R21 ①）；闭包体 `_1 = _0.*.cap0` 后 `take_wn(_1.arr[idx].inner)` 未检。
- **修**：`let closure_body = f.name.starts_with("__closure");`；`facts.is_empty()` 早退条件加 `&& !closure_body`（闭包体小，走完整语句循环）；元素来源由 R21 ① 拒绝（`cap.arr[…]`/`cap.arr[…].inner`）。
- **验证（修复后 R34 构建）**：F1–F8 全拒（E-BORROW-CONFLICT）；F9/F10 `|| -> W2/Wn { return sa.arr[0] }` 拒（E-BORROW-ESCAPE：v1 无生命周期先触发；与 Rust 同为拒、诊断族不同→记录，不写成已验证）；F11 闭包标量读允；F12 闭包按值取字段来源 `take_wn(sa.w.inner)` 允（Rust 允）；闭包外 F0 拒。
- **回归测试**：新增 `closure_body_element_source_rejected_r34`（**2 允 + 8 拒**）；`borrow_soundness` 162→**164**（另 `loop_reinit_and_multi_cap_closure_r34` 7 允+8 拒）；总测试 **1896**。
- **状态**：**D325 FN 已修（待 verify 独立复核）；修复后 FN 0（待核）**；IR-83 保持 OPEN；不新开 IR。

## 2. 循环/分支重初始化 + 多 cap/间接闭包差分（C12/E1/A17 抽验）（`borrow_soundness` 新测试 `loop_reinit_and_multi_cap_closure_r34`，7 允+8 拒）
- **对齐 14 例**（见矩阵 C14–C22、A20–A25）：`while` 重初始化 fresh 根（E0499 对齐）/每轮移出（E0382）/移出+重初始化（E0499）/`if` 移出+else 重初始化（E0382）/双分支重初始化（允）/`loop` 重初始化+break（E0499）/`loop` 移出+条件 break（E0382）/`loop` 无条件 break 移出（允）/双分支移出（允）；多 cap（`sa.arr`+`sb.arr`）移 `sa.w` 允；只读 `sb.w` 允；`rd_sa(&sa)`/`rd_w(&sa.w)` 后移 `sa.w` 拒（E0505）；`rd_w(&sa.arr[0])` 后移 `sa.w` 允；移出目标后 `rd_w(&sa.arr[0])` 读允。Rust 对照（`%TEMP%\b9r34-rust`；存档 `p36-rust-diff-probes/r34/`）。
- **新发现 FN-DIFF 1（C23；非 P0；运行时安全；待 Lead 决定）**：`while i<2 { sa.w = W2(fresh13); let g: W2 = sa.w; sa.w = W2(fresh15); i+=1 }; sa.w.inner.r.a` —— Rust 报 **E0499**（循环内字段重借用保守分析；`X_b` 两次重赋、`Z3`/`Z4` 结构字段重借亦 E0499），Man 允；逐次执行无别名（g 每轮末 drop；重赋前旧值已移出/覆盖）→ **运行时安全、非 unsoundness、非 P0**；**Lead 决定**：① 对齐 rustc（循环内字段重借用保守规则；P36c/后续）或 ② 接受为 Rust-conservative 差异并冻结文档化（不宣称 Rust 等价）。**不静默冻结**；矩阵 C23 标注 FN-DIFF。

## 3. 矩阵更新（`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`；R34 版）
- 88 行：`CLOSED 70 / FP 9 / FP+UNVERIFIED 1 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 1 / FIXED 1`；新增 A20–A28、C14–C23；**FN（D325 A26）→ FIXED R34**；**FN-DIFF C23 待 Lead**；HashMap B18/B19 = N/A（R33）；冻结 FP 清单不变；GAP-03 E5/E6。
- 探针存档：`docs/l9.5/p36-rust-diff-probes/r34/`（M1–M10、M34/R_M 系列 + README）；`docs/l9.5/p36-rust-diff-probes/d325/`（F1–F12 + README）。

## 4. 验证/证据
- 定向预检（R34 构建；`lanc` binary mtime 15:37；sha `AAD34F26E0B61DEB`）：`borrow_soundness` **164/164**；`checks ref` 32/0；R-12 **11/11**（sha `AAD34F26…`）；示例 19 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`）；`real_bench` 通过；17 套件无失败；`l-borrow` 6/6；`clippy --all-targets -- -D warnings` 通过；`evidence -Update`（129/1900/6/1894/1896）+ `-CheckOnly` OK（B2 164/checks 406）。
- 计数：总测试 1896；`borrow_soundness` 164；`checks` 406；bins 129；诊断码 102。
- 全量门/CI：D320 波次制——R33–R36 合 1 波，波末（R36）一次全量门+CI；**CI 仍受 D321 账单阻塞**（R31 为最后成功；R32 未 clean）；不跳 CI/不 waiver；R34 未 clean（波内）；D325 FN 修复后待 verify 复核。

## 5. 边界（诚实）
- **R34**：D325 FN 修复（闭包体元素来源；8 拒）+ 回归锁（2 允+8 拒）；循环/分支/多 cap/间接差分验证（14 对齐；C23 FN-DIFF 上报 Lead）；无其它运行时改动；**FM 冻结清单不含 FN**；**A16/D10、A13/A14/A15/A17/A18、B6/B7/B13/B14、C12 等冻结待 Lead 确认**。
- **IR-83 保持 OPEN（不关闭/不新开）**；**V56 不变**；不预判 v57；不宣称 Rust 等价；**P36a 阻塞（R32 CI）**；**P36b 进行中（R33–R36）**；**R35–R40 待**；**Gate-L NOT PASSED；1.0 未完成**；无发布；P0 不 waiver；L2；GAP-03/GL-11c/GAP-07/25 仍 OPEN；不代签/不发布。
