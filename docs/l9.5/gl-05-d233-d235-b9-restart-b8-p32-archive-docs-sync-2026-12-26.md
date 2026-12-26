# GL-05 文档同步：B8 归档 29/40（R29 收口；R30–R40 未跑）；P32 归档（R22–R29；R29 verify `f1df908c`；task-90/91 完成）；用户 21:55 恢复；B9 R1–R40 重启；B9-R1 收口/复核/verify（P33a `b0933123`/verify `680605c7`；1/40）；B9-R2 WIP（task-94；2026-12-26 22:0x；不预判 v50）

> **D236 更新**：B9-R1 复核/verify 通过（P33a `b0933123`/verify `680605c7`；44/44；Rust 22=8 拒+14 允；S4/S5/S6 修；S7+array X3/X4→B9-R2+；无新 IR）；B8/P32 归档收尾完成（task-90 `91d2d834`/task-91 `f1df908c`；R29 verify 完成；P32 最终 R22–R29 已独立 verify；R30–R31 未跑）；B9 1/40；B9-R2 WIP；P33 R2–R10 待；v49 不变；不预判 v50。
>
> **D237 更新**：B9-R2 收口（B9 2/40；P33b `36116c04`）；S7 已收口；array X3/X4→B9-R3+；B9-R3 WIP；P33 进度（R1 复核/verify；R2 复核；R2 verify 待）；见 `gl-05-b9-r2-p33b-b9-r3-wip-docs-sync-2026-12-26.md`；下文本节保留 D233–D236 时点。
>
> 角色：并行 AI-1 `docs-delivery`（task-94）｜范围：只 docs（manual/README/HTML 引用、`docs/l9.5/gl-05/06/07*`、`docs/l7/dogfood-*`）；**未改教程/桌面 HTML（Lead 定稿 v0.3.2）、B9-R2+ WIP、verify-b7、C+4/C+3/C+2**；未改设计规范正文/status/核心/CI/C+4 归档；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。触发：D233 暂停（用户 21:0x）；D234 `43863e5b`（用户 21:1x 重启 40 轮）；D235 `0ee09e58`（用户 21:55「恢复」）；R29 `78d71113`/回填 `00fd1cdf`；B9-R1 `f2b1c0c0`/回填 `ed41b771`；P32g `3fc06e4c`；独立 P32 暂停注记 `0b2e94d0`；`docs/l9.5/mainline-40-rounds-2026-12-26-b9.md`；`b9-r1-*`；`b8-r29-*`；Lead。**B9-R2 WIP（不写结果）；B9-R3–R40 待；B8 R30–R40 未跑**：不写 B9 R2+ 结果/v50/array X3/X4 已修；提交前报窗口。

## 1. B8 归档 29/40 / R29 收口 / P32 归档（R22–R29；R30–R31 未跑；R29 verify `f1df908c`）

- **B8 归档 29/40=72.5%**：R1–R29 收口；**R30–R40 未跑（不再启）**；B7 归档 29/40；B8 台账 `docs/l9.5/mainline-40-rounds-2026-12-25-b8.md`。
- **R29 收口**：`78d71113`/回填 `00fd1cdf`；门 **928.0s/1861/0/6/146+QEMU 8/8**；CI **`51950369896` success**；borrow 128→**129**；测试 1861；R-12 11/11；R29=重借用局部 `r=&mut *w.r` 后二元/调用/聚合读根（R1/R5/R6/Q7 允；R2/R3/R4/R7 拒；`holder_used_in_ops_or_later` + R22/R8/R12 祖先事实剥离）；array X3/X4 仍 FP→R30+；Vec X3/X4 非 FP（D231）；Z3/Z4 已允（R28）；**R29 无新 IR**。
- **P32 归档（B8 R22–R29；R30–R31 未跑）**：R22–R29 已复核（P32a–P32g；P32g `3fc06e4c` R29 通过；Q7 更正；R29 无新 IR）；**R29 verify 完成（verify `f1df908c`；P32 最终 R22–R29 已独立 verify；task-91 完成）**；R30–R31 未跑（B8 归档）；****P32 终稿/归档完成（independent `91d2d834`/verify `f1df908c`；R22–R29 归档复核通过；task-90/91 完成）**；R30–R31 未跑**；独立 P32 暂停注记 `0b2e94d0`；P32a–P32g 结论保留；IR-78/IR-79 CLOSED_BY_REVIEW；array X3/X4 保守 FP→B9-R2+（不属 IR）。
- **暂停/恢复**：D233 用户 21:0x 暂停 → B8 在 R29 收口后暂停；D234 用户 21:1x「先清除后台准备好的待发送目标轮次。然后重新开40轮…」→ scheduled tasks 0、无运行中作业、旧 B8 goal paused；**B8 归档 29/40**；新批 B9 R1–R40 从第一轮开始；D235 用户 21:55「恢复」→ 新 goal active/armed 自动续跑 B9 R1–R40（max 45）。

## 2. B9 R1–R40 重启；B9-R1 收口/复核/verify（1/40；P33a `b0933123`/verify `680605c7`；44/44；Rust 22=8 拒+14 允；无新 IR）；B9-R2 WIP；P33

