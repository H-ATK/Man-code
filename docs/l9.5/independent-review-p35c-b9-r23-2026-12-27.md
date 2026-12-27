# 独立评审 P35c：B9-R23 复核——**保守部分收口通过（IR-83 [P0] 仍 OPEN；不关闭）**；①③ 元素来源→字段/元素目标 + P35b A 调用实参移动 + B 条件/循环重初始化收口；**门尝试1 真实负载 `sort_heap` 误伤→按来源地点类型修**；**P35c 新残留 FN C：元素目标←字段来源（源再用）**；入口块外重初始化/路径 FP；R23 未 clean/verify 待；B9 23/40；R24 WIP；v56（不预判 v57）（2026-12-27 09:0x–09:4x；D286–D287）

> 角色：独立评审 AI `independent-review`（task-106；P35 = B9 R21–R30；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9-R23 `650a1863`→门尝试1 失败→修 `622dd121`（`sort_heap` 误伤）；回填 `6c0454e1`（AGENTS fix `7766f340`）；门尝试2 905.1s/1885/0/6/146+QEMU 8/8 PASSED；CI `52037024022` success 4/4 attempt1；CI 尝试1 `52035541707` failure（linux-full+windows-latest）；borrow 153；测试 1885；B9 23/40；R24 WIP；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；不预判 v57；不碰 WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P35c；IR-83 保持 OPEN）**：
> - **B9-R23 保守部分收口通过（pass as conservative partial；以 `622dd121` 为准）**：`650a1863`（crates：`l-borrow/src/check.rs` +81、`lanc/tests/borrow_soundness.rs` +50；fix 12 文件）+ `622dd121`（`check.rs` +6/-2 来源地点类型 `place_ty_of`/`is_agg_val`；`borrow_soundness.rs` +8/-3 加 allow `b9r23_vec_i64_index_allowed`；fix 9 文件）；回填 `6c0454e1` docs-only 9；AGENTS fix `7766f340`。**收口**：①③ 元素来源→字段/元素目标（我的 P35a clean 探测 `fld_from_elem_self_unused`/`_alias`、`fld_from_elem_other_alias`、`elem_from_elem_self_alias`/`_other_alias` **R22 0→R23 1**；R23 gate `field_elem_src`/`field_wn_elem_src`/`elem_w2_elem_src`/`elem_wn_elem_src` 0→1）；**P35b A 调用实参移动**（`call_arg_move_then_use`/`_let`、`double_move_call_then_agg` R22 0→R23 1；gate `call_arg_move_reuse`/`call_arg_then_move` 0→1；Rust E0382）；**P35b B 条件/循环重初始化**（`cond_reinit_then_use`/`loop_reinit_then_use`/`if_reinit_then_use` R22 0→R23 1；gate `if_reinit`/`while_reinit` 0→1；Rust E0382）；`sort_heap --check` exit 0、`real_bench::real_workloads_...` 定向通过（本地 R23b 构建 `27E4A56E` 实测）；R22 10/R21 13/R20 19/R19 12 探针 0 diff；b9r23-probe 23（6 变化 0→1）；R23 gate 13=**5 允+8 拒**（含 `b9r23_vec_i64_index_allowed`）；R-12 11/11；borrow 153/153；测试 1885；evidence 1889/1885/6/1883；门尝试2 905.1s/1885；CI `52037024022` success 4/4。
> - **R23 门尝试1 失败/修复（记录）**：`650a1863` 门尝试1 679.5s 失败：`real_bench` `[sort_heap] --check` 被 R23 元素来源规则误伤（`v: &mut Vec<i64>` 根类型含 `&mut` → `v[i]` 标量读写被拒）；`622dd121` 改按**来源地点类型** `place_ty_of(f, src).is_agg_val`（`v[i]`=i64 不拒；`sa.arr[0]`=W2 仍拒）；`return` 同改；加 allow 用例；`sort_heap` 恢复；**CI 尝试1 `52035541707` 失败（旧 head `650a1863`；linux-full+windows-latest）→ 修后 `52037024022` success 4/4**；R23 未 clean（verify R23/Lead 待）。
> - **P35c 新残留 FN（IR-83 同族；R23 报告未列；R23 仍允；Rust 拒；不自行登记/不新开 IR；→R24+）**：**C. 元素目标 ← 字段来源（同局部，源再用）**：`sa.arr[0] = sa.w; …; sa.w.inner.r.bump(1)` → R22/R23 均 **0**；Rust **E0382**（borrow of moved value `sa.w`）。归因：R23 ① 只拒 Index 来源→投影目标；R22/R23 move 跟踪只覆盖裸局部 Use/Aggregate/Call 实参；`Use(字段来源)→元素目标` 未跟踪。源不用 `sa.arr[0]=sa.w` Man 0（Rust 允）=OK；`sa.arr[0]=sa.w.inner`（Wn 字段→元素）与跨局部 `sa.arr[0]=sb.w` Man 已拒（不对称/保守）。**「残留 5/5 收口」未含 C**；IR-83 保持 OPEN。
> - **FP（报告已列类；P35c  concretize）**：**入口块外重初始化保守拒**——`let h=w2; if c { w2=W2(..) } else { w2=W2(..) } w2…`（两分支都重初始化）、`let h=w2; if c {…} w2=W2(..); w2…`（join 重初始化）、`loop { w2=W2(..); break } w2…`、`{ w2=W2(..) } w2…` → R23 **拒**；Rust 均 **允**（`R23` 仅入口块 `bi==0` 清 moved）；**分支/路径不敏感**——`if c { let h=w2; … } else { w2… }`、`if c { take_w2(w2) } else { w2… }` → R23 拒/Rust 允（含 R23 新增 call 移动跟踪）；**R21 4 FP 保持**（`sa.w.inner`/`sa.w`/`w2.inner`/`let h=t.0`）；另既存小 FP：`fn f(t: (W2,i64)) W2 { return t.0 }`、`fn f(w: W2) W2 { return w }` 调用被拒（Rust 允；非 R23 回归）。→R24+。
> - **容器 API 残留**：R23 报告列 `VecPush/VecSet/HashMapInsert` 未跟踪→R24+；我的 `Vec<W2>` `vec_push` 探测（合法/源再用/元素拷贝）在 R23b 均被拒（含合法；非 R23 或现有规则/构造原因），**未作为 FN 证据**，按报告 ack 记录（R24+）。
> - **状态**：**v56 保持**：83 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；**OPEN 8（P0 4：IR-01/02/03/83；P2 4：IR-28/29/35/38；P1 0）**；closed 67；P0 45/41 闭；**B9 23/40**（R1–R23）；R23 未 clean；verify R23 待；R24 WIP；R25–R40 待；B8 归档 29/40；B7 归档 29/40；不预判 v57；C+4 冻结/D178；C+5=A；D193–D287 仅记录；教程 v0.3.2；verify task-100/101（R23 待）；docs task-105；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；task-106 in_progress。

