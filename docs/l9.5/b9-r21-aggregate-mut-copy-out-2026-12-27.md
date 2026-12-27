# B9-R21（含 `&mut` 嵌套聚合按值复制出地点——新 FN 保守收口；元素/字段/元组复制拒；合法局部移动转保守 FP；残留裸局部复制为新 P0 候选；P35=B9 R21–R30 首轮）——2026-12-27

> **状态**：实现/测试完成；门/CI 回填 §7；**D281：P34 收口（B9 R11–R20 10/10）**——P34 终稿 `c2c632e2`；verify R11–R20 10/10（354 checks；R16–R19 `3bb9b12a`；R20 `28b211a5`）；P34a–P34j；R20 clean（门 814.9s/1882；CI `52026559901` success 4/4；回填 `ee41d1e5`；P34j `04cba34e`）；**B9 20/40**；**P35=B9 R21–R30（task-106/107）**；**B9-R21 WIP→本报告收口**；**IR-83 [P0] OPEN（D282；Lead 已登记；本报告不自行关闭）；v56 83/OPEN 8（P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS（verify `6a0d9dcd`；independent P33j/终稿 `965e2fb8`）**；**R21 未 clean/未独立复核**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；D179/D180；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs`（+`ty_agg_contains_mut_ref`、`check_mut_ref_copy_out` 两处拒） + `crates/lanc/tests/borrow_soundness.rs`；测试 **1882→1883**；`borrow_soundness` 150→**151**；`checks` 406 不变；诊断码 102。

## 1. 新 FN → IR-83 [P0] OPEN（B9-R21 发现；D282 Lead 登记；**本报告不自行关闭**）
**含 `&mut` 的嵌套聚合按值复制/移动出地点 → 两个独占别名**（rustc E0508/E0507/E0382）：
- **元素/数组复制（rustc 拒；旧 Man exit 0）**：`let h: Wn = sa.arr[0].inner`；`let h: W2 = sa.arr[0]`；`let a: [Wn; 1] = […]; let h: Wn = a[0]`；`take_val(sa.arr[0].inner)`；`(sa.arr[0].inner, 1i64)`。
- **本地字段/元组复制（rustc 部分移动允；旧 Man 复制且源仍可用 → 若源再用则别名）**：`let h: Wn = sa.w.inner`；`let h: W2 = sa.w`；`let h: Wn = w2.inner`；`let h = t.0`。
- **裸局部同型聚合复制（rustc move 后源不可用 E0382；旧 Man 复制且源仍可用 → 别名）**：`let h: W2 = w2; h.inner.r.bump(1); w2.inner.r.bump(1)`（**残留；本轮未改，见 §4**）。
- 根因：`check_mut_ref_copy_out` 只查**裸 `&mut`** 与直接字段/元素；**嵌套聚合**（`Wn` 在 `W2` 内、或 `W2` 本身）从地点复制时未递归判含 `&mut` → MIR `_h = copy _place` 无拒绝/无借用事实 → 源与副本都可用。
- 复现（R21 前）：M3 `let h: Wn = sa.arr[0].inner; h.r.bump(1); sa.arr[0].inner.r.bump(1)` → 旧 exit 0；M3e `let h: W2 = sa.arr[0] …`；M8a/M8c `sa.w.inner`/`sa.w`；C5/C6/C7。rustc：元素复制 E0508（`cannot move out of type [W2;2], a non-copy array`）/E0507；本地 w2 复制后源再用 E0382；本地字段/元组**仅移动且源不用**时 rustc 允（见 §3 FP）。

## 2. 修（`crates/l-borrow/src/check.rs` R21）
- 新 `ty_agg_contains_mut_ref`：只沿**非堆聚合**（结构/元组/数组/枚举）递归判含 `&mut`；跳过 `Vec`/`Box`/`HashMap`/`String`/闭包（闭包 env 复制由闭包捕获规则专门处理，闭包值复制既有语义保持）。
- `check_mut_ref_copy_out` ①（实参/聚合字段）：**投影来源**（字段/下标/元素）且类型含 `&mut`（嵌套聚合）→ 拒「不能按值复制含 `&mut` 的聚合（`…`）到实参/聚合字段：会得到两个独占别名」；裸局部移动（`g(w)`、`O(w)`、`(w,..)`）保持。
- `check_mut_ref_copy_out` ②（目标）：**具名局部目标** ← **投影来源**的含 `&mut` 聚合 → 拒「不能按值复制含 `&mut` 的聚合（`…`）：会得到两个独占别名」；字段到字段移动（`sa.a = sb.a`）、裸局部移动链（`let b = a; c = b`）、闭包值复制保持既有语义。
- 不改：Vec/Box 拥有堆移动语义；既有移动/重挂/闭包捕获规则；诊断码 102；`checks` 406。

## 3. 行为/边界（实测；rustc 1.100.1 对照）
| 用例 | R21 前 | R21 后 | rustc |
|---|---|---|---|
| `let h: Wn = sa.arr[0].inner`；`let h: W2 = sa.arr[0]`；`a[0]`；`take_val(sa.arr[0].inner)` | 允（FN） | **拒** | E0508/E0507 |
| `let h: Wn = sa.w.inner`；`let h: W2 = sa.w`；`let h: Wn = w2.inner`；`let h = t.0`（源不再用） | 允 | **拒（保守 FP）** | **允**（局部部分移动） |
| `let h: Wn = sa.arr[0].inner; h.r.bump(1); sa.arr[0].inner.r.bump(1)`（源再用） | 允（FN 别名） | **拒** | E0508（元素）/E0382（本地） |
| `let h: W2 = w2; h.inner.r.bump(1); w2.inner.r.bump(1)`（裸局部整对象） | 允（FN 别名） | **仍允（残留 FN；见 §4）** | E0382 |
| `&sa.arr[0].inner`（共享）、`&mut sa.arr[0].inner`（重借用）、`take_wn(&mut sa.arr[0].inner)` 连续两次、`O(w)` 裸局部移入 | 允 | 保持允 | 允 |
| 闭包值复制/捕获、字段到字段移动 `sa.a = sb.a`、移动链 `let b = a; c = b`、`O12(w)`/`O94(w)` | 允 | 保持允（`borrow_soundness` 151/151） | 允 |
| R7–R20 全部允许/拒用例 | — | 保持一致 | 一致 |

## 4. IR-83 残留/R22+ 与保守 FP（D282：IR-83 OPEN，不关闭；残留待 R22+）
- **IR-83 [P0] OPEN（D282；本轮发现并部分收口；未关闭）**：含 `&mut` 嵌套聚合复制出地点 → 重复独占别名（§1）。元素/字段/元组来源已保守收口；**残留**：裸局部同型/含 `&mut` 聚合整体复制/移动（`let h: W2 = w2`、`let h: Wn = w` 中后者旧已因构造冲突拒；`O(w2)` 移入聚合同理）仍是「复制且源可用」语义，若源随后再用即别名（rustc E0382）。修复方向：对非 drop 含 `&mut` 聚合实现 move 跟踪（标记源 moved；或在复制后源被使用/再移动时拒），或保守拒所有裸局部复制（会误伤合法移动链/重挂测试，需同步调整）。**R22+ 处理；IR-83 保持 OPEN（D282），本报告不自行关闭**。
- **保守 FP（→R22+）**：R21 前允、rustc 允的**合法局部部分移动**——`let h = sa.w.inner`（源不再用）、`let h = sa.w`、`let h = w2.inner`、`let h = t.0`、`take_val(sa.w)`——现转拒；`let h: Wn = w` 旧已拒。R21 前旧行为在「源再用」时是 FN、源不用时是 FP；本轮统一取保守拒（无别名），待 move 语义修（R22+）再收 FP。
- 无其它新 FP/FN；R7–R20 全部保持；`borrow_soundness` 151/151；`checks` 406；17 套件全绿；R-12 11/11；示例 19 正确。

## 5. 测试
- 新增 `aggregate_mut_copy_out_of_place_rejected_r21`（**4 允 + 9 拒**）：拒元素/字段/元组/本地数组/实参复制含 `&mut` 的嵌套聚合；允共享/`&mut` 重借用/显式重借用两次/`O(w)` 裸局部移入。
- R7–R20 测试保持；新增仅本测试。
- `borrow_soundness` 150→**151**；总测试 1882→**1883**（1887/6/1881/1883）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 151/151；`l-borrow` 6/6；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 151/checks 406）。
- 探针：`%TEMP%\b9r21-probe`（M3/M3b/M3c/M3e/M3f/M3g、M8a–M8d、C1–C7、M1–M7、A21_* 2D/读/写、R21_*、whole-element 系列）；rustc 对照 `%TEMP%\b9r21-rust`（`copy_elem_unused` E0508；`copy_local_array_elem` E0508；`copy_local_w2_alias` E0382；`copy_field_unused`/`copy_w2_field_unused`/`copy_tuple_move`/`aggregate_arg_bare` exit 0）。

## 6. 全量门/CI（回填）
- 全量门：**通过：尝试1 `08:10:39–08:25:48`（905.3s ≈15.1min；exit 0；1883 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；contract-all warn=2（0 fail；诊断码 102/属性/关键字/CLI PASS；非 R21 代码变更，未细列；docs/格式 Step PASS）；孤儿 0）**；开跑 HEAD `968b7b7c`；门期间无新提交（HEAD 保持 `968b7b7c`）；B9-R21 只跑 CI。
- CI：**`968b7b7c` CI run `52029651798` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`；attempt1）**；release 未触发；**B9-R21 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **IR-83 [P0] OPEN（D282；Lead 登记；未关闭）；v56 83/OPEN 8（P0 4：IR-01/02/03/83；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；closed 67；P0 45/41 闭**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246；不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS（verify `6a0d9dcd`；independent P33j/终稿 `965e2fb8`；无 B9 遗留 OPEN P0）**；**P34=B9 R11–R20 收口（P34 终稿 `c2c632e2`；verify R11–R20 10/10：354 checks；R16–R19 `3bb9b12a`；R20 `28b211a5`；P34a–P34j 入库）；R20 clean 由 Lead 记**；**P35=B9 R21–R30（task-106/107；R21 本轮）**；**array X3/X4 已收口（R7）；动态下标 RB4 已收口（R8）；字段读下标无关根放行（R9）；无关根实参 R10 已修；死亡借用根 R11 已修；活跃共享借用 R12 已修；Vec 共享+读 R13 已修；结构兄弟字段 R14 已修；同字段名跨数组字段 R15 已修；Vec 死亡可变持有者 R16 已修；字段引用链兄弟区 `&mut` R17 已修；嵌套兄弟字段 R18 已修；下标后嵌套兄弟字段 `&mut` R19 已修；深层兄弟/写兄弟矩阵锁定 R20；含 `&mut` 嵌套聚合复制出地点 R21 收口（新 P0 候选）**；**B8/P32 归档（R22–R29；R30–R31 未跑；P32 终稿 R22–R29；task-90/91 completed）**；B8 归档 29/40；B7 归档 29/40；**B9 21/40**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；D179/D180；无发布；L2。

## 7. 边界（诚实）
- **R21 性质（IR-83 保守部分收口；未关闭）**：**修 FN + 引入保守 FP**：元素复制 FN 收口（rustc E0508/E0507）；合法局部部分移动转保守拒（rustc 允）；裸局部整对象复制残留 FN（IR-83 边界，R22+）；IR-83 保持 OPEN（不自行关闭）；不重开 verify/P34；不代签。
- R7–R20 全部保持；`borrow_soundness` 151/151；`checks` 406；R-12 11/11；示例 19 正确；clippy 通过；evidence OK（B2 151/checks 406）。
- IR-78/IR-79/IR-80/IR-81/IR-82 保持 CLOSED_BY_REVIEW（不重开）；S7 保持允；R25–R29 保持；B9-R1–R20 回归保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R21 未 clean/未独立复核**（`968b7b7c` 门 905.3s/1883/CI `52029651798` success/回填）；**IR-83 保持 OPEN（D282；未关闭）**；**P35=B9 R21–R30（R21 完成；R22–R30 待；P35 复核/终稿待）**；**B9-R22–R40 待**。
