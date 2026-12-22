# 发布前检查表（GL-01 / GL-09 / GL-10 / GL-11d + P0 GAP + §18.8 收口 + 发布后验证；2026-12-22 草案）

> 角色：并行 AI-2 `verify-release`（task-3 二期）。**草案**，供 Lead/用户定稿与签核；**不是门通过声明，不是发布决定**。
> 口径：**Gate-L 未过；无任何已发布版本；1.0 未完成**。本表不新增 Gate、不改 D103 范围；1.0 门的唯一权威仍是 `设计文档/17` §3.6.2 九条；Gate-L 组成以 `规划清单/Man三环Gate清单.md` 为准；GAP 以 `设计文档/22` 为准；安装以 `docs/l7/acceptance-18.8.md` + `14` §7 为准。
> 快照：2026-12-22 二期（HEAD 以 `git rev-parse HEAD` 为准；证据/元数据引用 `docs/l9.5/verify-release-readiness-2026-12-22.json`、`verify-evidence-regen-plan-2026-12-22.json`、`verify-fault-injection-cases-2026-12-22.json`；**未跑** cargo/check/QEMU/VM/安装器/真机；环境类一律未验）。
> **Lead 2026-12-22 决策更新**（详见 Lead 文件 `docs/l9.5/env-audit-and-ci-decision-2026-12-22.md`，gate 后提交）：修复 AI 已放行（F-01 优先，门后开工）；GAP-25 Linux 全量 = GitHub Actions Linux full + 主线测试可移植性 spike（L-01 已定）；独立评审 AI `independent-review` 已派（L2/L3）；CI 增项已批准（R-06 最小接入先做，其余分阶段）；真机/clean VM/Fedora/RHEL/离线/arm64 仍 `ENV_BLOCKED`（不写通过）。本表状态以该决策后口径为准。
> 关联：矩阵/计划 `docs/l9.5/gl-09-10-11d-verify-plan-2026-12-22.md`（不重复其逐项矩阵）；clean-VM playbook `docs/l9.5/verify-clean-vm-playbook-2026-12-22.md`；故障注入 `docs/l9.5/release-fault-injection-2026-12-22.md`；独立评审 `docs/l9.5/release-independent-review-plan-2026-12-22.md`；CI 建议 `docs/l9.5/ci-gap-recommendations-2026-12-22.md`；证据重生成 `docs/l9.5/evidence-regeneration-plan-2026-12-22.md`；请求 `docs/l9.5/parallel-verify-requests-p2-2026-12-22.md`。

## 0. 用法、状态词与签核规则

- **三层检查**：① **17 §3.6.2 1.0 门 9 条**（§2，唯一权威）；② **Gate-L 组成**（§3：GL-01..11 + GL-05/06/07 + COMMON-01 + §18.8 收口 + 独立评审）；③ **发布前工程检查 + 发布后验证**（§5/§6）。
- **状态词**（本表审计口径，不等于门状态）：
  - `✅ 证据满足`：该条有可复核证据且**在候选 commit 上**满足（历史证据须标"历史"）；仍需签核；
  - `🟡 部分`：有部分证据/缺项明确；`❌ 未满足`；`⛔ 环境阻塞`（未跑）；`⏸ 待决策`（Lead/用户）；`⚠ 已知缺陷`。
- **签核字段**（每项均应填）：`Owner / 证据路径 / 当前状态 / 阻塞或依赖 / Lead 签核 / 用户签核 / 日期`。**本表当前全部未签核**（Lead/用户未签）。
- **红线**：P0（GAP-03/07/25）**不得 waiver**；P0 损失（数据损坏/静默错值/无法启动/无法回滚）**阻断发布、不得 waiver**；未跑的环境不得写通过；不得把 Gate-L 通过/语言核心通过写成"真机全验/1.0 完成/已发布/可用"；发布由用户决定；D48：1.0 不做签名（发布说明须如实写明）。
- **候选 commit 原则**：所有"证据满足"必须绑定**同一候选 commit C**（报告 `commit`/`git_head` == C；C 后不得改代码/测试/证据脚本）；旧证据（`4dd21e9`/`30c05ef6`/`cde047e` 等）仅作历史参考，不算候选"证据满足"。

## 1. 总流程（发布决定前）

