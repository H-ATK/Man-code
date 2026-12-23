# 候选 C+1（release 标识 `6881e9a3`；源 `1f0e715c`）发布准备度审计（C+1 delta over C p18；**F-01/F-03/F-04/IR-22/F-02 保持 OPEN**；不写通过）

> 角色：并行 AI-2 `verify-release`（task-14）。Lead 指令：C+1 审计/readiness/EV 提交 **main**（不动 `candidate-c1`/E）；C 与 C+1 分开、不回填 C；F-01/F-03/F-04/IR-22/F-02 OPEN；不写通过；完成后暂停（用户 09:00：中午再开始）。
> **⚠️ 11:4x 后审更新（P8 `6d4ad299`；IR-26/IR-27；Lead F-04 Windows 实测）**：**C+1 非 release-ready**（clean Win11 full/Inno `lanc build hello` 缺 `uuid.lib`；28 个 `d.lib` 结尾 SDK lib 被 `dist/package.ps1` 误排；IR-26 P1）；**IR-27 P2**（CI/clean-PATH 未检出）；**IR-08/F-03 重开 OPEN**；**F-04 OPEN**；**F-01 保持 CLOSED_BY_REVIEW（元数据独立）**；**REL-02 EVIDENCE_PRESENT→DEFECT**（本文件 JSON `post_review_update`；checks 已更新）；**summary → EVIDENCE 3（REL-01/REL-06/GL11D-07）/DEFECT 1（REL-02）/PARTIAL 21/MISSING 1/ENV 4/BLOCKED 1**；C+1 E 保留缺陷候选不移动；C+2 计划=C+1+`package.ps1` 修复（无 B5/crates/CI；Lead 定）。详见 §5 与 `verify-f04-windows-uuid-lib-rootcause-review-2026-12-23.md`、`scripts/verify-clean-sdk-link-smoke.ps1`。**以下 §1–§4 为 09:2x C+1 收尾时快照**（历史；F-01/F-03/F-04 等状态以 §5 后审更新为准）。
> 证据：本文件 + `verify-release-readiness-2026-12-23-c1.json`（`scripts/verify-c1-readiness.ps1`；C p18 基线 + C+1 delta） + `verify-candidate-c1-evidence-regen-plan-2026-12-23-p13.json` + `verify-f03-candidate-c1-full-audit-2026-12-23.{md,json}` + `verify-sbom-license-audit-6881e9a3-2026-12-23.{md,json}` + `verify-candidate-c1-{integrity,ci,release}-2026-12-23.json`。C readiness p18 **原样保留**。

## 1. 身份

- **C+1**：候选/发布标识 **E=`6881e9a3`**；源/打包 commit **F=`1f0e715c`**；base **C=`b1d569b8`**；E=F+3（`candidate-c1-gate`、`evidence-counts`、`manifest`）；F=C+`dist/linux` 10（repair 481）；crates/Cargo/CI/check.ps1 全同 C；**B5-R1–R20 不入 C+1**；C 固定/归档不动。
- **发布/CI**：C+1 release **`51212950776`**（workflow_dispatch，candidate-c1，head E；**completed/success**；jobs linux-full + windows-full 全 success）；C+1 CI **`51203987608`**（candidate-c1 push；四 job 全 success；linux-full audit notice **passed=1636 failed=0 ignored=6 rows=144 failed_lines=0 skip_lines=0**；windows doctor 0/0）。
- **计数（C+1 实测）**：本地门 07:47:39–08:01:21（~822s）PASS：**1749 passed/0 failed/6 ignored**（tests 1753/ignored 6/cargo-passed 1747/gate_expected 1749/reruns 2；QEMU boot smoke PASS；未单列 QEMU 8/8）；`manifest@E` commit=**F**/tests=1749；`counts@E` commit=**F**/totals 1753/6/1747/1749/2；**资产**（E 构建）manifest/lanc/SBOM/provenance commit=**E**；**REL-06 按源 F/标识 E，待 independent task-21 复核**。

## 2. 31 checks 汇总（C+1；C p18 基线 + 9 项 delta）

