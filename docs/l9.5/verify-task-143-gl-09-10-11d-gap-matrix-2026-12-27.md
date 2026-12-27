# task-143（夜间并行 ②）：GL-09 / GL-10 / GL-11d 缺口矩阵刷新（22:2x；在 task-115 36 项矩阵上更新）

> 角色：verify-release（task-143）。**不是门通过/验收/签核**；**Gate-L NOT_PASSED；1.0 未完成；不发布；P0 不 waiver；L2；IR-83 OPEN；GAP-35 OPEN；GL-05/06 未关闭（GL-07 已 CLOSED F1 限定；整体 1/3）**；无付费。基线：`verify-gate-l-other-key-blocks-t115-2026-12-27.*`（36 项全表）。本表只列**变化/最新状态**；未变项沿用 task-115（仍 PARTIAL/GAP/ENV）。
> 快照：B13 5/40 活跃（R1–R5；R5 A65；非 B9）；B10 28/40 停、B11 6/40 停、B12 1/40 停；B9 clean 36/40；R25–R28/B11 R1–R6/B12 R1/B13 R1 CI success（R2/R4 快照 in_progress；R5 待回填）；UEFI app 级 OVMF 真启动已有测试，kernel EFI stub 未实现（task-122；本夜可行性报告）；clean VM：Ubuntu（task-120）+ Fedora 43（本夜 62/0/3）已跑；Debian 镜像占位、Windows clean VM ENV/USER；air-gap 严格未做。

## 1. 变化摘要（vs task-115）

| 领域 | 最新状态 | 证据/变化 |
|---|---|---|
| **GL-07** | **CLOSED（F1 限定）** | D385/D386；R-04 BI 单源 + R-03 + A57 限定 + fresh 0/0/5 + post-R-04 CI `52104731344` 4/4；GL-05/06 仍 0/2；**GL-07 关闭不使 Gate-L 通过** |
| GL-04c | 🟡 设计草案（未实现/未关闭） | task-146 GL-04c 语言层设计（Copy-only SpinLock/Once；SL-6；ISR 保守）；Lead 批准 M1 Q1–Q9（D390/D391）；B13 R3 docs-only 评估；**未实现、未关闭** |
| GAP-03 / GAP-07 / GAP-25 | **仍 OPEN** | B10 R25–R28（never-call store void P1→修；Never 边界；A60/A61）、B11–B13（A62–A65；GAP-25 批 11–17）持续收窄；**P0 不 waiver；非新 IR/P0（Lead D391）；verify pending（task-149）** |
| IR-83 | **OPEN** | A57 仅行为 FIXED/限定（非通用安全）；B13 非 B9；不关 IR |
| CI（B10/B11/B12/B13） | 多数 success；部分 pending | B10 R25 0813ca2e / R26 603cc8f8 / R27 50490f00 / R28 f2d7ec00：run 均 success；B11 R1–R6：success；B12 R1 2e43089e success；B13 R1 34efe10e success；**B13 R2 8653e167（run 52118586908）、R4 11062e0f（52119189474）快照 in_progress**；B13 R3 26ddcebd docs；R5 待回填；另 `241cd7dd` run `52107148295` failure（DAP 3 tests；task-148 待 triage；保留 failure） |

## 2. GL-09（地基硬化）— PARTIAL/GAP（较 task-115 无门级变化；A57/GL-07 更新）

- **语义/借用/并发（GL09-01/02/03）**：PARTIAL。B10 R24–R28/B11–B13 修复 + GAP-25 批 11–17（误编译探针 29/29 级）；A57 行为 FIXED（非安全）；**GAP-03/07/25 仍 OPEN**；**GL-04c 仅设计草案（未实现/未关闭）**；SMP 真机/QEMU SMP 证据仍缺。
- **能力/地址空间（GL09-04）**：GAP。GL-04d 未做（GAP-07 P0）；A62–A64（GL-04a FP 收窄）属 GL-04a 非 GL-04d。
- **生命周期/分配（GL09-05）**：PARTIAL。B11 R2–R4（A62–A64：临时 drop / Box 字段 / Box 解引用 → 允）；GL-04a 收尾仍待；GL-08 仅 G8-0/G8-3；allocator/Region/OOM 仍缺。
- **ABI/FFI、工程模型、调试（GL09-06/07/08）**：PARTIAL（未变）；DAP 3 tests failure 见 task-148（`241cd7dd` run `52107148295`；未 triage）。
- **编译器正确性（GL09-09）**：PARTIAL。B10 R16–R28/B11/B12/B13 的 GAP-25 批次（miscompile 21→29/29 级；矩阵 126 行；A65 FIXED）；**GAP-25 P0 仍 OPEN**；全 O 级/多目标/可复现仍缺。
- **规范/手册/契约（GL09-10）**：**GL-07 CLOSED（F1 限定）**；**GL-05/06 仍 0/2**（GL-06 仅 D0；GL-05 教程 v0.3.3/HTML 263,565/归档 28/28；clean VM/真机/“只读能写代码”仍待）。
- **P0 / 独立验证（GL09-11/12）**：GAP/PARTIAL。P0 不 waiver；外部人工审计未做（Gate-L 级）；AI L2/L3 独立评审（task-130/136/145 等）不替代外部审计。

## 3. GL-10（稳定性）— PARTIAL（clean VM/回滚证据增加；air-gap/deb 仍缺）