```text
[1] Gate-L 组成收口（GL-09/10/11d、GL-04a..f、GL-08、GL-11a..k、GL-05/06/07、COMMON-01）
      + P0 GAP-03/07/25 关闭 + 无 P0 损失 + 独立评审（审计级）
[2] 候选冻结 C（Lead/主线；代码/测试/证据脚本不再变）→ §2 九条逐条证据
[3] 证据重生成（evidence-regeneration-plan；报告 commit==C）→ 本线 verify-release-readiness 复跑（drift=0）
[4] F-01..F-07 发布/安装缺口修复（SBOM/许可、候选资产、provenance、升级/回滚/离线 smoke、release notes）
[5] 环境类验收（clean VM / Fedora / clean Linux / 离线 / 升级回滚 / 真机或如实列后续环）
[6] §5 发布前工程检查 + 本表逐项签核（Lead + 用户）
[7] 用户决定发布（1.0 未完成/Gate-L 未过前不得发布；dev-latest 非正式发布）
[8] §6 发布后验证（校验/安装/doctor/hello/LSP/卸载/回滚/观察期）
```

> **关键判断**：若在 Gate-L 未过（尤其 P0 GAP-03/07/25 未关、或 GL-11d 真机/后置项未完成）时，Lead/用户**不得**把 Gate-L 标为通过；如用户决定先收语言核心，必须在状态/发布说明如实写"Gate-L 未过 + 未完成项/后续环依赖"，1.0 仍未完成、不得发布。

## 2. 17 §3.6.2 1.0 门九条（唯一权威）

| # | 条件（17 §3.6.2 原文摘要） | 当前状态（2026-12-22 二期快照） | 证据 / Owner | 阻塞/依赖 | 签核 |
|---:|---|---|---|---|---|
| 1 | 性能门：真实负载（D73/GAP-13；微基准/改基准/waiver 不算证据）+ D70 后复采 | `🟡 部分`：`real-bench-report*.json` 有 6 真实负载（debug/release、真中位、RSS、校验和一致；报告生成于 `30c05ef6`，**早于当前树**）；22 对微基准为 2026-12-12 历史、按 D73 不能单独作 1.0 门 | `real-bench-report*.json`；Owner 主线 + Lead；证据重生成 `EV-REALBENCH-*` | 候选 commit 重采（M-01/EV 计划）；是否需更大负载/多机由 Lead 定（E-10） | 未签 |
| 2 | 体积 ≤110%；编译 ≤2× rustc（22 对） | `✅ 历史（2026-12-12）`：Man/Rust 体积中位 0.901×、编译中位 0.75×；**候选 commit 未重测** | `docs/l7/build-metrics-2026-12-12.md`、`build-time-rustc-2026-12-12.md`、`scripts/compile-bench.ps1`；Owner 主线 | 候选重测（可并入 EV 窗口）；无环境阻塞 | 未签 |
| 3 | 安装验收：Win/Linux 安装/doctor/run/lsp/卸载/升级 | `🟡 部分 + ⛔ 环境阻塞`：runner 上 full deb/rpm/Inno/tar 有历史实测；**干净 Windows VM、Fedora/RHEL 实机、干净 Linux VM、离线、升级-降级-回滚未验**；SBOM/许可 MIT 缺陷（F-01）；`dist/out` 不一致（F-03） | `docs/l7/acceptance-18.8.md`、`verify-clean-vm-playbook-2026-12-22.md`、`release-fault-injection-2026-12-22.md`；Owner 修复/发布线 + Lead；环境 E-01..E-03/E-06/E-13 | F-01..F-04；环境 E-01..E-03/E-06；破坏性窗口 L-10 | 未签 |
| 4 | 无 P0；P1 清零或 waiver；硬规则 3 矩阵过 | `❌ 未满足`：P0-* 队列已清零、硬规则 3 已过；但 **GAP P0 = GAP-03/07/25 全部未关闭**（`PARTIAL`）；P1 多项未清/未 waiver（GAP-31/29/30/28/24/10/20 等） | `设计文档/22`、`verify-release-readiness-2026-12-22.json`（`gate.open_p0`）；Owner 主线 + Lead | P0 不得 waiver；见 §4 | 未签 |
| 5 | 安全负例全绿；暴力测试按 D66（H0–H4；D103 含 H4） | `🟡 部分`：安全负例/回归/探针/差分/H1/H2/H3 已有；H2 仅单批 30 例、H3 仅短 soak、H4 未做；**候选 commit 未重跑** | `conformance-report.json`（旧 commit）、`h2-nightly-2026-12-20.json`、`h3-soak-report*.json`；Owner 主线 | 候选重采（EV-CONFORMANCE/H2/H3）；夜间窗口（M-05/E-14）；H4 属 1.0（D103）需排期 | 未签 |
| 6 | Tier 1：x86_64 完整（Win+Linux）；aarch64/riscv64 至少 QEMU/交叉 smoke | `🟡 部分 + ⛔`：Windows x86_64 全量 oracle 有；**Linux 宿主原生全量未执行**；arm64/riscv64 QEMU/交叉 smoke 有（仿真）；Windows arm64 无 | `linux-host-audit.json`、`.github/workflows/ci.yml`；Owner 主线 + Lead | **L-01 已决策**：GitHub Actions Linux full + 主线测试可移植性 spike（M-03/M-08；E-04 不再需要）；Windows arm64/§18.4b（L-11） | 未签 |
| 7 | 文档/诊断/关键字/语法/CLI 一致 | `🟡 部分`：诊断码/关键字/CLI 有契约与测试；手册/教程/契约由 AI-1 首期交付（`a8de69bb`；Lead 验收 `711d8f2a`）；**manifest grammar/groups 字段与报告不一致**；`--help`/文档仍需候选核对 | `docs/manual/`、`gl-07-contract-diff-*`、`status/manifest.json`；Owner AI-1/Lead + 主线 | M-02 刷新 manifest；GL-05/06/07 二期；文档对当前行为的一致性复核 | 未签 |
| 8 | §17.10 契约全过（verifier CFG / 复合赋值 / 指针 place / RSP-clobber / panic handler / 引导入口） | `🟡 部分`：历史通过；候选 commit 需随 conformance/测试重跑确认 | `crates/lanc/tests/*`、`conformance-report.json`；Owner 主线 | 候选重采（EV-CONFORMANCE） | 未签 |
| 9 | 迁移/edition 说明已写（1.0 = edition 1） | `🟡 部分`：`mans.toml` 校验 edition=1；`docs/l7/edition-1.md` 为 2026-12-11 草案；无 edition 2 迁移工具（1.0 前不要求） | `docs/l7/edition-1.md`、`crates/lanc/src/pkg.rs`；Owner Lead + 主线 | 候选前定稿 edition 政策（GL-10 S-1 仍部分） | 未签 |

