# 独立评审 P35a：B9-R21 复核——**保守部分收口通过（IR-83 [P0] 仍 OPEN；不关闭）**；元素/字段/元组/数组/实参投影 FN 收口；合法局部部分移动转保守 FP；**追加发现 IR-83 同族残留 FN（报告未列：元素来源→字段/元素目标；裸局部→字段/元素目标；独立根裸 Wn 复制）**；R21 未 clean/verify 待；B9 21/40；R22 WIP；v56（不预判 v57）（2026-12-27 08:1x–08:5x；D281–D283）

> 角色：独立评审 AI `independent-review`（task-106；P35 = B9 R21–R30；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9-R21 `968b7b7c`/回填 `70a53ce5`（AGENTS hash fix `2c9c3317`；门尝试1 905.3s/1883/0/6/146+QEMU 8/8 PASSED；CI `52029651798` success 4/4 attempt1；borrow 151；测试 1883；B9 21/40；**R22 WIP**）；**IR-83 [P0] OPEN（D282；v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；不预判 v57；不碰 WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P35a；IR-83 保持 OPEN；不关闭/不代签）**：
> - **B9-R21 保守部分收口通过（pass as conservative partial）**：`968b7b7c`（范围 `crates/l-borrow/src/check.rs` +99 + `crates/lanc/tests/borrow_soundness.rs` +69；新增 `ty_agg_contains_mut_ref` + `check_mut_ref_copy_out` 两处拒）：**元素/数组/字段/元组/本地数组/实参投影来源的含 `&mut` 嵌套聚合按值复制 → R21 拒**（R20 允 → R21 拒；Rust **E0508/E0507/E0382**）：`let h: Wn = sa.arr[0].inner`、`let h: W2 = sa.arr[0]`、`a[0]`、`take_val(sa.arr[0].inner)`、`(sa.arr[0].inner,1)`、`sa.w.inner`（源再用）、`sa.w`（源再用）、`w2.inner`、`t.0`；**R21 gate 13 探针 = 9 拒 + 4 允（R20→R21 9 变化）**；R20 19/R19 12 探针 0 diff；R-12 11/11；borrow 151/151；测试 1883；门 905.3s/1883；CI `52029651798` success 4/4 attempt1；回填 `70a53ce5` docs-only；无新其它 FP/FN；`checks` 406；诊断码 102。
> - **保守 FP（rustc 允；R21 拒；报告已列 → R22+）**：合法本地部分移动（源不再用）`let h=sa.w.inner`/`sa.w`/`w2.inner`/`t.0`/`take_val(sa.w)` 转拒。**FP 无 P0 风险**（拒合法程序）。**更正（2A；verify R21 `8532d40b`）**：P35a 初稿把 `sa.w = t.0` 记为「源不用 FP」——**有误**；实测 `sa.w = t.0` R21 **允**、Rust **允** = **非 FP**；P35a 原先实际测试的 `sa.w = t.0`（源再用）为 Rust E0382、R21 拒（FN 收口）；FP 为 4 例「元组/字段 → 具名局部」局部部分移动（含 `let h=t.0`）。
> - **残留 FN（报告已列）**：裸局部整对象复制 `let h: W2 = w2; h...; w2...` R20/R21 仍允（Rust E0382）；`O(w2)` 移入聚合同理。**IR-83 不关闭**。
> - **P35a 追加发现（IR-83 同族残留 FN；报告未列；R20/R21 同行为；不自行登记/不新开 IR；建议 R22+ 一并覆盖）**：
>   1. **元素来源 → 字段/元素目标**：`sa.w = sa.arr[0]`、`sa.arr[0] = sa.arr[1]`、跨局部 `sa.w = sb.arr[0]`、`sa.arr[0] = sb.arr[1]` → Man R20/R21 **允**；Rust **E0508**（源不用也拒）→ 复制出元素互斥别名。
>   2. **裸局部聚合 → 字段/元素目标**：`sa.w = w`（W2 源再用）、`sa.arr[0] = w`（源再用）、`sa.w.inner = w`（Wn 源再用）→ Man **允**；Rust **E0382**（源不用时 Rust 允，Man 亦允=OK）。
>   3. **裸局部 Wn 复制（独立根）**：`let w=Wn(&mut p,&mut q); let h:Wn=w; h.r.bump(1); w.r.bump(1)` → Man **允**；Rust **E0382**；R21 报告称「`let h: Wn = w` 旧已因构造冲突拒」——P35a 复核：报告 C1/C2 的拒因复用 p/q 构造冲突；独立根下旧/R21 均允 → 属裸局部残留 FN 同族。
- **状态**：**v56 保持**：83 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；**OPEN 8（P0 4：IR-01/02/03/83；P2 4：IR-28/29/35/38；P1 0）**；closed 67；P0 45/41 闭；**B9 21/40**（R1–R21；P33 10/10 + P34 10/10 + R21）；R22 WIP；R23–R40 待；B8 归档 29/40；B7 归档 29/40；不预判 v57；C+4 冻结/D178；C+5=A；D193–D282 仅记录；教程 v0.3.2；verify task-100/101（R21 verify 待）；docs task-105；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；task-106 in_progress。

