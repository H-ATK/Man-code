# GL-05 文档同步：R24/R25 收口；IR-78 → CLOSED_BY_REVIEW；v47 78/OPEN 7；R26 WIP；P32（task-87 后续；2026-12-26 19:3x；不预判 v48）

> **D228 更新**：IR-79 [P0] OPEN / v48（79/OPEN 8；P0 4；closed 63；P0 41/37）；R26 WIP（不写结果）；R27+ 根解析；P32=B8 R22–R31；见 `gl-05-ir79-v48-r26-wip-docs-sync-2026-12-26.md`；下文本节保留 D225–D227 时点。
>
> 角色：并行 AI-1 `docs-delivery`（task-87 后续）｜范围：只 docs（manual/README/HTML 引用、`docs/l9.5/gl-05/06/07*`、`docs/l7/dogfood-*`）；**未改教程/桌面 HTML（Lead 定稿 v0.3.2）、B8 R26+/R27+ WIP、verify-b7、C+4/C+3/C+2**；未改设计规范正文/status/核心/CI/C+4 归档；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。触发：D225 `1ecebbe2`；D226 `9a6d825a`；D227 `f0d6e0cb`；R24 `61d953a9`/回填 `d66a1d90`；R25 `bfcb0c29`/回填 `78a162c4`；verify `55b2040d`；independent P32c `80b1e129`；`docs/l9.5/ir-78-*`、`b8-r24-*`、`b8-r25-*`；Lead。**R26 WIP、R27–R31 待、P32 未收口**：不写 R26+ 结果/v48；提交前报窗口。

## 1. R24 收口 / D225–D226（B8 24/40=60%；IR-78 发现与更正；R25 WIP）

- **R24 收口**：`61d953a9`/回填 `d66a1d90`；门 **975.6s/1855/0/6/146+QEMU 8/8**；CI **`51935210961` success**；borrow **123**；测试 1855；Vec 元素里的 `&mut` 引用字段读后读根（R23 边界 FP 修复；V1/V2/V6/V7/V18/Y1 允；V4/V8/V10/V12/Y6 拒）；**发现 IR-78**（R25 残留）；**B8 24/40=60%**；verify `06c64e2c` 加入 P32 R23/R24 与 IR-78 独立复现（12+25 探针 R21–R24=148/148；IR-78 X1–X7 R21–R24 允 vs Rust E0503/E0502/E0499；X8 拒一致；D5 待 R25）。
- **D226 更正**：**W1/W2/B4 独立 Rust 复核均 E0503 拒**（R24 报告 §4“rustc 允”不成立；已加 Lead correction）；**R25 不应改允 W1/W2/B4**（否则新 FN）；D5 待 R25；R25 正确方向=仅修 IR-78（X1–X7 改拒/X8 保持）+更正报告。
- **独立 P32c（R24 阶段）**：R24 修 V1/V2/V6/V7/V18/Y1 6 探针；V4/V8/V10/V12/Y6 保持拒；IR-78 X1–X7 R21–R24 均允（FN）、X8 拒；Rust X1–X7 E0503/E0502/E0499；R24 无超出 IR-78 新候选；borrow 123/1855；R-12 11/11；B8 R1–R23 探针 6 diff；B7 255 探针 0 diff；K1/K2 报告行更正。

## 2. R25 收口 / IR-78 → CLOSED_BY_REVIEW / v47（D227）

- **R25 收口**：`bfcb0c29`/回填 `78a162c4`；门 **1059.0s/1856/0/6/146+QEMU 8/8**；CI **`51937899340` success**；borrow 123→**124**；测试 1856；范围 `l-mir/lower.rs` +12/-1 + `borrow` +120；**B8 25/40=62.5%**；R26 WIP；R27–R31 待；B7 归档 29/40。
- **IR-78 → CLOSED_BY_REVIEW [P0]（D227；P31 覆盖缺口记录；P31/v45 结论不变）**：R25 保守收口：**X1–X7 R24 允→R25 拒**；X8 保持拒；Z11 0→1（保守）；Z1/Z2/Z5/Z7/Z8/Z9/Z10/Z12 允；Z6 保持拒；**Z3/Z4（`bump(1)`/`bump(z1)`）R24 允→R25 拒（Rust 允；已知保守 FP；非 P0/不属 IR-78；候选 R26+）**；**W1/W2/B4/D5 真实读 R21–R25 保持拒（Rust E0503；D226 更正已确认；非 FP；R25 不改允）**；D5 ignore 形态 Man 拒/Rust 允（保守；非 FN）；**无新 FN**；Rust 25=14 拒+11 允；B8 171/B7 175 R24→R25 0 diff。
- **verify `55b2040d`**：25 探针×R21–R25=**125/125**；R-12 11/11；borrow 124/124；crates 仅 `l-mir/lower.rs`+`borrow`；R25 已收口；IR-78 保守修复（不代签/不关闭）；P32c 待。
- **independent P32c `80b1e129`**：B8 R24–R25/IR-78 复核通过；**IR-78 → CLOSED_BY_REVIEW [P0]**；R25 残余 Z3/Z4 保守 FP→R26+；R26–R31 待；**D227 Lead 登记/收口**。
- **v47**：**78 findings；CLOSED_BY_REVIEW 62；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 63（62+CWL 1）；P0 40/37 闭**；IR-48..62 CLOSED；IR-63..77 CLOSED_BY_REVIEW；**IR-78 CLOSED_BY_REVIEW**；**不预判 v48**；无 P0 waiver。
- **P32 = B8 R22–R31**：R22/R23/R24/R25 已复核/verify（P32a/P32b/P32c；verify `92ab3b70`/`06c64e2c`/`55b2040d`）；**R26 WIP（不写结果）；R27–R31 待**；P32 终稿待 R22–R31 齐；**不预判 v48**。

