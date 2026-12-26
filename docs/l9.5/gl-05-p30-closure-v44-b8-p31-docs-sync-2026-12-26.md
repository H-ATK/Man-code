# GL-05 文档同步：P30 收口（IR-68..72 → CLOSED_BY_REVIEW；v44 72/OPEN 7）；B8 R1–R21/P31；教程 v0.3.2（task-87；2026-12-26 17:0x；不预判 v46）

> **D223/D224 更新**：IR-78 [P0] OPEN/v46（78/OPEN 8；P0 4；closed 62；P0 40/36）；R23 收口（B8 23/40）；R24 WIP/R25；task-89 独立 verify 通过/GAP-35 OPEN；P32=B8 R22–R31（R22/R23 已复核；R24 复核中）；见 `gl-05-ir78-v46-r23-r24-task89-gap35-docs-sync-2026-12-26.md`；下文本节保留 D219–D222 时点。
>
> **D221 收口更新**：P31 收口（B8 R1–R21；**IR-73..77 → CLOSED_BY_REVIEW（P0；fix R1–R5）**；**v45 77/OPEN 7（P0 3；P2 4）；closed 62（61+CWL 1）；P0 39/36 闭**；independent `39d51f37`/verify `8af31022`；R21 S6→R22 `0b2b508c`；B7 归档 29/40；B8 21/40；R22 回填 `0cc293a6`（门尝试2 1086.1s/1853；CI `51927171521` success；borrow 121；B8 22/40）；**P32 = B8 R22–R31（另批）**；**不预判 v46**）；证据 `p31-closure-b8-r1-r21-v45-2026-12-26.md`。下文本节保留 D219/D220（P30/v44）时点。
>
> 角色：并行 AI-1 `docs-delivery`（task-87；合并 task-84 WIP）｜范围：只 docs（manual/README/HTML 引用、`docs/l9.5/gl-05/06/07*`、`docs/l7/dogfood-*`）；**未改教程/桌面 HTML（Lead 已定稿）**；未改设计规范正文/status/核心/CI/C+4 归档/C+3/C+2/主线 WIP；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。触发：D219 恢复（用户 17:03）；D220 P30 收口 `48b06a49`；`p30-closure-b7-r24-r29-v44-2026-12-26.md`；independent `1286739c`；verify `ed765d6a`；B8 台账；教程 v0.3.2 `76e09be5`；Lead task-87。**P31 复核/verify 完成（复核通过；IR-73..77 待 Lead 登记/收口；v44 不变）、R22+ 不入批**：不预判 v46；不写 B8 收口/IR-73..77 关闭。

## 1. P30 收口 / v44（D220）

- **P30 复核通过**：independent `1286739c` + verify `ed765d6a`（66 新探针×R23–R29=462/462；old 55×=330/330；B7 54×=324/324；合计 **1116/1116**；R-12 11/11；Rust 31=20 拒+11 允；H6 Rust E0499 更正）；R24–R29 六轮均核验；**IR-68/69/70/71/72 → CLOSED_BY_REVIEW（P0；fix R24–R28）**；R29 为 FP 修复、无新 IR；R1/P16 残余→B8-R1/IR-73 候选（不属 P30）。
- **v44**：**72 findings / CLOSED_BY_REVIEW 56 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 57（56+CWL 1）；P0 34/31 闭**；**不预判 v46**；IR-48..62 CLOSED；IR-63..72 CLOSED_BY_REVIEW；R30–R40 未跑。
- **B7 归档 29/40=72.5%**；R1–R29 收口；B7 台账 `mainline-40-rounds-2026-12-24-b7.md`；B7 轮次≠GAP-03/Gate-L 完成。
- **R29 残余**：R1 `two(a,a)`、P16 `apply_mut` 内 `f(a,a)` → **B8-R1 已修（IR-73 候选；B8 范围）**；不属 P30、不关闭。

## 2. B8 R1–R21 / P31（21/40=52.5%；R22+ 不入批；不预判 v46）