| 判据 | 状态 | 证据/缺口 |
|---|---|---|
| 语义/版本稳定（edition/弃用/迁移） | GAP | GL-11k/edition 未做 |
| ABI/布局稳定 | PARTIAL | C+4 冻结；PlatformSpec/GL-08 部分 |
| 编译器行为稳定 | PARTIAL | GAP-25 批 3–17、O 级 4 档运行值（B13 R1/R2/R4 等）、miscompile 29/29；GAP-25 OPEN |
| 发布/更新稳定 | **PARTIAL（+Fedora）** | **Ubuntu clean VM**：tar 安装/卸载/升级/回滚（task-120 50/0/1，B10-R2 1958cdb6）；**Fedora 43 clean VM**：tar+rpm 安装/卸载+D180 回滚 62/0/3（task-143；B13-R2 a000dd5f；含 rpm 原生通过）；**deb 仅构建未 clean-VM 安装**；**严格 air-gap 未做**；Windows clean VM ENV/USER；Fedora/Rocky/arm64 缺；GAP-35 OPEN |
| 损失定义 P0 | PARTIAL | 无新 P0；rollback 仅视频/VM（非断电/ENOSPC 注入）；IR-83 OPEN |
| 证据/签核 | PARTIAL | 无签核；外部审计待 |
| 长稳/soak（H3） | PARTIAL | 旧 overnight（12-24）；无多机/多日/当前树重跑 |

## 4. GL-11d（真机/性能/独立验证；GAP-31 OPEN）— PARTIAL / ENV_BLOCKED / BLOCKED

| 项 | 状态 | 证据/缺口 |
|---|---|---|
| x86_64 物理真机 + 物理 UEFI | **ENV_BLOCKED/USER** | 无物理机；QEMU BIOS `-kernel`/`--boot-image`；**EFI stub+QEMU-OVMF 未实现（task-122；本夜可行性：可行/分阶段；app 级 OVMF 已可启动）** |
| Cortex-M / SBC | **ENV_BLOCKED/USER** | 无板卡/串口/arm-none-eabi-gcc |
| SMP / 中断 / DMA / IOMMU | PARTIAL/ENV | 语言级 ISR/原子/Send-Sync/CriticalSection/Shared；GL-04c 仅设计；无 SMP 真机/QEMU SMP/DMA/IOMMU 证据 |
| 真实驱动/内核/Pure dogfood | **BLOCKED** | Gate-E→Gate-S 门序；不提前/不伪造 |
| 真实负载性能 | PARTIAL | real_bench C 基线/校验和；单机；多机/RSS ENV；GL-01 性能门未过 |
| 独立验证 | PARTIAL | AI L2/L3；**外部人工审计未做**（Gate-L 级）；物理证据不可审 |
| GL-11e 调试/测试/工具链 | PARTIAL | DAP 3 tests failure（task-148 待 triage）；full installer/clean VM 部分；CI Linux full 绿 |

## 5. GL-01 / CI / Linux / 安装（更新）

- **CI 实跑**：多轮 4/4 success（见 §1）；`241cd7dd` run `52107148295` failure 保留（DAP 3 tests；task-148）；B13 R2/R4 快照 in_progress；**不以此宣称 clean**（无全量门/round clean 判定权在 Lead）。
- **安装/升级/回滚**：Ubuntu clean VM（tar+rollback，task-120）；**Fedora clean VM（tar+rpm+rollback，task-143）**；deb 构建未 clean-VM 装；**Debian clean VM ENV/USER（镜像占位）**；**严格 air-gap GAP**（vvfat FAT16 限制；HTTP 宿主 staging + phase2 离线）；Windows clean VM/UAC ENV/USER；GAP-35 OPEN。
- **Linux full**：CI linux-full 绿（R32/R36/R40 等；多轮）；WSL 本地构建仍 ENV（toolchain 不完整）；非物理。
- **性能门**：PARTIAL（real_bench 单机；GL-01 性能门未过；多机 ENV）。
- **干净 VM 覆盖**：Ubuntu（50/0/1）+ Fedora 43（62/0/3）；Debian/Rocky 9/10（镜像真实但未跑）；Windows ENV/USER。

## 6. 最硬缺口（当前）

1. **P0 GAP-03/07/25 OPEN** + GL-04d/GL-08/GL-11 未完成（B13 活跃；A59–A65 verify task-149 待）；**GL-04c 仅设计**。
2. **真机/物理 UEFI、Cortex-M/SBC、SMP/DMA/IOMMU、真实驱动/Pure** → ENV/BLOCKED；**EFI stub kernel 启动未实现（task-122）**；物理 UEFI ENV/USER。
3. **deb-on-Debian clean VM**（镜像占位）；**严格 air-gap**（vvfat/本地介质）；**Rocky/Fedora 之外发行版/arm64**；**Windows clean VM ENV/USER**。
4. **外部人工审计未做**（Gate-L 级）；DAP 3 tests failure 待 triage（task-148）。
5. GL-05/06 仍 0/2（GL-07 已关）；GL-09/GL-10/GL-11d 未过；Gate-L NOT_PASSED；1.0 未完成。

## 7. 证据

- 本矩阵 + `verify-task-143-gl-09-10-11d-gap-matrix-2026-12-27.json`；基线 `verify-gate-l-other-key-blocks-t115-2026-12-27.*`。
- 新证据：`verify-task-143-fedora-clean-vm-2026-12-27.*`；`verify-efi-stub-qemu-ovmf-feasibility-2026-12-27.md`；`verify-task-120-linux-clean-vm-2026-12-27.*`。
- CI 快照：B10 R25–R28/B11 R1–R6/B12 R1/B13 R1 success；B13 R2/R4 in_progress（快照 22:04Z）；`241cd7dd` failure 待 task-148。
