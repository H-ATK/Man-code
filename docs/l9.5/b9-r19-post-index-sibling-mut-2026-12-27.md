# B9-R19（下标后嵌套兄弟字段 `&mut`——`arr[0].inner.r` 与 `arr[0].inner.s` 等放行；同叶/跨索引同叶/借根仍拒；B7-R3 容器整体借用保持；无新 IR；P34=B9 R11–R20）——2026-12-27

> **状态**：实现/测试完成；门/CI 回填 §6；**D269：B9-R18 收口 18/40（`a4a37aea`/回填 `ae57ff22`；门 800.9s/1880；CI `52009625686` success 4/4；borrow 148；嵌套结构兄弟字段放行；本轮未发现新 FP；无新 IR/FN；Rust 对照探针初版 p3 复用致 E0499 已更正；P34h `a220f38e`；verify R16/R17/R18 待）；B9-R19 WIP；v55 不变；不预判 v56**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246）**；**P33=B9 R1–R10 收口归档 10/10 PASS（verify `6a0d9dcd`；independent P33j/终稿 `965e2fb8`）**；**P34=B9 R11–R20（task-99/100/101；R11–R19 完成；R20 待；P34a–P34h 已入库）**；**B9-R19 未 clean/未独立复核**（P34 R11–R20 待复核/终稿；按批）；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-mir/src/lower.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1880→1881**；`borrow_soundness` 148→**149**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B9-R19；基线 B9-R18 `a4a37aea`；rustc 1.100.1 对照）
R14–R18 对同元素 `&mut` 只比较**下标后首个字段**（`rfield`）；嵌套 `arr[0].inner.r` 与 `arr[0].inner.s` 下标后首字段同为 `inner` → 误判同字段拒（Rust 允：`inner.r` 与 `inner.s` 不同叶字段；跨下标不同叶字段 `arr[0].inner.r` vs `arr[1].inner.s` 亦允）。读路径已放行（FP 仅 `&mut`）。R19 探测所得 FP：
- `sa.arr[0].inner.r.add_mut(&mut *sa.arr[0].inner.s)` 与反向（Rust 允；R18 拒）；
- `sa.arr[0].inner.r.add_mut(&mut *sa.arr[0].r)`（Rust 允；R18 已允：首字段 inner vs r）；
- `sa.arr[0].inner.r.add_mut(&mut *sa.arr[1].inner.s)`（Rust 允：跨下标不同叶字段；R18 拒）；
- `sa.arr[0].r.add_mut(&mut *sa.arr[1].s)`、`sa.arr[0].r.add_mut(&mut *sa.arr[0].s)` 保持允（R19 顺带锁定；Rust 允）。
- **保持拒（rustc 拒）**：`sa.arr[0].inner.r.add_mut(&mut *sa.arr[0].inner.r)`（E0499 同叶）；`sa.arr[0].inner.r.add_mut(&mut *sa.arr[1].inner.r)`（E0499 跨索引同叶）；`sa.arr[0].inner.r.bump(p.b)`（E0503）；`sa.arr[0].inner.r.add_mut(&mut p)`（E0499）；`sa.arr[0].r.add_mut(&mut *sa.arr[1].r)`（E0499 跨索引同字段）；R14–R18 全部拒；B7-R3 容器整体借用/替换。
- **保守 FP（→R20+）**：本轮未发现新 FP；R7–R18 其余边界保留。