**结论（当前）**：九条中 **第 4 条未满足；其余部分满足/环境阻塞** → **1.0 门未过**；按 17 §3.6.2「9 条全过才冻」，**不得宣布 1.0 或冻结/发布**。

## 3. Gate-L 组成（三环清单；不重复首期矩阵，仅给发布签核状态）

| 组成 | 当前状态 | 关键证据 / 首期检查 ID | Owner | 发布前必须 |
|---|---|---|---|---|
| **GL-01 1.0 门** | ❌ 未过 | 见 §2 | 主线/Lead | 9 条全过 |
| **GL-02 L8 / GL-03 L9** | 🟡 部分（核心 v1 完成；Box/HashMap/std/async/TLS/threads 等未齐） | 三环 GL-02/03；GAP-30 `PARTIAL` | 主线 | GL-11c 收口 |
| **GL-04a..f** | 🟡 部分（a/c/d 部分；b/e/f 未完成） | 三环；首期 `GL09-01..08` | 主线 | 全部子项证据 |
| **GL-08 平台契约** | ⬜/🟡（host std/allocator/PlatformSpec 未实现） | `gl-08-platform-contract-plan.md`；`GL09-05` | 主线/Lead | 实现+证据（Gate-E 前置） |
| **GL-09 地基硬化** | 🟡 未过：首期审计 31 项中 0 `EVIDENCE_PRESENT`、17 `PARTIAL`、5 `DEFECT`、2 `MISSING`、6 `ENV_BLOCKED`、1 `BLOCKED` | `verify-release-readiness-2026-12-22.json`；矩阵 `GL09-01..11` | 主线 + Lead | G9-a..i 全部有证据；GAP-03/07/25 关；独立评审 |
| **GL-10 稳定性** | 🟡/⚠ 未过：S-1..S-5 均 `PARTIAL`；S-4 `DEFECT`（SBOM/许可、产物不一致、无回滚/离线）；S-5 缺当前发布检查表/故障注入 | 矩阵 `GL10-S1..S5`；`release-fault-injection-2026-12-22.md`；本表 | Lead + 修复/发布线 + 主线 | S-1..S-5 证据 + 签核 |
| **GL-11a..k** | 🟡 多项部分；**GL-11d = OPEN**（真机/性能/独立验证）；GL-11e/f 未完成；GL-11k 依赖 GL-10 | 三环 GL-11；首期 `GL11D-01..08` | 主线 + Lead | 见 §4/§5；**GL-11d 真机/post-Gate-E 不得写已验** |
| **GL-05/06/07** | 🟡 进行中：AI-1 首期（手册示例/不变量/契约脚本/COMMON-01）已提交 `a8de69bb`、Lead 验收 `711d8f2a`；二期（R-01 18 章对齐/GL-06 D0/GL-05 收尾）`e143a7c4`，Lead 评审 `7a4fc56e` | `docs/l9.5/gl-05-*`、`gl-06-*`、`gl-07-*`、`common-01-*`、`parallel-docs-*` | AI-1 `docs-delivery` + Lead | 手册/dogfood/契约生成完成并签核 |
| **COMMON-01** | 🟡 部分：AI-1 已交证据（许可/可信/自持/实际使用）；**许可证元数据缺陷 F-01**（SBOM/包仍 MIT）直接冲突 | `docs/l9.5/common-01-evidence-2026-12-22.md`；首期 `REL-01` | AI-1 + 修复/发布线 + Lead | 逐项签核（开源/不锁定/可自持/实际使用/诚实状态） |
| **§18.8 收口** | `🟡/⛔`：历史 15+1 条部分 PASS/PARTIAL/SKIP；干净 VM/Fedora/干净 Linux/离线/arm64/target 包未验 | `docs/l7/acceptance-18.8.md`；playbook | 修复/发布线 + Lead | 实跑回填或如实记录未验（见 §5） |
| **独立评审 / GAP-31** | `❌ 未满足`：仅 R1–R20 单评审员只读（非审计级）；R21–当前树无评审 | `release-independent-review-plan-2026-12-22.md`；首期 `GL09-11`/`GL11D-06` | Lead/用户 + 独立评审员 | 审计级独立评审 + 处置 |
| **文档/台账诚实性** | 🟡：`HANDOFF`/状态/台账需随候选刷新；`release-notes-1.0.md` 为历史草案（需更新，F-07） | 本表 §6；`HANDOFF.md`、`status/manifest.json` | Lead + 修复/发布线 | 发布说明/状态如实、无夸大 |