## 1. 复核证据（R21）

| 项 | 结果 |
|---|---|
| 范围 | fix `968b7b7c` crates 仅 `l-borrow/src/check.rs`（+99）+ `lanc/tests/borrow_soundness.rs`（+69）；回填 `70a53ce5` docs-only 9 文件（0 crates） |
| 门/CI/回填 | 门尝试1 905.3s/1883/0/6/146+QEMU 8/8 PASSED；CI `52029651798` success 4/4 attempt1；回填 `70a53ce5`；AGENTS hash fix `2c9c3317` |
| 测试/borrow | 1883（`aggregate_mut_copy_out_of_place_rejected_r21` 4 允+9 拒）；borrow 151/151；`checks` 406；bins 129；诊断码 102；R-12 11/11；evidence 1887/1883/6/1881 |
| 探针 | R21 gate 13=9 拒+4 允（R20→R21 9 变化）；R20 19 探针 0 diff；R19 12 探针 0 diff；`%TEMP%` b9r21-probe 52：14 变化（均 0→1 拒：C5/C6/C7/M3/M3_copy/M3b/M3c/M3e/M3f/M3g/M8a/M8b/M8c/M8d），38 不变（含残留 C3=0） |
| Rust 对照 | `elem_wn_alias`/`elem_w2_alias`/`call_elem_unused`/`tuple_elem` E0508；`field_alias`/`w2_field_alias`/`bare_local_alias` E0382；`field_unused`/`w2_field_unused`/`bare_local_move_only` 0；追加残留：`fld_from_elem_self_other_alias`/`elem_from_elem_*` E0508；`fld_from_w2_local_alias`/`fld_inner_from_bare_wn_alias`/`elem_from_bare_local_alias` E0382；`fld_inner_from_local_field_alias`/`fld_from_w2_other_alias`/`elem_from_w2_other_alias`/`fld_from_tuple_alias`/`elem_from_tuple_alias` E0508/E0382（Man 拒=OK） |
| 行为 | 元素/字段/元组/本地数组/实参投影 FN 收口（R20 允→R21 拒；Rust 拒）；本地部分移动源不再用转保守 FP；裸局部残留；R7–R20 边界保持；R20 19/R19 12 探针 0 diff |

## 2. 追加残留 FN（P35a；IR-83 同族；报告未列）

- **A. 元素来源 → 字段/元素目标**（Man 0/0；Rust E0508）：`sa.w = sa.arr[0]`（源不用/再用均 Man 0）、`sa.arr[0] = sa.arr[1]`、`sa.w = sb.arr[0]`、`sa.arr[0] = sb.arr[1]`。
  - 归因：R21 目标分支只拦「具名局部目标 ← 投影来源」；字段/元素目标走 `!is_mut_ref(target_ty)` 的旧返回 None；`①` 只扫实参/聚合字段，不扫赋值目标 → 元素来源复制到字段/元素目标漏检。
- **B. 裸局部聚合 → 字段/元素目标**（Man 0/0；Rust E0382）：`sa.w = w`（W2 源再用）、`sa.arr[0] = w`（源再用）、`sa.w.inner = w`（Wn 源再用）；源不用时 Rust 0/Man 0（合法移动）。
- **C. 裸局部 Wn 复制（独立根）**（Man 0/0；Rust E0382）：`let w=Wn(&mut p,&mut q); let h:Wn=w; h.r.bump(1); w.r.bump(1)`；R21 报告 C1/C2 的拒因为构造冲突（w2 复用 p/q），独立根下旧/R21 均允。
- **D. 报告已列**：`let h: W2 = w2`（0/0；E0382）；`O(w2)` 移入聚合。
- **已保持拒（OK）**：`sa.w = sb.w`（1/1；Rust E0382）、`sa.arr[0] = sb.w`（1/1）、`sa.w.inner = w2.inner`（1/1；Rust E0382 源再用）；`sa.w = t.0` **源再用**（1/1；Rust E0382；FN 收口）；`sa.w = t.0` **源不用** R21 允 + Rust 允 = **非 FP**（见 2A 更正）。
- **建议（R22+）**：目标为字段/元素时同样检查「来源含 `&mut` 聚合」且来源为投影/数组元素/裸局部；对元素来源保守拒（Rust E0508）；对裸局部引入 move 跟踪（或按目标/来源组合保守拒，注意别误伤合法移动链/重挂）；同步更新 R21 报告「`let h: Wn = w` 旧已拒」表述（实为构造冲突）。