- **EVIDENCE_PRESENT 4**：REL-01、REL-02、REL-06、GL11D-07。
- **PARTIAL 21**：GL09-01…11、GL10-S1…S5、GL11D-05、GL11D-06、GL11D-08、REL-03、REL-04。
- **MISSING 1**：REL-07；**ENV_BLOCKED 4**：GL11D-01/02/03、REL-05；**BLOCKED 1**：GL11D-04；**DEFECT 0**。
- **release_gate_ready=false；Gate-L NOT_PASSED；1.0 未完成；无发布；P0 不 waiver**。
- **Deltas（相对 C p18）**：REL-01 EVIDENCE_PRESENT（C+1 审计/SBOM）；REL-02 EVIDENCE_PRESENT（C+1 9 项/Strict/provenance/归档）；**REL-06 DEFECT→EVIDENCE_PRESENT**（源 F/标识 E；tree-equiv 待 independent）；**GL11D-06 DEFECT→PARTIAL**（drift=tree-equiv；待 independent/重生成）；**GL11D-07 PARTIAL→EVIDENCE_PRESENT**（C+1 CI linux-full 绿）；**REL-04 MISSING→PARTIAL**（C clean VM+离线+夹具；**C+1 clean VM 未跑**）；GL10-S4/GL11D-08 仍 PARTIAL；GL11D-01/02/03/REL-05 ENV_BLOCKED；GL11D-04 BLOCKED；REL-07 MISSING；GL09/GL10-S1/S2/S3/S5/GL11D-05/REL-03 等继承 C 基线（C+1 未改语言/测试/CI）。
- **C+1 EV p13**：**ok 9 / stale 4 / missing 1 / drift 4**；ok=H3-SOAK-1/2、H2-NIGHTLY（12-22 C 时代批在 C+1 树内；相对源 F/树）、LINUX-AUDIT（C+1 重跑 git_head=E）、COUNTS（源 F）、MANIFEST（源 F）、ARTIFACTS、SBOM-LICENSE、VERIFY-AUDIT；stale=CONFORMANCE、REALBENCH-DEBUG/RELEASE、ELF-REPRO（tree-equiv：crates/Cargo/dist-linux 同 C/F/E；**未在 C+1 重生成**；待 independent）；missing=EV-H3-OVERNIGHT（OPEN/time）；tree_equiv 6（含 COUNTS/MANIFEST）；drift 4（34ce4f98/f4b61818）。
- **C+1 审计**（全 9 项）：9 项 hash=provenance=sums；Strict OK/findings 0；audit-packages OK/findings 0（tar/deb SBOM+LICENSE；rpm WSL 23 PASS/0 FAIL：`rpm -qpl` 30 路径、`%{LICENSE}`=LicenseRef-MITNC-1.0、payload E+LLVM 23.1.7、doctor 0/0、SBOM 两路径一致/14 文件哈希全对）；Windows zip SBOM=MITNC（full 447/portable 5 files）；**Inno 内部未读**；C 冻结无 SBOM 限制保留/不回填。

## 3. F 状态 / 关闭建议（verify 不自行关闭；independent task-21 中午恢复）

- **F-01 OPEN**：C+1 真实包 SBOM/许可齐全（Windows+Linux tar/deb/rpm）→ 建议 independent task-21 + Lead/用户签核可关（附注：C 冻结无 SBOM 限制保留、Inno 内部未读、self-consistency）。
- **F-03 OPEN**：C+1 审计/CI/release/EV/readiness 已就绪；需 **F-04**（Windows 交互/UAC；C+1 clean VM；Fedora/RHEL；arm64；物理）+ independent/Lead + IR-22 接受 + EV tree-equiv 复核。
- **F-04 OPEN**：C clean VM 41 PASS/12 FAIL（环境 1+工具 11；0 产品缺陷；VM；离线 `-nic none`）+ C+1 GHA/release Linux 验收；Windows 交互/UAC（用户手动 LabConfig）、C+1 clean VM、Fedora/RHEL、arm64、物理待；**F-02 余项 OPEN**；**IR-22 OPEN**（Linux SBOM 已落位；Inno/rpm 限制如实）；**H3-overnight OPEN**；H2 单批（C 时代批）。
- **C vs C+1**：C p18/C 归档/C 证据原样保留；C+1 版本独立；**不回填 C**；post-C 实验 `51097922868` 仅引用。

## 5. 11:4x 后审更新（P8 6d4ad299；IR-26/IR-27；F-03/IR-08 重开；**C+1 非 release-ready**）