## 4. P0 GAP（不得 waiver）与 P0 损失（阻断发布、不得 waiver）

### 4.1 P0 GAP-03 / GAP-07 / GAP-25

| GAP | 当前 | 剩余（摘要；完整见 22 章与首期矩阵） | 证据/检查 | Owner | 关闭条件（发布前） |
|---|---|---|---|---|---|
| **GAP-03** 内存模型/并发/ISR（GL-04c） | `🟡 PARTIAL`；`GL09-02/03` | 线程/SpinLock/Mutex/Once/SMP/litmus/HB（OQ-U-08）；非 x86 ISR；闭包/循环/条件分支/多 owned 字段部分绑定/动态下标 move/`*r` 引用 T 等边界；真实内核/驱动借用回归 | 22 GAP-03；`isr_*`/`nll*`/`move_*` 等测试 | 主线 | 余项关闭 + 负例/回归 + 真机/SMP 证据（GL-11f） |
| **GAP-07** Cap/域隔离与撤销（GL-04d） | `🟡 PARTIAL`；`GL09-04` | 页表/CR3、syscall validate/EFAULT（硬件层）、TOCTOU、在途 DMA/IOMMU、MMIO 解映射、任务重启、跨包域、32 位低地址用户内存；GAP-23 地址空间契约 | 22 GAP-07/23；`cap_*`/`user_*` 测试 | 主线 + Pure 联动 | 余项关闭 + Pure Gate-S 硬前置证据 |
| **GAP-25** 编译器正确性（P0） | `🟡 PARTIAL`；`GL09-09` | **Linux 宿主原生全量**（L-01/M-03）；H2 全量/连续夜间；H3 过夜；parser 形式等价；真机；独立评审（审计级）；**候选 commit 证据重生成**；`-O`/跨目标/差分已覆盖部分 | 22 GAP-25；`conformance-report`（旧）；`evidence-regeneration-plan` | 主线 + Lead | 余项关闭或按 Lead/用户明确口径；**P0 不得 waiver**；候选证据漂移清零 |