## 3. task-89 / GAP-35 矩阵（保留；GAP-35 仍 OPEN）

- **repair task-88**：`0a999265`+`58256df1`；便携 zip `install.ps1` 先卸后装；10 文件。
- **独立 verify task-89（`d89db2aa`）通过**：新 upgrade smoke **157/0**、旧代码 **F2P 58/99**（预期）、install-smoke **25/0**、install-snapshot **19/0**、手工 fixture **5/5**；旧 blob `13cd563d…` 自 `b1d569b8` 未变；无 core/B8/C+4/C+5/C+3/C+2。
- **GAP-35 仍 OPEN**：仅本机 TEMP fixture；真实 portable/full zip/Setup 仍 12-22 旧构建未重打；clean-env ENV_BLOCKED；真实 clean Windows VM 未跑；编辑器未验；停进程/单实例/硬杀断电/磁盘满（仅注入式 mid-copy）/4h/4j OS 级未覆盖；无 manifest 残余不自动清；Inno/tar/deb/rpm 不在 task-88；D180 语言侧 `1f793719` 保留；**不写已支持/已验收/已关闭**。

## 4. 教程 / 证据 / 保留 / 不写

- **教程 v0.3.2（Lead `76e09be5`；本批不改教程/桌面 HTML）**：`@` 仅 3.2–3.3/FAQ/附录；普通示例无 `#[panic_handler]` 开头（附录 H；裸机保留）；旧 v0.3.0/v0.3.1 作废；**HTML 254,082 B / `6f814e0a79f6950d4202dc5ae67235a7a65494a32fbc63009d7d47262d43a4c5` @16:32:30**；归档 `Man语言-零基础教程-2026-12-26-v032-254082.html`；**27 份 + 27/27 MATCH**；`-v032`：示例 34/34、完整块 11/11、片段清单 39（模板 28/28）。
- **文档同步**：README v0.4.8 + §31（§30 标注 D225–D227 见 §31）；第 18 章 v47/IR-78/R24–R26 行 + §18.26；第 15 章 §15.3；第 14/16/17 章；新 `gl-05-r24-r25-ir78-closed-v47-docs-sync-2026-12-26.md`；ir78-v46 记录加 D225–D227 注；c4 §29、requests、plan §46、b6 §35、gl-06/dogfood、gl-07 §0.28、correction §29、archive §37。
- **保留**：D215–D227、task-63、D180 语言侧 `1f793719` 已实现；C+4 冻结/DEFERRED（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29；C+5=A）；D185/D186；D193–D198/设计 26/27（未实现/未冻结）；不发布/P0 不 waiver/L2；不代签。
- **不写**：R26+ 结果（R26 WIP 未审；R27–R31 待；P32 未收口）；v48；B8 收口/clean；C+5/发布；P0 waiver；B7/B8 轮次=Gate-L/1.0；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。
- **仍待**：R26 收口/回填/CI/复核；R27–R31；P32 终稿（R22–R31）；R25 残余 Z3/Z4 保守 FP→R26+；真实 portable zip 重打/clean VM/编辑器/停进程/单实例/硬杀/磁盘满/4h/4j（GAP-35 OPEN）；独立 verify 后续；C+4 冻结/DEFERRED；设计 26/27 评审/冻结；D196 芯片清单；R-03/R-11；binary_stale；R-05/R-09；IR-28/29/35/38；F-03/F-02；C+3 冻结/发布口径。