- **B8 22/40=55%（R22 收口；P31 时点 21/40）**：R1–R21 收口；R21 `0215873d`/回填 `e53004f3`/门 859.8s/1852/CI `51921479878` success/borrow 120；R22–R40 恢复；**R22 回填 `0cc293a6`（不入 P31；B8 22/40）**；**P32 = B8 R22–R31（另批）**；B8 台账 `docs/l9.5/mainline-40-rounds-2026-12-25-b8.md`。
- **IR-73..77 → CLOSED_BY_REVIEW（P0；P31/D221；fix R1–R5）**：R1 **IR-73** `&mut` 引用参数多实参别名未检（`two(a,a)`/`apply_mut` 内 `f(a,a)`；旧允 FN；E0499）；R2 **IR-74** 闭包捕获含 `&mut` 聚合后根窗口未检；R3 **IR-75** 重赋值 `&mut` 引用字段后旧根借用未随聚合存活；R4 **IR-76** `vec_pop`/`vec_remove`/`vec_swap_remove` 取出的 `&mut` 元素未建事实；R5 **IR-77** 聚合元素（`Vec<WR>`/`Vec<WR2>`）pop/remove 取出的含 `&mut` 聚合未建事实；R1–R5 测试 4+4/轮；borrow 99→104；总测试 1832–1836；门 937.3/802.1/794.0/893.7/931.7s；CI `51802269662`/`51804273604`、`51867036438`、`51869639375`、`51872227585`、`51874835028` 全 success（4/4）。
- **R6–R21 边界修复（FP/FN；不新增 IR）**：R6 重赋值旧借结束；R7 闭包捕获③窗口化；R8 实参从左到右 NLL；R9 实参临时 `&mut` 借次序；R10 实参临时 `&mut` 活到调用；R11 二元操作数从左到右 NLL；R12 聚合字段从左到右 NLL+重挂仅含引用聚合；R13 方法接收者两阶段保留期；R14 方法接收者两阶段保留创建/共享借用；R15 trait impl 方法接收者两阶段；R16 经 `&mut` 参数/引用字段接收者；R17 经 `&mut` 参数/引用字段接收者+不相交 `&mut` 实参；R18 接收者根共享重借用；R19 赋值先求值 RHS；R20 复合赋值先 RHS（lowering）；R21 `&mut` 引用字段方法接收者边界（lowering；S6 残余→R22）；borrow 104→120；总测试 1836→1852；**不预判 v46**。
- **P31 收口（D221）**：independent `39d51f37`/verify `8af31022`（3762/3762；R-12 11/11×21；borrow 100–120；Rust 54=29 拒+25 允；21/21 CI success；R8 rerun `51887151721`）；**IR-73..77 → CLOSED_BY_REVIEW（P0；fix R1–R5）**；**v45 77/OPEN 7（P0 3；P2 4）；closed 62（61+CWL 1）；P0 39/36 闭**；R21 S6→R22 `0b2b508c`（不入 P31；R22 回填 `0cc293a6`；P32 继续）；**P32 = B8 R22–R31（另批；不预判 v46）**。
- **保留**：D215–D220、task-63 `202c1efe`/`db5c04d3`（六套 PASS；自复验非独立）、**D180 语言侧 `1f793719` 已实现（D209）；clean VM/编辑器/独立复核未完成；便携 zip 代码已实现（task-88 `0a999265`+`58256df1`；本机 fixture 157/0、25/0、19/0；旧 F2P 58/99；独立 verify task-89 通过（`d89db2aa`）；真实 zip/clean VM/编辑器未验）；GAP-35 OPEN；不写已验收/已支持/已发布**、D207/D206/D202/D201/D200/D199/task-62、D193–D198/设计 26/27（未实现/未冻结）、**C+4 冻结/DEFERRED（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29；C+5=A）**、D185/D186、D183/D184r、D179/D180；C+3/C+2 不动；不发布/P0 不 waiver/L2；不代签。

## 3. 教程 v0.3.2 / HTML / 证据

- **教程 v0.3.2（Lead `76e09be5`；本批不改教程/桌面 HTML）**：`@` 仅 3.2–3.3/FAQ/附录；普通示例无 `#[panic_handler]` 开头（当前 host 链接限制，非头文件/语言声明；附录 H；裸机 11.1 保留）；旧 v0.3.0/v0.3.1 快照作废并移除；**桌面 HTML 254,082 B / SHA256 `6f814e0a79f6950d4202dc5ae67235a7a65494a32fbc63009d7d47262d43a4c5` @2026-12-26 16:32:30**（md 104,472 B@16:31:47）；归档 `Man语言-零基础教程-2026-12-26-v032-254082.html`，**27 份 HTML + 27/27 MATCH**。
- **证据 `-v032`**：示例 **34/34**；完整块 **11/11**；片段清单 **39（63 块；11 complete-main、2 QEMU、7 命令、4 planned）**；模板校验 **28/28**（19 自包含+1 上下文+8 非代码；0 failed/0 missing）；GL-07/BI 未重跑（上次 0 fail/2 warn/5 info + BI 0 fail/1 warn/3 info）。
- **文档同步**：README v0.4.5 + §29（§28 标注 D220 收口）；第 18 章 R24–R29/v44/B8/P31 行 + §18.23；第 15 章 §15.3；第 14/16/17 章；新 `gl-05-p30-closure-v44-b8-p31-docs-sync-2026-12-26.md`；旧 `gl-05-r24-r29...` 加 D220 注；c4 §26、requests、plan §43、b6 §32、gl-06/dogfood、gl-07 §0.25、correction §26、archive §34。
- **不写**：R22+ 结果（P32=B8 R22–R31 进行中；不预判 v46）；v46；B8 收口/clean；C+5/发布；P0 waiver；B7/B8 轮次=Gate-L/1.0；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。
- **仍待**：P31 复核/verify（IR-73..77 登记；不预判 v46）；B8 R22–R40（R22+ 不入 P31）；clean VM（GAP-35 OPEN）；便携 zip；编辑器（待 Gate-E）；独立复核；C+4 冻结/DEFERRED；设计 26/27 评审/冻结；D196 芯片清单；R-03/R-11；binary_stale；R-05/R-09；IR-28/29/35/38；F-03/F-02；C+3 冻结/发布口径。
