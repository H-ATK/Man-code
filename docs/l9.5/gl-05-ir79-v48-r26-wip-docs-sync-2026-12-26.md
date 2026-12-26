# GL-05 文档同步：IR-79 [P0] OPEN / v48 79/OPEN 8；R26 WIP（不写结果）；R27+ 根解析；P32（task-87 后续；2026-12-26 19:5x；不预判 v49）

> **D229/D230 更新**：R26 收口（B8 26/40）；IR-79 → CLOSED_BY_REVIEW [P0]；v49 79/OPEN 7（P0 3；P2 4；closed 64；P0 41/38）；A10 更正；R27 WIP；见 `gl-05-ir79-closed-v49-r26-a10-docs-sync-2026-12-26.md`；下文本节保留 D228 时点。
>
> 角色：并行 AI-1 `docs-delivery`（task-87 后续）｜范围：只 docs（manual/README/HTML 引用、`docs/l9.5/gl-05/06/07*`、`docs/l7/dogfood-*`）；**未改教程/桌面 HTML（Lead 定稿 v0.3.2）、B8 R26+/R27+ WIP、verify-b7、C+4/C+3/C+2**；未改设计规范正文/status/核心/CI/C+4 归档；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。触发：D228 `241abab6`；R26 `31282152`；`ir-79-r26-array-elem-receiver-fn-2026-12-26.md`；`b8-r26-array-ref-field-ir79-2026-12-26.md`；independent P32d；Lead。**R26 WIP（门运行中；不写 R26 结果）；R27–R31 待；P32 未收口**：不写 IR-79 已修/已关闭/v49；提交前报窗口。

## 1. IR-79 [P0] OPEN / v48（D228；不写已修/已关闭/v49）

- **IR-79 [P0] OPEN（未关闭；不预判 v49）**：数组元素 `&mut` 引用字段接收者 `a[0].r.bump(p.b)`（X1/X2/X5/X6/X7）R25 仍允（FN），R26 保守收口改拒；Rust E0503/E0499；X3 `a[0].r.bump(a[0].r.b+1)`、X4 `add_mut(&mut *a[0].s)` Rust 允但 R26 拒（保守 FP）；Z3/Z4 仍保守 FP→R27+；Z1/Z2 零实参允；结构体保持；根因：R21 lowering 自动重借用事实对**数组元素**（投影 `[Index, Field r]`；IR-78 只覆盖 Vec `Field "ptr"`）未解析到元素根 p/q；R26 以「接收者路径含 `Index` + 有实参 → 不自动重借用」保守收口；**R27+ 待真正根解析/实参分析**；R26 无其它新 P0；记录 `docs/l9.5/ir-79-r26-array-elem-receiver-fn-2026-12-26.md`。
- **v48**：**79 findings / CLOSED_BY_REVIEW 62 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 8（P0 4：IR-01/02/03/79；P2 4：IR-28/29/35/38；P1 0）；closed 63（62+CWL 1）；P0 41/37 闭**；IR-48..62 CLOSED；IR-63..78 CLOSED_BY_REVIEW；**IR-79 OPEN**；**不预判 v49**；B7 归档 29/40；B8 25/40（R26 WIP）；P32=B8 R22–R31。
- **R26 WIP（不写结果）**：`31282152`；数组元素字段引用读 FP 修复（A1–A4/A10 R25 拒→R26 允；A8/A9/A11 保持拒）+ 发现 IR-79 并保守收口；**门运行中；未收口/未复核**；B8 25/40（R26 未收口）；R27–R31 待；**不写 R26 结果/borrow/测试/门/CI**；R26 报告 `b8-r26-array-ref-field-ir79-2026-12-26.md`（只读引用，不预判）。
- **独立 P32d**：确认 IR-79（数组元素接收者 FN）；R26 保守收口 X1/X2/X5/X6/X7 改拒；X3/X4/Z3/Z4 保守 FP→R27+；R26 无其它新 P0；**P32**：R22–R25 已复核/verify；R26 复核待收口；R27–R31 待；P32 终稿待 R22–R31；**不预判 v49**；B8 25/40 已收口（R26 WIP 后 26/40）。

## 2. 保留：R24/R25 收口；IR-78 → CLOSED_BY_REVIEW；v47（D225–D227）

