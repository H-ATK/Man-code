# B9-R18（嵌套结构兄弟字段——`sa.inner.arr[0].r` 与 `sa.inner.w.r` 读写/`&mut` 放行；同字段/同元素/跨索引/借根仍拒；B7-R3 容器整体借用保持；无新 IR；P34=B9 R11–R20）——2026-12-27

> **状态**：实现/测试完成；门/CI 回填 §6；**D268：B9-R17 收口 17/40（`7b9c9458`/回填 `525485c7`；门 771.4s/1879；CI `52007057496` success 4/4；borrow 147；字段引用链兄弟区 `&mut` 放行；本轮未发现新 FP；无新 IR/FN；P34g `5a9f3712`；verify R16/R17 待）；B9-R18 WIP；v55 不变；不预判 v56**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246）**；**P33=B9 R1–R10 收口归档 10/10 PASS（verify `6a0d9dcd`；independent P33j/终稿 `965e2fb8`）**；**P34=B9 R11–R20（task-99/100/101；R11–R18 完成；R19–R20 待；P34a–P34g 已入库）**；**B9-R18 未 clean/未独立复核**（P34 R11–R20 待复核/终稿；按批）；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-mir/src/lower.rs` + `crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1879→1880**；`borrow_soundness` 147→**148**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B9-R18；基线 B9-R17 `7b9c9458`；rustc 1.100.1 对照）
R14/R17 兄弟区只看「根后首段」（R14）或完整路径（R17 仅 B7-R3）；嵌套结构 `sa.inner.arr[0].r` 与 `sa.inner.w.r` 根后首段同为 `inner` → 兄弟判定失败：读被 R14 `elem_args_same` 拒、`&mut` 被 B7-R3 祖先冲突拒（Rust 允：`inner.arr` 与 `inner.w` 不同字段；`inner` vs `inner2` 已有 R14 放行）。嵌套为 B9-R18 探测所得 FP：
- `sa.inner.arr[0].r.bump(sa.inner.w.r.b)` / `sa.inner.w.s.b`（Rust 允；R17 拒）；
- `sa.inner.arr[0].r.add_mut(&mut *sa.inner.w.r)` 与反向 `sa.inner.w.r.add_mut(&mut *sa.inner.arr[0].r)`（Rust 允；R17 拒）；
- `sa.inner.arr[0].r.add_mut(&mut *sa.inner.arr2[0].r)`（Rust 允：同 inner 内 arr vs arr2；R17 拒）；
- `sa.inner.arr[0].r.bump(sa.inner2.w.r.b)` / `add_mut(&mut *sa.inner2.w.r)` 保持允（R14 已放行 inner vs inner2）。
- **保持拒（rustc 拒）**：`sa.inner.arr[0].r.bump(p.b)`（E0503）；`sa.inner.arr[0].r.add_mut(&mut *sa.inner.arr[0].r)` / `&mut *sa.inner.arr[1].r`（E0499）；`sa.inner.w.r.bump(p3.b)`（E0503）；`sa.inner.w.r.add_mut(&mut *sa.inner.w.r)`（E0499）；R14–R17 全部拒；B7-R3 容器整体借用/替换。
- **保守 FP（→R19+）**：本轮未发现新 FP；R7–R17 其余边界保留。