**规则**：三项任一未关闭 → Gate-L 不得过、1.0 门第 4 条未满足；不得以"后续/1.x/可选"关闭（D103）；不得静默 waiver。

### 4.2 P0 损失（D81 / GL-10 S-5；数据损坏 / 静默错值 / 无法启动 / 无法回滚）

| 损失 | 现状/证据 | 当前覆盖 | 发布前要求 |
|---|---|---|---|
| **数据损坏** | 无安装级数据损坏注入/回滚数据保持证据（故障注入用例 `FI-B10/FI-D02/FI-E02`，**未执行**） | D61 有 `private.txt` 保留断言（Alpine）；clean VM/回滚未验 | 按故障注入草案执行并通过（或暴露即阻断）；用户工程/数据保留可复核 |
| **静默错值** | 安全负例/conformance/差分/探针存在但**生成于旧 commit**；安装级无静默错值注入 | 候选重生成未做（`FI-E01/FI-E02`） | 候选 commit conformance/差分/探针全绿；无 P0 错值；失败即阻断 |
| **无法启动** | runner 干净 PATH sanity 历史通过；clean VM/中断/缺件/回滚后启动未验（`FI-E03/FI-B04/FI-E04`） | 历史 runner 证据；故障注入未执行 | clean VM 安装/升级/回滚后均可启动；缺件给出可行动错误 |
| **无法回滚** | 无 rollback/downgrade 脚本与演练（`FI-B03/FI-D01/FI-E04`；`REL-04` MISSING） | 无 | 回滚路径定义 + 演练（成功/失败可识别、可启动、数据不损） |

**P0 损失出现即阻断发布、不得 waiver**；当前**故障注入用例 29 项全部 `NOT_EXECUTED`**（见 `verify-fault-injection-cases-2026-12-22.json`）→ 发布前必须执行或如实标未完成（未完成则发布门未过）。

## 5. 发布前工程检查（候选 commit / 产物 / 证据 / CI / 说明 / 回滚 / 发布后）