## 1. 复核证据（R23）

| 项 | 结果 |
|---|---|
| 范围 | `650a1863` 12 文件（`check.rs`+81、`borrow_soundness.rs`+50 + docs/台账/manifest/Gate）；`622dd121` 9 文件（`check.rs`+6/-2、`borrow_soundness.rs`+8/-3 + docs/台账/manifest）；回填 `6c0454e1` docs-only 9；AGENTS fix `7766f340` |
| 门/CI | 尝试1 `650a1863` 679.5s FAIL（real_bench sort_heap）；尝试2 `622dd121` **905.1s/1885/0/6/146+QEMU 8/8 PASSED**；CI `52037024022` success 4/4 attempt1；CI 尝试1 `52035541707` failure（linux-full+windows-latest；sort_heap；旧 head） |
| 测试/borrow | 1885；borrow 153/153；`checks` 406；bins 129；诊断码 102；R-12 11/11；evidence 1889/1885/6/1883；contract-all warn=2（0 fail） |
| 探针 | R23 gate 13=5 允+8 拒（8 变化 0→1）；b9r23-probe 23（6 变化）；R22 10/R21 13/R20 19/R19 12 0 diff；R23 旧构建→`622dd121` 全探针 0 diff（sort_heap 修复仅影响 `v[i]` 标量） |
| 独立构建/复现 | R23b 构建 `27E4A56E`（`%TEMP%` 临时 target）；`sort_heap --check` 0；`real_bench` 定向 1 passed；borrow 153；R-12 11/11 |