## 3. 判定 / 状态 / 待办

- **B9-R21 保守部分收口通过**（FN 收口+保守 FP+残留如实）；**IR-83 [P0] 保持 OPEN（不关闭；残留裸局部 + 追加 A/B/C + 保守 FP→R22+）**；无新 IR（追加残留属 IR-83 同族；是否登记/改写 IR-83 由 Lead 定）；R21 未 clean（Lead 记录）；R21 verify 待；R22 WIP 未碰。
- v56：83 发现；OPEN 8（P0 4：IR-01/02/03/83；P2 4；P1 0）；closed 67；P0 45/41；B9 21/40；B8 归档 29/40；B7 归档 29/40；不预判 v57；C+4 冻结/D178；C+5=A；D193–D282 仅记录；教程 v0.3.2；verify task-100/101（R21 待）；docs task-105；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；task-106 in_progress。
- **待办**：R21 verify 到齐后交叉；R22+ 覆盖 IR-83 残留（A/B/C + 裸局部 move）；P35 终稿（R21–R30 到齐）；不预判 v57；R22 WIP/锁不碰。

## 3A. 补记 / 更正（2026-12-27 08:3x–09:0x；verify R21 `8532d40b`）

- **verify R21（`8532d40b`；task-107；`verify-b9-r21-2026-12-27.*`）**：21 探针 × R20/R21 = **42/42**；Rust 21=11 拒+10 允；**6 真 FN 收口**（`sa.arr[0].inner` 含源再用、`W2=sa.arr[0]`、`Wn=a[0]`、`take_val(sa.arr[0].inner)`、`(sa.arr[0].inner,1)`；Rust E0508/E0507）；**4 保守 FP**（`let h=sa.w.inner`、`let h: W2=sa.w`、`let h=w2.inner`、`let h=t.0`；Rust 允）；**5 残留 FN**（裸局部 W2/Wn 整对象源再用；`o.w=sa.arr[0].inner` 元素→字段；`o.w=w` 裸局部→字段源再用；`a[0]=sa.arr[0].inner` 元素→元素）；保持允 5；回归 R20 19/R19 12/…/R1 22、B8 171、B7 55/54/66 全 0 diff；R-12 11/11；borrow 151/151；R21 未 clean；R22 WIP 未碰。
- **P35a 更正（重要；与 verify 一致）**：P35a 初稿「`sa.w = t.0`（源不用）FP」**不成立**——verify 实测 R21 **允** + Rust **允** = **非 FP**；原 P35a 只实测了源再用的 `sa.w = t.0`（Rust E0382；R21 拒=FN 收口），未测源不用，误推为 FP。**保守 FP 为 4 例「字段/元组 → 具名局部」**（`sa.w.inner`/`sa.w`/`w2.inner`/`t.0` 源不用）。**Lead D283 写入 IR-83/19/Gate 的「FP `sa.w=t.0`」需按此更正为「非 FP；FP 为 4 例局部部分移动（含 `let h=t.0`）」**（我不改 Lead 文件；请 Lead 同步）。
- **P35a 追加残留与 verify 5 残留的关系**：两者同族、互补——P35a 测试了 W2 整对象元素来源（`sa.w=sa.arr[0]`、`sa.arr[0]=sa.arr[1]`、跨局部 `sa.w=sb.arr[0]`/`sa.arr[0]=sb.arr[1]`）及 W2→字段/元素目标；verify 测试了 `.inner` 元素来源（`o.w=sa.arr[0].inner`、`a[0]=sa.arr[0].inner`）与裸局部→字段（`o.w=w`）及独立根 W2/Wn；合并残留 = 裸局部 W2/Wn 整对象（源再用）、元素来源→字段/元素目标（整对象或 `.inner`，同/跨局部；Rust E0508/E0507）、裸局部→字段/元素目标（源再用；E0382）、`O(w2)`/`let h: W2=w2`。**IR-83 OPEN；不新开 IR；R22+ 一并覆盖。**
- **R21 状态**：已收口 21/40；未 clean（P35a/Lead）；verify R21 已到；IR-83 保持 OPEN；v56 不变；R22 WIP 未碰；R22 到齐后 P35b 复核（含本残留/move/FP、R-12/回归/范围/门/CI/回填）。

## 4. 签署与限制

- 本意见为独立评审 L2 只读复核（P35a；task-106）：B9-R21 保守部分收口通过；**IR-83 保持 OPEN [P0]**；元素/字段/元组/数组/实参投影 FN 收口；合法局部移动 FP；残留裸局部 + 追加 A/B/C；R21 未 clean/verify 待；v56 83/OPEN 8；B9 21/40；R22 WIP；不预判 v57；C+4 冻结/D178；C+5=A；D193–D282 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-100/101/task-89 不代签；docs task-105；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/83/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；R22 WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