| ID | 检查项 | 当前状态 | Owner | 证据/依赖 | 阻塞 |
|---|---|---|---|---|---|
| R-01 | 候选 commit C 冻结（代码/测试/证据脚本不再变；记录 commit/tree） | ⏸ 未定 | Lead + 主线 | `EV-*` 计划 §sequence step 1 | 主线收口点/Lead 指定 |
| R-02 | 候选 C 上全量门/测试/证据（`check.cmd` 绿；evidence-counts 对齐） | ⏸ 未做（B4-R1 门 1747 通过为历史；候选未定） | 主线 | `evidence-counts.json`、门记录 | 候选冻结；门窗口 |
| R-03 | 证据重生成（conformance/real-bench/H3/H2/elf-repro/linux-audit）且报告 commit==C | ❌ 未做（全部过期；首期审计 drift 11 条 / EV 计划 drift 9 条；EV 计划 14 项中 stale 12 + missing 2） | 主线（+本线只读项） | `evidence-regeneration-plan` / `verify-evidence-regen-plan-2026-12-22.json` | 候选 + 门后窗口（E-14）；M-01 |
| R-04 | `status/manifest.json` 刷新（grammar/groups/elf/report/tests/round）并与报告一致 | ❌ 未做（grammar 64/26 vs 65/77；groups 211 vs 226） | 主线 | 首期 `REL-06`/M-02 | 候选证据就绪 |
| R-05 | SBOM/许可=MITNC-1.0、`make-rpm.py`/stage/夹具一致；旧 MIT 清理 | ❌ 未做（F-01；`REL-01` DEFECT；修复已放行、F-01 优先，门后开工） | 修复/发布线 | `license_sbom`（audit JSON） | F-01（已放行）；门后窗口 |
| R-06 | 候选资产重建（full/portable/deb/rpm/Inno/tar）与 `SHA256SUMS`/`SHA256SUMS-linux` 一致；`install-verify-artifacts -Strict` OK；禁用内容 0；体积预算 | ❌ 未做（本地 `dist/out` 不一致/过期） | 修复/发布线 | `verify-install-artifacts-*.json`；F-03/F-05/F-06 | 候选 + F-01；构建/上传窗口 |
| R-07 | clean Windows VM / Fedora-RHEL / 干净 Linux VM / 离线 / 升级-降级-回滚 实跑并回填 | ⛔ 未跑（E-01..E-03/E-06/E-13） | 修复/发布线 + Lead | `verify-clean-vm-playbook-2026-12-22.md`；F-04 | 环境；L-10 |
| R-08 | CI/release 候选 commit 实跑绿（CI run + release run；dev-latest 同 commit 资产 digest） | ⏸ 未核验（无 gh/token；历史记录至 2026-12-20） | Lead/主线 | E-11；`docs/l9.5/ci-runs-2026-12-16.md` | 候选；E-11 |
| R-09 | 独立评审（审计级；候选 C + 证据 + 边界）报告与发现处置 | ⏸ 未完成（独立评审 AI `independent-review` 已派，L2/L3，只读；候选证据包未冻结） | Lead/用户 + 评审员 | `release-independent-review-plan-2026-12-22.md`；L-02/E-14/E-15 | 候选 C + 证据包（M-01）；评审环境 |
| R-10 | 发布说明/公告如实（`release-notes-1.0.md` 更新）：Gate-L 状态、MITNC-1.0、D48 不做签名、Linux/clean VM/真机未验或已验、已知边界、哈希、回滚步骤；**不写"已发布/可用/真机全验/1.0 完成"** | ❌ 未做（历史草案 2026-12-12） | Lead + 修复/发布线（F-07） | 本表 §6；`docs/l7/release-notes-1.0.md` | F-07；候选证据 |
| R-11 | 回滚方案定义 + 演练（旧/新资产、数据保持、失败可识别、可启动） | ❌ 未做（无 rollback smoke） | 修复/发布线 | `release-fault-injection-2026-12-22.md`；F-02；L-10 | 脚本+环境 |
| R-12 | 制成品边界/体积/禁用内容/许可/哈希审计（§18.8 #13/#14/#15） | 🟡/⚠ 部分（历史 full 449 文件 bad=0；候选未审计；SBOM/许可旧） | 修复/发布线 + 本线复核 | `verify-install-artifacts`；F-01/F-03/F-05 | 候选资产 |
| R-13 | Linux 全量测试（GAP-25 P0 / §18.8）满足或按 Lead/用户明确口径记录 | ⏸ 待主线 spike/适配（**L-01 已决策**：GitHub Actions Linux full + 主线测试可移植性 spike） | Lead + 主线 | M-03/M-08；`linux-host-audit`；`ci-gap` §3 初步盘点 | 主线 spike → 适配 → GHA Linux full job；GAP-25 P0 不得 waiver |
| R-14 | 无未记录 waiver；P0 不得 waiver；P1 waiver 写明影响面+补救（如有） | ⏸ 待 Lead 汇总 | Lead | 22 章/三环 | 各项状态 |
| R-15 | COMMON-01 逐项签核（开源/不锁定/可自持/实际使用/诚实状态） | 🟡（AI-1 证据已交；许可元数据缺陷 F-01） | Lead + AI-1 + 修复 | `common-01-evidence-2026-12-22.md` | F-01；实际使用证据 |
| R-16 | **发布后验证**：从最终发布/dev-latest 资产在干净环境复验 `SHA256SUMS`/`doctor`/`hello`/LSP/卸载/升级/回滚；观察期无 P0 损失；文档/状态回填；可触发回滚 | ❌ 未做（发布后执行） | 修复/发布线 + Lead + 用户 | playbook §2..§6；F-05/F-06 | 发布决定后；环境 |

**发布后验证（建议顺序）**：① 记录发布 run id/commit/资产 digest（F-05 provenance）；② 干净环境按 playbook 复验；③ 观察期（建议至少 1 周/若干使用反馈；用户决定）记录 P0 损失/回归；④ 如触发回滚：按 R-11 方案执行并留证；⑤ 更新 `acceptance-18.8`/状态/发布说明；⑥ 仍不得把"dev-latest 滚动预发布"当正式 1.0 发布或"可用/已采用"。