## 2. 行为明细（P35c）

- **收口（R22→R23；Rust E0508/E0382）**：元素来源→字段/元素目标（`sa.w=sa.arr[0]`、`sa.arr[0]=sa.arr[1]`、跨局部；`o.w=sa.arr[0].inner`、`a[0]=sa.arr[0].inner`）；调用实参移动（`take_w2(w2); w2…`、`let z=take_w2(w2); w2…`、`take_w2(w2); let h:W2=w2`）；条件/循环重初始化（`let h=w2; if c { w2=W2(..) } w2…`、`while c { w2=W2(..); c=0 } w2…`）；`v[i]` 标量读写允许（`sort_heap`）。
- **合法保持（Rust 允）**：合法调用移动（`let z=take_w2(w2); return z`）；入口块重初始化（`let h=w2; w2=W2(..); w2…`）；`o.w=sa.w`（字段→字段）；`o.w=w2`（字段目标裸局部）；`let h=w2; h…`；移动链；闭包 env/值；`take_val(sa.arr[0].inner)` 保持拒（R21）。
- **新残留 FN C**：`sa.arr[0]=sa.w; …; sa.w…`（R23 0 vs Rust E0382）；源不用 OK；`sa.arr[0]=sa.w.inner`/跨局部 `sa.arr[0]=sb.w` 已拒。
- **FP**：both-branch/join/loop/block 重初始化；分支移出/else 用（含 call 移动）；R21 4 FP；`return t.0`、`return w`（参数 W2）既存小 FP。

## 3. 判定 / 状态 / 待办

- **B9-R23 保守部分收口通过**；**IR-83 保持 OPEN [P0]（不关闭；不新开 IR）**；①③ + A/B 收口；**C 元素目标←字段来源** + 入口块外重初始化/路径 FP + R21 4 FP + 容器 API（ack）→R24+；R23 未 clean；verify R23 待；R24 WIP 未碰。
- v56：83 发现；OPEN 8（P0 4：IR-01/02/03/83；P2 4；P1 0）；closed 67；P0 45/41；B9 23/40；R23 未 clean；R24 WIP；R25–R40 待；B8 归档 29/40；B7 归档 29/40；不预判 v57；C+4 冻结/D178；C+5=A；D193–D287 仅记录；教程 v0.3.2；verify task-100/101（R23 待）；docs task-105；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；task-106 in_progress。
- **待办**：verify R23 到齐后交叉；R24 收口后 P35d 复核（含 C 元素←字段、入口块外重初始化、路径敏感、FP、R-12/回归/范围/门/CI/回填、CI 尝试1/门尝试2 记录）；P35 终稿；不预判 v57；WIP/锁不碰。

## 4. 签署与限制

- 本意见为独立评审 L2 只读复核（P35c；task-106）：B9-R23 保守部分收口通过（`622dd121`）；**IR-83 保持 OPEN [P0]**；①③+A/B 收口；门尝试1 `sort_heap` 误伤→来源地点类型修复；新残留 FN C（元素←字段）；入口块外重初始化/路径 FP；R23 未 clean/verify 待；v56 83/OPEN 8；B9 23/40；R24 WIP；不预判 v57；C+4 冻结/D178；C+5=A；D193–D287 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-100/101/task-89 不代签；docs task-105；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/83/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；R24 WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