- **R24 收口**：`61d953a9`/回填 `d66a1d90`；门 975.6s/1855；CI `51935210961` success；borrow 123；Vec 元素字段读后读根 FP；发现 IR-78；B8 24/40=60%；verify `06c64e2c`；D226 更正 W1/W2/B4 Rust E0503 拒（R24 §4“rustc 允”不成立；R25 不改允）。
- **R25 收口**：`bfcb0c29`/回填 `78a162c4`；门 1059.0s/1856；CI `51937899340` success；borrow 124；`l-mir/lower.rs`+borrow；B8 25/40=62.5%。
- **IR-78 → CLOSED_BY_REVIEW [P0]（D227；P31 覆盖缺口）**：X1–X7 R24 允→R25 拒；X8 保持拒；Z11 保守；Z3/Z4（`bump(1)`/`bump(z1)`）保守 FP→R26+（非 P0/不属 IR-78）；Z1/Z2/Z5/Z7/Z8/Z9/Z10/Z12 允；Z6 保持拒；W1/W2/B4/D5 真实读保持拒且 Rust E0503；D5 ignore 形态保守非 FN；无新 FN；Rust 25=14 拒+11 允；verify `55b2040d`（125/125；R-12 11/11；borrow 124/124）；independent P32c `80b1e129`；v47 78/OPEN 7（D227 时点；closed 63；P0 40/37 闭）；P31/v45 结论不变。
- **P32 = B8 R22–R31**：R22–R25 已复核/verify（P32a/P32b/P32c；verify `92ab3b70`/`06c64e2c`/`55b2040d`）；R26 复核待收口；R27–R31 待；P32 终稿待 R22–R31；**不预判 v49**。

## 3. task-89 / GAP-35 矩阵（保留；GAP-35 仍 OPEN）

- **repair task-88**：`0a999265`+`58256df1`；便携 zip `install.ps1` 先卸后装；10 文件。
- **独立 verify task-89（`d89db2aa`）通过**：新 upgrade smoke **157/0**、旧代码 **F2P 58/99**（预期）、install-smoke **25/0**、install-snapshot **19/0**、手工 fixture **5/5**；旧 blob `13cd563d…` 自 `b1d569b8` 未变；无 core/B8/C+4/C+5/C+3/C+2。
- **GAP-35 仍 OPEN**：仅本机 TEMP fixture；真实 portable/full zip/Setup 仍 12-22 旧构建未重打；clean-env ENV_BLOCKED；真实 clean Windows VM 未跑；编辑器未验；停进程/单实例/硬杀断电/磁盘满（仅注入式 mid-copy）/4h/4j OS 级未覆盖；无 manifest 残余不自动清；Inno/tar/deb/rpm 不在 task-88；D180 语言侧 `1f793719` 保留；**不写已支持/已验收/已关闭**。

## 4. 教程 / 保留 / 不写

- **教程 v0.3.2（Lead `76e09be5`；本批不改教程/桌面 HTML）**：`@` 仅 3.2–3.3/FAQ/附录；普通示例无 `#[panic_handler]` 开头（附录 H；裸机保留）；旧 v0.3.0/v0.3.1 作废；**HTML 254,082 B / `6f814e0a79f6950d4202dc5ae67235a7a65494a32fbc63009d7d47262d43a4c5` @16:32:30**；归档 `Man语言-零基础教程-2026-12-26-v032-254082.html`；**27 份 + 27/27 MATCH**；`-v032`：示例 34/34、完整块 11/11、片段清单 39（模板 28/28）。
- **文档同步**：README v0.4.9 + §32（§31 标注 D228 见 §32）；第 18 章 v48/IR-79/R26 行 + §18.27；第 15 章 §15.3；第 14/16/17 章；新 `gl-05-ir79-v48-r26-wip-docs-sync-2026-12-26.md`；ir78-v46/ir79 记录加 D228 注；c4 §30、requests、plan §47、b6 §36、gl-06/dogfood、gl-07 §0.29、correction §30、archive §38。
- **保留**：D215–D228、R24/R25 收口、IR-78 CLOSED/v47、task-63、D180 语言侧 `1f793719` 已实现；C+4 冻结/DEFERRED（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29；C+5=A）；D185/D186；D193–D198/设计 26/27（未实现/未冻结）；不发布/P0 不 waiver/L2；不代签。
- **不写**：IR-79 已修/已关闭/已复核；R26+ 结果（R26 WIP 未审；R27–R31 待；P32 未收口）；v49；B8 收口/clean；C+5/发布；P0 waiver；B7/B8 轮次=Gate-L/1.0；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。
- **仍待**：R26 收口/回填/CI/复核；R27–R31；P32 终稿（R22–R31）；IR-79 修/R27+ 根解析；R25 残余 Z3/Z4→R26+；真实 portable zip 重打/clean VM/编辑器/停进程/单实例/硬杀/磁盘满/4h/4j（GAP-35 OPEN）；独立 verify 后续；C+4 冻结/DEFERRED；设计 26/27 评审/冻结；D196 芯片清单；R-03/R-11；binary_stale；R-05/R-09；IR-28/29/35/38；F-03/F-02；C+3 冻结/发布口径。