## 6. 如实口径（防止把 Gate-L 通过写成真机全验）

| 允许写（有证据时） | 禁止写（除非证据满足且 Lead/用户签核） |
|---|---|
| "Gate-L 证据审计：GL-09/GL-10/… 各项证据见 …；P0 GAP 状态：…；Gate-L **未过**（或按实际）" | "Gate-L 已通过"（若 GL-09/10/11d/GL-04/08/11 等未全过） |
| "语言核心门（列明范围）已过；GL-11d 真机/驱动/Pure 项未完成，如实列为后续环依赖" | "1.0 完成/1.0 已发布/1.0 可用/已采用" |
| "干净 VM/Fedora 实跑结果：…（列环境/commit/run/命令）" 或 "未验（环境阻塞）" | "真机全验/全平台通过/安装验收通过"（未跑或环境项未验时） |
| "SBOM/许可=MITNC-1.0；SHA256SUMS 校验通过；无签名（D48）" | "已签名/供应链完备"（D48 1.0 不做签名） |
| "独立评审：R1–R20 单评审员只读（非审计级）；候选审计级评审未做/已做（列报告）" | "独立评审通过/审计级认证"（仅有 R1–R20 时） |
| "dev-latest 滚动预发布；非正式发布；无版本 tag" | "已发布版本/正式 Release" |
| "未执行环境：clean VM/Fedora/真机等未验" | "已验/默认通过/等价于…" |

**Gate-L 通过 ≠ 真机/后置环完成**：`GL-11d` 的 x86_64 真机+UEFI、Cortex-M/SBC、SMP/DMA/IOMMU、真实驱动/内核/Pure dogfood 属 Gate-L 组成，但 driver/Pure 按 D72 排在 Gate-E→Gate-S 后；在它们未完成前，Gate-L **不得标通过**。若用户/Lead 决定先收语言核心，须在状态/发布说明明确"Gate-L 未过 + 后续环依赖"，1.0 仍未完成、不发布。

## 7. 签核表（模板；当前全部未签）

| 范围 | 签核项 | Lead | 用户 | 日期 | 备注 |
|---|---|---|---|---|---|
| §2 九条 | 逐条 1..9 | ☐ | ☐ | | 证据路径/commit 填于各行 |
| §3 Gate-L 组成 | GL-01..11、GL-04a..f、GL-08、GL-05/06/07、COMMON-01、§18.8、独立评审 | ☐ | ☐ | | 未过项如实列 |
| §4 P0 | GAP-03/07/25 关闭；P0 损失 0 | ☐ | ☐ | | 不得 waiver |
| §5 R-01..R-16 | 候选/证据/产物/环境/评审/说明/回滚/发布后 | ☐ | ☐ | | 逐项 |
| 发布决定 | 是否发布/何时发布/范围 | ☐ | ☐ | | 用户决定；1.0 未完成/Gate-L 未过前不得发布 |

> 签核前请以候选 commit 重跑 `scripts/verify-release-readiness.ps1` 与 `scripts/verify-evidence-regen-plan.ps1`，确认 drift/缺陷状态与签核时一致。

## 8. 依赖与诚实边界

- **依赖**：候选冻结（Lead/主线）；证据重生成窗口（E-14/M-01）；F-01..F-07（修复/发布线；**已放行，F-01 优先**）；环境 E-01..E-03/E-06/E-13；独立评审（L-02 已派 `independent-review`；E-14/E-15）；Lead/用户决策（L-03/L-09/L-10/L-11；**L-01 已决策**、L-05 已批准、L-02 已派）。详见 `parallel-verify-requests-p2-2026-12-22.md`。
- **本表不是门通过/发布声明**；状态来自 2026-12-22 二期只读审计 + 既有证据；**未执行**任何环境类验收；环境未验项保持 `⛔/未验`。
- 数字/计数以证据文件与 `status/manifest.json` 为准；不手写当前测试/诊断数字；不确定处标"待核对"。
- 本表由 Lead 定稿/维护（F-07 发布说明、`docs/l7/**`、`HANDOFF`/状态非本线写范围）；本线可继续维护 `release-*` 草案与只读审计脚本。