- **B9 基线/台账**：基线=B8 R29 收口 `00fd1cdf`（v49 79/OPEN 7；IR-78/IR-79 CLOSED_BY_REVIEW；borrow 129；测试 1861；array X3/X4 仍 FP）；台账 `docs/l9.5/mainline-40-rounds-2026-12-26-b9.md`；规则同 B8（GAP-03 主线 + 每轮增量/测试/证据/文档/状态/提交/CI/回填/孤儿清理；不新增 Gate/语法；新 P0 报 Lead）；**B9 40 轮跑完自停并写摘要**；**不预判 v50**。
- **B9-R1 收口（B9 1/40）**：`f2b1c0c0`/回填 `ed41b771`；门 **943.3s/1862/0/6/146+QEMU 8/8**；CI **`51953235872` success**；borrow 129→**130**；测试 1862；R-12 11/11；**B9 1/40**；B9-R1=重借用局部跨根祖先事实（R29 边界 FP 修复）：S4 `r.b+q.b`/S5 `f(r.b,q.b)`/S6 `(r.b,q.b)` 旧拒→允（祖先 w 不再用时剥离其**全部**根事实 p/q）；T1–T5 拒；S1/S2/S3/S8/S9 允；**S7 嵌套重借用 + array X3/X4 仍 FP→B9-R2+**；**B9-R1 无新 IR**；B9-R1 报告 `b9-r1-reborrow-ancestor-other-root-2026-12-26.md`（引用其 §6 门/CI 由回填/台账）。
- **B9-R2 WIP（不写结果）**：lock `mainline B9-R2 nested reborrow`；嵌套重借用（S7）+ array X3/X4 待 R2+；**未收口/未复核；不写 B9 R2+ 结果**；B9-R3–R40 待。
- **P33 = B9 R1–R10**（independent task-92；verify task-93；docs task-94）；P33 终稿/复核待 B9 R1–R10 收口；**不预判 v50**。
- **v49 不变**：**79 findings；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 64（63+CWL 1）；P0 41/38 闭**；IR-78/IR-79 CLOSED_BY_REVIEW；**不预判 v50**；无 P0 waiver。

## 3. task-89 / GAP-35 矩阵（保留；GAP-35 仍 OPEN）

- **repair task-88**：`0a999265`+`58256df1`；便携 zip `install.ps1` 先卸后装；10 文件。
- **独立 verify task-89（`d89db2aa`）通过**：新 upgrade smoke **157/0**、旧代码 **F2P 58/99**（预期）、install-smoke **25/0**、install-snapshot **19/0**、手工 fixture **5/5**；旧 blob `13cd563d…` 自 `b1d569b8` 未变；无 core/B8/C+4/C+5/C+3/C+2。
- **GAP-35 仍 OPEN**：仅本机 TEMP fixture；真实 portable/full zip/Setup 仍 12-22 旧构建未重打；clean-env ENV_BLOCKED；真实 clean Windows VM 未跑；编辑器未验；停进程/单实例/硬杀断电/磁盘满（仅注入式 mid-copy）/4h/4j OS 级未覆盖；无 manifest 残余不自动清；Inno/tar/deb/rpm 不在 task-88；D180 语言侧 `1f793719` 保留；**不写已支持/已验收/已关闭**。

## 4. 教程 / 保留 / 不写

- **教程 v0.3.2（Lead `76e09be5`；本批不改教程/桌面 HTML）**：`@` 仅 3.2–3.3/FAQ/附录；普通示例无 `#[panic_handler]` 开头（附录 H；裸机保留）；旧 v0.3.0/v0.3.1 作废；**HTML 254,082 B / `6f814e0a79f6950d4202dc5ae67235a7a65494a32fbc63009d7d47262d43a4c5` @16:32:30**；归档 `Man语言-零基础教程-2026-12-26-v032-254082.html`；**27 份 + 27/27 MATCH**；`-v032`：示例 34/34、完整块 11/11、片段清单 39（模板 28/28）。
- **文档同步**：README v0.4.12 + §35（§34 标注 D233–D235 见 §35）；第 18 章 B8 归档/P32 归档/B9-R1/B9-R2 行 + §18.30；第 15 章 §15.3；第 14/16/17 章；新 `gl-05-d233-d235-b9-restart-b8-p32-archive-docs-sync-2026-12-26.md`；上一批记录加 D233–D235 注；c4 §33、requests、plan §50、b6 §39、gl-06/dogfood、gl-07 §0.32、correction §33、archive §41。
- **保留**：D215–D235、B7/B8 归档 29/40、R24–R29 收口、IR-78/IR-79 CLOSED、v47/v48/v49 保留、task-63、D180 语言侧 `1f793719` 已实现；C+4 冻结/DEFERRED（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29；C+5=A）；D185/D186；D193–D198/设计 26/27（未实现/未冻结）；不发布/P0 不 waiver/L2；不代签。
- **不写**：B9 R2+ 结果（B9-R2 WIP 未审；B9-R3–R40 待；P33 未收口）；array X3/X4/S7 已修；v50；B8 R30–R40 结果（未跑）；B9 收口/clean；C+5/发布；P0 waiver；B7/B8/B9 轮次=Gate-L/1.0；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。
- **仍待**：B9-R2 收口/回填/CI/复核；B9-R3–R40；P33（B9 R1–R10）；R29 verify 补（verify task-91）；P32 终稿/归档完成（independent `91d2d834`/verify `f1df908c`；R22–R29 归档复核通过；task-90/91 完成）；R30–R31 未跑；array X3/X4/S7 保守 FP；真实 portable zip 重打/clean VM/编辑器/停进程/单实例/硬杀/磁盘满/4h/4j（GAP-35 OPEN）；独立 verify 后续；C+4 冻结/DEFERRED；设计 26/27 评审/冻结；D196 芯片清单；R-03/R-11；binary_stale；R-05/R-09；IR-28/29/35/38；F-03/F-02；C+3 冻结/发布口径。