- **触发**：independent P8 `6d4ad299`（**IR-26 [P1]**：C/C+1 full/Inno 缺 `uuid.lib` + **28 个 `d.lib` 结尾 release lib** 被 `dist/package.ps1 -notmatch 'd\.lib$'` 误排；**IR-27 [P2]**：clean-PATH/CI 未检出；**IR-08/F-03 重开 OPEN**；F-04 OPEN；F-01 保持 closed 元数据独立；C+1 E 保留缺陷候选；C+2 计划=C+1+`package.ps1` 修复，无 B5/crates/CI）；Lead 11:3x F-04 Windows clean Win11 实测（full/Inno hello 失败；--version/doctor/new/--check/Inno 安装卸载零残留/离线/portable slim 3 errors 等通过）。
- **状态更新**：**C+1 非 release-ready**（缺陷候选；E=6881e9a3 不移动；C/C+1 归档保留）；**F-03 OPEN（重开；IR-08）**；**F-04 OPEN（Windows 未通过；Fedora clean VM 28/0 PASS（C 资产）已补；C+1 clean Linux VM 另测）**；**F-01 CLOSED_BY_REVIEW（元数据；不受打包缺陷影响）**；**IR-22 FIXED_AWAITING_REVIEW**；**IR-26/IR-27 OPEN**；**F-02 余项/H3/29 FI/P0 OPEN**；B5 不入 C+1；不写通过。
- **readiness 变化**（JSON `post_review_update`；checks 已更新）：
  - **REL-02 EVIDENCE_PRESENT → DEFECT**：C+1 Windows full/Inno clean-VM hello 失败（`uuid.lib` 缺失）；9 项 hash/provenance/Strict/audit 自洽仍成立但**发布验收不通过** → 非 release-ready。
  - REL-01 EVIDENCE_PRESENT（F-01 closed；元数据不受影响）；REL-06 EVIDENCE_PRESENT（P7 收口；F-03/IR-08 重开非元数据问题）；GL11D-07 EVIDENCE_PRESENT（Linux 不受影响）；GL11D-08 PARTIAL（F-04 Windows fail；C+1 clean VM 另测）；GL10-S4 PARTIAL（Windows 打包非自包含）。
  - **summary（更新后）**：**EVIDENCE_PRESENT 3（REL-01、REL-06、GL11D-07）/ DEFECT 1（REL-02）/ PARTIAL 21 / MISSING 1（REL-07）/ ENV_BLOCKED 4 / BLOCKED 1**；**release_gate_ready=false**；Gate-L NOT_PASSED；1.0 未完成；无发布。
- **复核/工具**：`verify-f04-windows-uuid-lib-rootcause-review-2026-12-23.md`（根因确认：SDK 10.0.26100.0 um 454 libs；28 个 `d.lib` 结尾；C+1/C full um=426、uuid=0；Inno 同 payload；CI Smoke 用 workspace lanc+系统 clang；release clean-PATH 未屏蔽 VS/SDK 发现 → IR-27 确认）；`scripts/verify-clean-sdk-link-smoke.ps1`（inventory 断言 + clean-SDK hello；C+1/C inventory=FAIL：`verify-f04-windows-uuid-lib-{c1,c}-inventory-2026-12-23.json`；C+2 应 PASS）；28 lib 名单见 review §5。
- **C+2/后续**：修复 `package.ps1`（保留 28 个合法 `d.lib` 结尾 SDK 库）→ 重打 full/Inno → clean Win11 复测（Lead/用户）→ 9 项/Strict/审计/verify/independent（Lead 定）；CI 增 inventory 断言 + clean-SDK link smoke（IR-27；本线只备脚本，不改 CI）；**C+1 E 不静默改**；C/C+1 归档保留；B5 不入 C+1；不写通过。

## 4. 边界 / 暂停

只读审计 + WSL/归档（`Man大文件` 不入库）；未改 C/归档/candidate-c1/E/CI/核心/dist/主线证据；无管理员/UAC/提权；WSL 非 clean OS；审计 self-consistency；Inno 内部未读；C+1 未冻结发布；不写通过。**用户 09:00 指示：本轮（C+1 收尾）完成后暂停，independent task-21/Fedora 等中午恢复；不启动新任务。**