## 2. 修（`crates/l-mir/src/lower.rs` + `crates/l-borrow/src/check.rs` R21）
- `lower.rs`：`arg_same_element` 的 `recv_first: Option<&str>` 参数改为 `recv_segs: &[String]`（完整接收者段序列）；`sibling` 由「首段不同」改为**逐段比较**：从根后第 1 段起找首个不同段；两侧均为 `f:` 字段段且不同 → 兄弟区；一方为前缀/首异段非字段对 → 非兄弟（保守）。
- `check.rs`：B7-R3 的 `origin_disjoint` 由「首段比较」改为**逐段比较** `new.path` 与 `fd.origin`：从索引 0 起找首个不同段；两侧均为 `Segment::Field` 且不同 → 不同字段兄弟区，不冲突；否则按原 B7-R3。
**不改**：IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）；Vec X3/X4 仍拒（D231）；Z3/Z4 已允；S7 保持允；R25–R29/重借用/字段引用读；B7-R3；R22/R23/R21；R19/R20/R13–R18；`checks` 406；诊断码 102。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B9-R17 | B9-R18 | rustc |
|---|---|---|---|
| `sa.inner.arr[0].r.bump(sa.inner.w.r.b)` / `sa.inner.w.s.b`；`sa.inner.arr[0].r.add_mut(&mut *sa.inner.w.r)` 与反向；`sa.inner.arr[0].r.add_mut(&mut *sa.inner.arr2[0].r)` | **拒（FP）** | **允** | 允 |
| `sa.inner.arr[0].r.bump(sa.inner2.w.r.b)` / `add_mut(&mut *sa.inner2.w.r)`；R14–R17 全部允许 | 允 | 保持允 | 允 |
| `sa.inner.arr[0].r.bump(p.b)`（E0503）；`add_mut(&mut *sa.inner.arr[0].r)` / `&mut *sa.inner.arr[1].r`（E0499）；`sa.inner.w.r.bump(p3.b)`（E0503）；`sa.inner.w.r.add_mut(&mut *sa.inner.w.r)`（E0499） | 拒 | **保持拒** | E0499/E0503 |
| R14–R17 全部允许/拒用例；B7-R3 容器整体借用/替换；B9-R2 S7 等 | — | 保持一致（`borrow_soundness` 148/148；l-borrow 6/6） | 允/拒一致 |
| **保守 FP（→R19+）**：本轮未发现新 FP；R7–R17 其余边界保留 | — | — | — |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b9r18.json`；sha `0F4C9D5F…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `nested_sibling_field_deep_allowed`（**7 允 + 5 拒**）：允嵌套兄弟读/`s`/`&mut`/反向/arr2/inner2 读与 `&mut`；拒借根 p、同元素/跨索引 arr、w 根 p3、w 同字段自 `&mut`。
- R14/R15/R16/R17 测试保持；新增仅本测试。
- `borrow_soundness` 147→**148**；总测试 1879→**1880**（1884/6/1878/1880）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 148/148；`l-borrow` 6/6；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 148/checks 406）。
- 探针：`%TEMP%\b9r18-probe`（A18_deep_read/deep_read_s/deep_mut/deep_mut_rev/deep_mut_arr2/inner2_read/inner2_mut；R18_deep_borrowed/deep_self_mut/deep_other_mut/deep_w_root/deep_w_self_mut）；rustc 对照 `%TEMP%\b9r18-rust`（deep_read/deep_mut/deep_mut_rev/deep_mut_arr2/inner2_mut 允；deep_borrowed E0503；deep_self_mut/deep_other_mut/deep_w_self E0499；deep_w_root E0503）。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `05:14:28–05:27:52`（800.9s ≈13.3min；exit 0；1880 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；contract-all warn=2（0 fail；诊断码 102/属性/关键字/CLI PASS；非 R18 代码变更，未细列；docs/格式 Step PASS）；孤儿 0）**；开跑 HEAD `a4a37aea`；门期间无新提交（HEAD 保持 `a4a37aea`）；B9-R18 只跑 CI。
- CI：**`a4a37aea` CI run `52009625686` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`；attempt1）**；release 未触发；**B9-R18 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v55 82/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；closed 67；P0 44/41 闭**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246；不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS（verify `6a0d9dcd`；independent P33j/终稿 `965e2fb8`；无 B9 遗留 OPEN P0）**；**P34=B9 R11–R20 启动（task-99/100/101；R11–R18 完成；R19–R20 待；P34a–P34g 已入库）**；**array X3/X4 已收口（R7）；动态下标 RB4 已收口（R8）；字段读下标无关根放行（R9）；无关根实参 R10 已修；死亡借用根 R11 已修；活跃共享借用 R12 已修；Vec 共享+读 R13 已修；结构兄弟字段 R14 已修；同字段名跨数组字段 R15 已修；Vec 死亡可变持有者 R16 已修；字段引用链兄弟区 `&mut` R17 已修；嵌套兄弟字段 R18 已修**；**B8/P32 归档（R22–R29；R30–R31 未跑；P32 终稿 R22–R29；task-90/91 completed）**；B8 归档 29/40；B7 归档 29/40；**B9 18/40（`a4a37aea` 提交/门 800.9s/1880/CI `52009625686` success/回填）**；**D178** C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- **R18 修**：兄弟区判定由「根后首段」升级为「逐段比较、首个不同段为不同字段」——嵌套 `inner.arr` vs `inner.w`（读/`&mut` 双向）、`inner.arr` vs `inner.arr2` 放行；B7-R3 的 `origin_disjoint` 同样逐段比较；同字段/同元素/跨索引/借根仍拒（E0499/E0503 对齐）；B7-R3 容器整体借用/替换、B9-R2 S7、R14–R17 全部保持；无新 FN（仅首异段两侧均为 Field 且不同时判兄弟；一方前缀/首异段非字段对仍保守）。
- **保守 FP（→R19+）**：本轮未发现新 FP；R7–R17 其余边界保留。
- IR-78/IR-79/IR-80/IR-81/IR-82 保持 CLOSED_BY_REVIEW（不重开）；S7 保持允；R25–R29 保持；B9-R1–R17 回归保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R18 未 clean/未独立复核**（`a4a37aea` 门 800.9s/1880/CI `52009625686` success/回填）；**P34 R11–R20：R11–R18 完成、R19–R20 待；P34 复核/终稿待**。