## 2. 修（`crates/l-mir/src/lower.rs` R21）
- `arg_same_element` 的 `rfield: Option<&str>` 参数改为 `recv_post: &[String]`（接收者**完整下标后字段序列**，`post_index_fields(recv)`）；递归透传；调用点传 `&rfield`。
- RefMut 同元素分支：`post = post_index_fields(target)`；逐段比较 `recv_post` 与 `post`：首个不同字段 → **不同兄弟叶字段放行**（同元素跨下标不同叶字段亦放行，Rust 允许）；序列相等（同字段）或一方为前缀（整体 vs 子字段）→ 拒。
**不改**：IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）；Vec X3/X4 仍拒（D231）；Z3/Z4 已允；S7 保持允；R25–R29/重借用/字段引用读；B7-R3；R22/R23/R21；R19/R20/R13–R18；`checks` 406；诊断码 102。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B9-R18 | B9-R19 | rustc |
|---|---|---|---|
| `sa.arr[0].inner.r.add_mut(&mut *sa.arr[0].inner.s)` 与反向；`sa.arr[0].inner.r.add_mut(&mut *sa.arr[1].inner.s)` | **拒（FP）** | **允** | 允 |
| `sa.arr[0].inner.r.add_mut(&mut *sa.arr[0].r)`；`sa.arr[0].r.add_mut(&mut *sa.arr[1].s)` / `&mut *sa.arr[0].s`；读 `inner.r.bump(inner.s.b)` | 允 | 保持允 | 允 |
| `sa.arr[0].inner.r.add_mut(&mut *sa.arr[0].inner.r)`（E0499 同叶）；`add_mut(&mut *sa.arr[1].inner.r)`（E0499 跨索引同叶）；`bump(p.b)`（E0503）；`add_mut(&mut p)`（E0499）；`sa.arr[0].r.add_mut(&mut *sa.arr[1].r)`（E0499） | 拒 | **保持拒** | E0499/E0503 |
| R14–R18 全部允许/拒用例；B7-R3 容器整体借用/替换；B9-R2 S7 等 | — | 保持一致（`borrow_soundness` 149/149；l-borrow 6/6） | 允/拒一致 |
| **保守 FP（→R20+）**：本轮未发现新 FP；R7–R18 其余边界保留 | — | — | — |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b9r19.json`；sha `43DF133E…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `post_index_nested_sibling_mut_allowed`（**7 允 + 5 拒**）：允同元素/反向/外层/跨下标不同叶字段、跨索引不同字段、同索引不同字段、读；拒同叶、跨索引同叶、借根、根 `&mut`、跨索引同字段。
- R14–R18 测试保持；新增仅本测试。
- `borrow_soundness` 148→**149**；总测试 1880→**1881**（1885/6/1879/1881）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 149/149；`l-borrow` 6/6；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 149/checks 406）。
- 探针：`%TEMP%\b9r19-probe`（A19_inner_mut/rev/outer_r/cross_index_inner_mut/read；R19_inner_same_mut/cross_index_same_inner/borrowed_p/root_p_mut；R19_cross_index_diff_field_mut/rev/same_index_diff_field_mut/cross_index_same_field_mut）；rustc 对照 `%TEMP%\b9r19-rust`（inner_mut/inner_mut_rev/inner_mut_outer_r/cross_index_inner_mut 允；inner_same/cross_index_same_inner E0499；cross_index_diff_field_mut/rev、same_index_diff_field_mut 允；cross_index_same_field_mut/same_index_self_mut E0499）。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `05:35:16–05:48:29`（789.4s ≈13.2min；exit 0；1881 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；contract-all warn=2（0 fail；诊断码 102/属性/关键字/CLI PASS；非 R19 代码变更，未细列；docs/格式 Step PASS）；孤儿 0）**；开跑 HEAD `3686ad55`；门期间无新提交（HEAD 保持 `3686ad55`）；B9-R19 只跑 CI。
- CI：**`3686ad55` CI run `52012068123` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`；attempt1）**；release 未触发；**B9-R19 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v55 82/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；closed 67；P0 44/41 闭**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246；不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS（verify `6a0d9dcd`；independent P33j/终稿 `965e2fb8`；无 B9 遗留 OPEN P0）**；**P34=B9 R11–R20 启动（task-99/100/101；R11–R19 完成；R20 待；P34a–P34h 已入库）**；**array X3/X4 已收口（R7）；动态下标 RB4 已收口（R8）；字段读下标无关根放行（R9）；无关根实参 R10 已修；死亡借用根 R11 已修；活跃共享借用 R12 已修；Vec 共享+读 R13 已修；结构兄弟字段 R14 已修；同字段名跨数组字段 R15 已修；Vec 死亡可变持有者 R16 已修；字段引用链兄弟区 `&mut` R17 已修；嵌套兄弟字段 R18 已修；下标后嵌套兄弟字段 `&mut` R19 已修**；**B8/P32 归档（R22–R29；R30–R31 未跑；P32 终稿 R22–R29；task-90/91 completed）**；B8 归档 29/40；B7 归档 29/40；**B9 19/40（`3686ad55` 提交/门 789.4s/1881/CI `52012068123` success/回填）**；**D178** C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- **R19 修**：同元素 `&mut` 的字段比较由「下标后首字段」升级为「完整下标后字段序列」——同元素/跨下标不同叶字段放行（`inner.r` vs `inner.s`、`arr[0].inner.r` vs `arr[1].inner.s`、`r` vs `s`）；同叶字段、跨索引同叶、一方前缀、借根/根 `&mut` 仍拒（E0499/E0503 对齐）；B7-R3 容器整体借用/替换、B9-R2 S7、R14–R18 全部保持；无新 FN（仅首个不同字段时放行；同字段/前缀/首段位置差异仍拒；跨索引同字段仍拒与 Rust E0499 对齐）。
- **保守 FP（→R20+）**：本轮未发现新 FP；R7–R18 其余边界保留。
- IR-78/IR-79/IR-80/IR-81/IR-82 保持 CLOSED_BY_REVIEW（不重开）；S7 保持允；R25–R29 保持；B9-R1–R18 回归保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R19 未 clean/未独立复核**（`3686ad55` 门 789.4s/1881/CI `52012068123` success/回填）；**P34 R11–R20：R11–R19 完成、R20 待；P34 复核/终稿待**。
