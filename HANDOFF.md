# Man 语言开发 · 交接文档（新窗口第一读）

> 2026-12-22 Lead 整理（17:31 去重，IR-14）：**只保留一份当前内容**；旧历史/重复副本/旧 Lead 留言已删（git 历史可查）。**规则看 `AGENTS.md`；决策看 `设计文档/19`；当前值看 `status/manifest.json`。**
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**，见根目录 `LICENSE`；source-available，非 OSI 开源/FSF 自由软件；排除 Anthropic。
> ⚠️ **维护约定**：更新 HANDOFF 只改当前内容，**禁止追加/复制旧副本**（IR-14 曾出现 8 份重复）；只保留一份；历史在 git。

## ▶ 用户恢复（2026-12-22 17:20）

> 用户“继续”：**暂停结束，恢复工作**；不再自动暂停；下次暂停由用户指示。
- **主线**：**B4-R4 完成**（`afd2f32f` + 状态提交；17:26 gate：Linux full v1 CI job 观察期 + A-02/A-03/A-04/A-06 测试适配；Windows 门 1749/0/6/146/912.6s）；**B4-R5 继续**（自动开始；不重做已绿轮）。**Linux full 首跑 run `51025163299` 失败在 Preflight（缺 qemu-system-riscv64/32；新版 Ubuntu/QEMU 拆包）→ 已修 apt 追加 `qemu-system-riscv` 并推送，新 run 待回填；未进测试阶段，未绿前不计 GAP-25/L-01/1.0**。
- **修复 AI**：**F-01 优先**（SBOM/许可 MIT→MITNC）；F-02/F-03、F-05..F-07 随后；门中只读、门后开工；只修不推新特性。**截至 17:31 仍未见修复提交，F-01 仍开放。**
- **并行/评审**：`task-7`（verify Linux/发布线）、`task-8`（docs D0/QEMU/HTML）、`task-9`（独立评审响应矩阵/复评）；按各自范围，不抢门。
- **Lead**：已恢复；NPU 设计已补（D104/25/GAP-32）；独立评审 L2 已出（`bf31096b`）。

## 1. 当前状态（2026-12-22 17:31）

- **Gate-L 未过；无已发布版本；1.0 未完成**（D103：1.0 = Gate-L + 全部设计清单项、无排除项；缺项不算；主线先/其他后；BOMB-01 既有清单不变）。
- **主线 B4**（`docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`）：
  - R1 `0f19c1d7`（lower body 临时/快速路径，tests 1747，门 914.2s）
  - R2 `a76930d7`+`008a7da8`（resolve 快路径；tests 1749；门 913.2s）
  - R3 `66f84b78`+`e7249d7e`+`45c11e59`（**R-06 最小 CI 接入**：`check.ps1` blocking Step docs contracts + manual examples；`ci.yml` Windows step；**M-02 manifest 刷新**；`crates/**` 零改动；tests 1749；门含新步骤 996.5s）；14:00 暂停指令下停止。
  - **R4 进行中**（17:26 gate 起；WIP：`crates/lanc/tests/checks.rs`、`cli.rs`、`.github/workflows/ci.yml` Linux full `continue-on-error` 观察期等；未提交/未跑/不计入；具体以主线台账为准）。**主线 WIP 勿动。**
- **独立评审 L2（`bf31096b`，task-6）**：**Gate-L NOT PASSED / 1.0 NOT COMPLETE / NOT READY TO RELEASE**；13 项发现（P0×3：GAP-03/07/25 未关、29/29 故障注入未执行；P1×6：证据过期、Linux full、真机/环境、F-01、F-03、L2 限制；P2×4：CI/Release 不可核验、18/BI/CI 收口、状态滞后、HTML 过期 IR-13）；**0 项关闭**；独立复核 verify/docs 声明均属实、无把计划写成完成。**task-9** 响应矩阵/复评进行中；**IR-14（HANDOFF 8 份重复）已由 Lead 去重（本文件）**。
- **修复（F）**：F-01（SBOM/许可 MIT→MITNC）最紧急；F-03 资产重建；F-02/F-05..F-07 发布线；**F-01 仍开放**（sbom/rpm/stage 仍 MIT）；修复未提交；需唤醒修复窗口或用户另派。
- **并行**：
  - docs `task-8`：D0 扩展 + QEMU 示例 + 教程/HTML；**IR-13 桌面 HTML 已在工作树重建、未提交**（独立重建一致）；gl-05 证据 17:26 重生成；待提交/复评。
  - verify `task-7`：Linux 可移植性 spike（76 lanc 文件分类、A-01..A-14、最小 Linux full v1、GHA 方案）、事实索引、P3 请求；未跑 Linux；M-08 支持主线。
  - **B4-R4 WIP**：A-02..A-06 测试适配 + Linux full CI job（观察期）；未提交/未跑，不计通过。
- **NPU**：D104/25/GAP-32（`06970eb3`）；语言不加 AI/NPU 关键字/张量；设备/驱动+运行时+C ABI/FFI；仅设计 v0.1，无实现/真实硬件/性能/认证；**不得宣称已支持 NPU**；OQ-NPU-01 目标待用户。
- **环境/CI**：Linux 全量 = GHA Linux full + 主线可移植性 spike（用户批准）；R-06 最小接入已落；CI 实跑待回填；本机无 WSL/Docker/Linux VM；QEMU 在 `C:\Program Files\qemu`；真机/干净 VM/Fedora/RHEL/离线/arm64 ENV_BLOCKED。
- **锁/工作树**：B4-R4 gate 持锁；docs/verify/reviewer 有各自 WIP；主分支 head 以 `git log` 为准。

## 2. 下一步

1. **主线**：完成 B4-R4（Linux full job + A-02..A-06 适配；门/提交/CI 回填）；之后按 GAP-25/GL-11/P0、M-01 证据重生成、R-06 实跑、M-08 继续。
2. **修复**：**F-01 优先**（MIT→MITNC，重生成 SBOM/元数据）；F-03/F-05/F-06/F-02/F-07；门中只读、门后开工；每项证据/提交。
3. **docs**：提交 D0/QEMU/HTML 结果（当前 WIP），补教程/证据；IR-13 复评。
4. **verify**：Linux full 首跑/适配支持；F-01 后审计/证据刷新；事实索引；F/M/L/E 更新。
5. **independent-review**：提交响应矩阵/复评计划（4 文件待门后提交）；候选 C 冻结后复评；**L2 先保持，L3 由用户定**。
6. **Lead**：HANDOFF 去重（完成）；22/manifest/release notes 刷新（M/L 项）；候选 C 冻结/复评编排；**P0 不 waiver**；L-09..L-11、R-09 签核待用户/Lead。
7. **用户待定**：L2/L3 定级；F-01 修复窗口/是否另派；真机/NPU 硬件；CI/环境；候选 C 时点。

## 3. 关键索引

- 规则：`AGENTS.md`｜Gate/阶段：`规划清单/Man三环Gate清单.md`｜待修：`规划清单/Man语言-待修清单.md`
- 决策/规范：`设计文档/19`、17、22、24、25（NPU）；历史：21、`docs/l6`、`docs/l7`、`docs/l9.5`
- 计划：`BOMB-01全栈首发清单`、`全栈炸弹首发与野蛮生长`、`Man-App应用版路线`、`Man语言暴力测试规划`
- 技术坑位：`KNOWN_PITFALLS.md`（技术参考；当前主线 WIP）
- 并行：`规划清单/Man并行AI分工与协作.md`；评审：`docs/l9.5/independent-review-*`；验证：`docs/l9.5/verify-*`、`release-*`、`linux-test-portability-*`；文档：`docs/l9.5/gl-05/06/07-*`、`docs/manual/**`
- 兼容：`compat/README.md`；编辑器/Pure/UI/驱动：各仓 AGENTS/README/设计文档

> 历史详情见 git 历史；旧逐轮日志/重复 Lead 留言/8 份重复副本已删；**不要追加旧副本**。

# Man 语言开发 · 交接文档（新窗口第一读）

> 2026-12-22 Lead 整理（17:31 去重，IR-14）：**只保留一份当前内容**；旧历史/重复副本/旧 Lead 留言已删（git 历史可查）。**规则看 `AGENTS.md`；决策看 `设计文档/19`；当前值看 `status/manifest.json`。**
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**，见根目录 `LICENSE`；source-available，非 OSI 开源/FSF 自由软件；排除 Anthropic。
> ⚠️ **维护约定**：更新 HANDOFF 只改当前内容，**禁止追加/复制旧副本**（IR-14 曾出现 8 份重复）；只保留一份；历史在 git。

## ▶ 用户恢复（2026-12-22 17:20）

> 用户“继续”：**暂停结束，恢复工作**；不再自动暂停；下次暂停由用户指示。
- **主线**：恢复 **B4-R4**（17:26 开 gate：Linux full CI job + A-02..A-06；WIP 未提交）；B4-R3 已收口；不重做已绿轮。
- **修复 AI**：**F-01 优先**（SBOM/许可 MIT→MITNC）；F-02/F-03、F-05..F-07 随后；门中只读、门后开工；只修不推新特性。**截至 17:31 仍未见修复提交，F-01 仍开放。**
- **并行/评审**：`task-7`（verify Linux/发布线）、`task-8`（docs D0/QEMU/HTML）、`task-9`（独立评审响应矩阵/复评）；按各自范围，不抢门。
- **Lead**：已恢复；NPU 设计已补（D104/25/GAP-32）；独立评审 L2 已出（`bf31096b`）。

## 1. 当前状态（2026-12-22 17:31）

- **Gate-L 未过；无已发布版本；1.0 未完成**（D103：1.0 = Gate-L + 全部设计清单项、无排除项；缺项不算；主线先/其他后；BOMB-01 既有清单不变）。
- **主线 B4**（`docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`）：
  - R1 `0f19c1d7`（lower body 临时/快速路径，tests 1747，门 914.2s）
  - R2 `a76930d7`+`008a7da8`（resolve 快路径；tests 1749；门 913.2s）
  - R3 `66f84b78`+`e7249d7e`+`45c11e59`（**R-06 最小 CI 接入**：`check.ps1` blocking Step docs contracts + manual examples；`ci.yml` Windows step；**M-02 manifest 刷新**；`crates/**` 零改动；tests 1749；门含新步骤 996.5s）；14:00 暂停指令下停止。
  - R4 `afd2f32f` + 状态提交（**Linux full v1**：`ci.yml` 新 `linux-full` job（ubuntu + LLVM 23.1.7 + QEMU/OVMF + preflight + `cargo test --workspace` + ignored QEMU/H1；**观察期 continue-on-error**）+ A-02/A-03/A-04/A-06 测试适配；Windows 1749；门 912.6s；首跑 preflight 缺 riscv qemu → 已修，新 run 待回填）
  - **R5 进行中**（Linux full 首跑后续/修复；或 GAP-25 parse/verify1/moves）
- **独立评审 L2（`bf31096b`，task-6）**：**Gate-L NOT PASSED / 1.0 NOT COMPLETE / NOT READY TO RELEASE**；13 项发现（P0×3：GAP-03/07/25 未关、29/29 故障注入未执行；P1×6：证据过期、Linux full、真机/环境、F-01、F-03、L2 限制；P2×4：CI/Release 不可核验、18/BI/CI 收口、状态滞后、HTML 过期 IR-13）；**0 项关闭**；独立复核 verify/docs 声明均属实、无把计划写成完成。**task-9** 响应矩阵/复评进行中；**IR-14（HANDOFF 8 份重复）已由 Lead 去重（本文件）**。
- **修复（F）**：F-01（SBOM/许可 MIT→MITNC）最紧急；F-03 资产重建；F-02/F-05..F-07 发布线；**F-01 仍开放**（sbom/rpm/stage 仍 MIT）；修复未提交；需唤醒修复窗口或用户另派。
- **并行**：
  - docs `task-8`：D0 扩展 + QEMU 示例 + 教程/HTML；**IR-13 桌面 HTML 已在工作树重建、未提交**（独立重建一致）；gl-05 证据 17:26 重生成；待提交/复评。
  - verify `task-7`：Linux 可移植性 spike（76 lanc 文件分类、A-01..A-14、最小 Linux full v1、GHA 方案）、事实索引、P3 请求；未跑 Linux；M-08 支持主线。
  - **B4-R4 WIP**：A-02..A-06 测试适配 + Linux full CI job（观察期）；未提交/未跑，不计通过。
- **NPU**：D104/25/GAP-32（`06970eb3`）；语言不加 AI/NPU 关键字/张量；设备/驱动+运行时+C ABI/FFI；仅设计 v0.1，无实现/真实硬件/性能/认证；**不得宣称已支持 NPU**；OQ-NPU-01 目标待用户。
- **环境/CI**：Linux 全量 = GHA Linux full + 主线可移植性 spike（用户批准）；R-06 最小接入已落；CI 实跑待回填；本机无 WSL/Docker/Linux VM；QEMU 在 `C:\Program Files\qemu`；真机/干净 VM/Fedora/RHEL/离线/arm64 ENV_BLOCKED。
- **锁/工作树**：B4-R4 gate 持锁；docs/verify/reviewer 有各自 WIP；主分支 head 以 `git log` 为准。

## 2. 下一步

1. **主线**：完成 B4-R4（Linux full job + A-02..A-06 适配；门/提交/CI 回填）；之后按 GAP-25/GL-11/P0、M-01 证据重生成、R-06 实跑、M-08 继续。
2. **修复**：**F-01 优先**（MIT→MITNC，重生成 SBOM/元数据）；F-03/F-05/F-06/F-02/F-07；门中只读、门后开工；每项证据/提交。
3. **docs**：提交 D0/QEMU/HTML 结果（当前 WIP），补教程/证据；IR-13 复评。
4. **verify**：Linux full 首跑/适配支持；F-01 后审计/证据刷新；事实索引；F/M/L/E 更新。
5. **independent-review**：提交响应矩阵/复评计划（4 文件待门后提交）；候选 C 冻结后复评；**L2 先保持，L3 由用户定**。
6. **Lead**：HANDOFF 去重（完成）；22/manifest/release notes 刷新（M/L 项）；候选 C 冻结/复评编排；**P0 不 waiver**；L-09..L-11、R-09 签核待用户/Lead。
7. **用户待定**：L2/L3 定级；F-01 修复窗口/是否另派；真机/NPU 硬件；CI/环境；候选 C 时点。

## 3. 关键索引

- 规则：`AGENTS.md`｜Gate/阶段：`规划清单/Man三环Gate清单.md`｜待修：`规划清单/Man语言-待修清单.md`
- 决策/规范：`设计文档/19`、17、22、24、25（NPU）；历史：21、`docs/l6`、`docs/l7`、`docs/l9.5`
- 计划：`BOMB-01全栈首发清单`、`全栈炸弹首发与野蛮生长`、`Man-App应用版路线`、`Man语言暴力测试规划`
- 技术坑位：`KNOWN_PITFALLS.md`（技术参考；当前主线 WIP）
- 并行：`规划清单/Man并行AI分工与协作.md`；评审：`docs/l9.5/independent-review-*`；验证：`docs/l9.5/verify-*`、`release-*`、`linux-test-portability-*`；文档：`docs/l9.5/gl-05/06/07-*`、`docs/manual/**`
- 兼容：`compat/README.md`；编辑器/Pure/UI/驱动：各仓 AGENTS/README/设计文档

> 历史详情见 git 历史；旧逐轮日志/重复 Lead 留言/8 份重复副本已删；**不要追加旧副本**。

# Man 语言开发 · 交接文档（新窗口第一读）

> 2026-12-22 Lead 整理（17:31 去重，IR-14）：**只保留一份当前内容**；旧历史/重复副本/旧 Lead 留言已删（git 历史可查）。**规则看 `AGENTS.md`；决策看 `设计文档/19`；当前值看 `status/manifest.json`。**
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**，见根目录 `LICENSE`；source-available，非 OSI 开源/FSF 自由软件；排除 Anthropic。
> ⚠️ **维护约定**：更新 HANDOFF 只改当前内容，**禁止追加/复制旧副本**（IR-14 曾出现 8 份重复）；只保留一份；历史在 git。

## ▶ 用户恢复（2026-12-22 17:20）

> 用户“继续”：**暂停结束，恢复工作**；不再自动暂停；下次暂停由用户指示。
- **主线**：恢复 **B4-R4**（17:26 开 gate：Linux full CI job + A-02..A-06；WIP 未提交）；B4-R3 已收口；不重做已绿轮。
- **修复 AI**：**F-01 优先**（SBOM/许可 MIT→MITNC）；F-02/F-03、F-05..F-07 随后；门中只读、门后开工；只修不推新特性。**截至 17:31 仍未见修复提交，F-01 仍开放。**
- **并行/评审**：`task-7`（verify Linux/发布线）、`task-8`（docs D0/QEMU/HTML）、`task-9`（独立评审响应矩阵/复评）；按各自范围，不抢门。
- **Lead**：已恢复；NPU 设计已补（D104/25/GAP-32）；独立评审 L2 已出（`bf31096b`）。

## 1. 当前状态（2026-12-22 17:31）

- **Gate-L 未过；无已发布版本；1.0 未完成**（D103：1.0 = Gate-L + 全部设计清单项、无排除项；缺项不算；主线先/其他后；BOMB-01 既有清单不变）。
- **主线 B4**（`docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`）：
  - R1 `0f19c1d7`（lower body 临时/快速路径，tests 1747，门 914.2s）
  - R2 `a76930d7`+`008a7da8`（resolve 快路径；tests 1749；门 913.2s）
  - R3 `66f84b78`+`e7249d7e`+`45c11e59`（**R-06 最小 CI 接入**：`check.ps1` blocking Step docs contracts + manual examples；`ci.yml` Windows step；**M-02 manifest 刷新**；`crates/**` 零改动；tests 1749；门含新步骤 996.5s）；14:00 暂停指令下停止。
  - **R4 进行中**（17:26 gate 起；WIP：`crates/lanc/tests/checks.rs`、`cli.rs`、`.github/workflows/ci.yml` Linux full `continue-on-error` 观察期等；未提交/未跑/不计入；具体以主线台账为准）。**主线 WIP 勿动。**
- **独立评审 L2（`bf31096b`，task-6）**：**Gate-L NOT PASSED / 1.0 NOT COMPLETE / NOT READY TO RELEASE**；13 项发现（P0×3：GAP-03/07/25 未关、29/29 故障注入未执行；P1×6：证据过期、Linux full、真机/环境、F-01、F-03、L2 限制；P2×4：CI/Release 不可核验、18/BI/CI 收口、状态滞后、HTML 过期 IR-13）；**0 项关闭**；独立复核 verify/docs 声明均属实、无把计划写成完成。**task-9** 响应矩阵/复评进行中；**IR-14（HANDOFF 8 份重复）已由 Lead 去重（本文件）**。
- **修复（F）**：F-01（SBOM/许可 MIT→MITNC）最紧急；F-03 资产重建；F-02/F-05..F-07 发布线；**F-01 仍开放**（sbom/rpm/stage 仍 MIT）；修复未提交；需唤醒修复窗口或用户另派。
- **并行**：
  - docs `task-8`：D0 扩展 + QEMU 示例 + 教程/HTML；**IR-13 桌面 HTML 已在工作树重建、未提交**（独立重建一致）；gl-05 证据 17:26 重生成；待提交/复评。
  - verify `task-7`：Linux 可移植性 spike（76 lanc 文件分类、A-01..A-14、最小 Linux full v1、GHA 方案）、事实索引、P3 请求；未跑 Linux；M-08 支持主线。
  - **B4-R4 WIP**：A-02..A-06 测试适配 + Linux full CI job（观察期）；未提交/未跑，不计通过。
- **NPU**：D104/25/GAP-32（`06970eb3`）；语言不加 AI/NPU 关键字/张量；设备/驱动+运行时+C ABI/FFI；仅设计 v0.1，无实现/真实硬件/性能/认证；**不得宣称已支持 NPU**；OQ-NPU-01 目标待用户。
- **环境/CI**：Linux 全量 = GHA Linux full + 主线可移植性 spike（用户批准）；R-06 最小接入已落（R3）；**R4 已加 `linux-full` job（观察期 continue-on-error；首跑 preflight 缺 riscv qemu → 已修；新 run 待回填）**；CI 实跑回填进行中；本机无 WSL/Docker/Linux VM；QEMU 在 `C:\Program Files\qemu`；真机/clean VM/Fedora/离线/arm64 仍 ENV_BLOCKED。
- **锁/工作树**：B4-R4 gate 持锁；docs/verify/reviewer 有各自 WIP；主分支 head 以 `git log` 为准。

## 2. 下一步

1. **主线**：完成 B4-R4（Linux full job + A-02..A-06 适配；门/提交/CI 回填）；之后按 GAP-25/GL-11/P0、M-01 证据重生成、R-06 实跑、M-08 继续。
2. **修复**：**F-01 优先**（MIT→MITNC，重生成 SBOM/元数据）；F-03/F-05/F-06/F-02/F-07；门中只读、门后开工；每项证据/提交。
3. **docs**：提交 D0/QEMU/HTML 结果（当前 WIP），补教程/证据；IR-13 复评。
4. **verify**：Linux full 首跑/适配支持；F-01 后审计/证据刷新；事实索引；F/M/L/E 更新。
5. **independent-review**：提交响应矩阵/复评计划（4 文件待门后提交）；候选 C 冻结后复评；**L2 先保持，L3 由用户定**。
6. **Lead**：HANDOFF 去重（完成）；22/manifest/release notes 刷新（M/L 项）；候选 C 冻结/复评编排；**P0 不 waiver**；L-09..L-11、R-09 签核待用户/Lead。
7. **用户待定**：L2/L3 定级；F-01 修复窗口/是否另派；真机/NPU 硬件；CI/环境；候选 C 时点。

## 3. 关键索引

- 规则：`AGENTS.md`｜Gate/阶段：`规划清单/Man三环Gate清单.md`｜待修：`规划清单/Man语言-待修清单.md`
- 决策/规范：`设计文档/19`、17、22、24、25（NPU）；历史：21、`docs/l6`、`docs/l7`、`docs/l9.5`
- 计划：`BOMB-01全栈首发清单`、`全栈炸弹首发与野蛮生长`、`Man-App应用版路线`、`Man语言暴力测试规划`
- 技术坑位：`KNOWN_PITFALLS.md`（技术参考；当前主线 WIP）
- 并行：`规划清单/Man并行AI分工与协作.md`；评审：`docs/l9.5/independent-review-*`；验证：`docs/l9.5/verify-*`、`release-*`、`linux-test-portability-*`；文档：`docs/l9.5/gl-05/06/07-*`、`docs/manual/**`
- 兼容：`compat/README.md`；编辑器/Pure/UI/驱动：各仓 AGENTS/README/设计文档

> 历史详情见 git 历史；旧逐轮日志/重复 Lead 留言/8 份重复副本已删；**不要追加旧副本**。

# Man 语言开发 · 交接文档（新窗口第一读）

> 2026-12-22 Lead 整理（17:31 去重，IR-14）：**只保留一份当前内容**；旧历史/重复副本/旧 Lead 留言已删（git 历史可查）。**规则看 `AGENTS.md`；决策看 `设计文档/19`；当前值看 `status/manifest.json`。**
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**，见根目录 `LICENSE`；source-available，非 OSI 开源/FSF 自由软件；排除 Anthropic。
> ⚠️ **维护约定**：更新 HANDOFF 只改当前内容，**禁止追加/复制旧副本**（IR-14 曾出现 8 份重复）；只保留一份；历史在 git。

## ▶ 用户恢复（2026-12-22 17:20）

> 用户“继续”：**暂停结束，恢复工作**；不再自动暂停；下次暂停由用户指示。
- **主线**：恢复 **B4-R4**（17:26 开 gate：Linux full CI job + A-02..A-06；WIP 未提交）；B4-R3 已收口；不重做已绿轮。
- **修复 AI**：**F-01 优先**（SBOM/许可 MIT→MITNC）；F-02/F-03、F-05..F-07 随后；门中只读、门后开工；只修不推新特性。**截至 17:31 仍未见修复提交，F-01 仍开放。**
- **并行/评审**：`task-7`（verify Linux/发布线）、`task-8`（docs D0/QEMU/HTML）、`task-9`（独立评审响应矩阵/复评）；按各自范围，不抢门。
- **Lead**：已恢复；NPU 设计已补（D104/25/GAP-32）；独立评审 L2 已出（`bf31096b`）。

## 1. 当前状态（2026-12-22 17:31）

- **Gate-L 未过；无已发布版本；1.0 未完成**（D103：1.0 = Gate-L + 全部设计清单项、无排除项；缺项不算；主线先/其他后；BOMB-01 既有清单不变）。
- **主线 B4**（`docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`）：
  - R1 `0f19c1d7`（lower body 临时/快速路径，tests 1747，门 914.2s）
  - R2 `a76930d7`+`008a7da8`（resolve 快路径；tests 1749；门 913.2s）
  - R3 `66f84b78`+`e7249d7e`+`45c11e59`（**R-06 最小 CI 接入**：`check.ps1` blocking Step docs contracts + manual examples；`ci.yml` Windows step；**M-02 manifest 刷新**；`crates/**` 零改动；tests 1749；门含新步骤 996.5s）；14:00 暂停指令下停止。
  - **R4 进行中**（17:26 gate 起；WIP：`crates/lanc/tests/checks.rs`、`cli.rs`、`.github/workflows/ci.yml` Linux full `continue-on-error` 观察期等；未提交/未跑/不计入；具体以主线台账为准）。**主线 WIP 勿动。**
- **独立评审 L2（`bf31096b`，task-6）**：**Gate-L NOT PASSED / 1.0 NOT COMPLETE / NOT READY TO RELEASE**；13 项发现（P0×3：GAP-03/07/25 未关、29/29 故障注入未执行；P1×6：证据过期、Linux full、真机/环境、F-01、F-03、L2 限制；P2×4：CI/Release 不可核验、18/BI/CI 收口、状态滞后、HTML 过期 IR-13）；**0 项关闭**；独立复核 verify/docs 声明均属实、无把计划写成完成。**task-9** 响应矩阵/复评进行中；**IR-14（HANDOFF 8 份重复）已由 Lead 去重（本文件）**。
- **修复（F）**：F-01（SBOM/许可 MIT→MITNC）最紧急；F-03 资产重建；F-02/F-05..F-07 发布线；**F-01 仍开放**（sbom/rpm/stage 仍 MIT）；修复未提交；需唤醒修复窗口或用户另派。
- **并行**：
  - docs `task-8`：D0 扩展 + QEMU 示例 + 教程/HTML；**IR-13 桌面 HTML 已在工作树重建、未提交**（独立重建一致）；gl-05 证据 17:26 重生成；待提交/复评。
  - verify `task-7`：Linux 可移植性 spike（76 lanc 文件分类、A-01..A-14、最小 Linux full v1、GHA 方案）、事实索引、P3 请求；未跑 Linux；M-08 支持主线。
  - **B4-R4 WIP**：A-02..A-06 测试适配 + Linux full CI job（观察期）；未提交/未跑，不计通过。
- **NPU**：D104/25/GAP-32（`06970eb3`）；语言不加 AI/NPU 关键字/张量；设备/驱动+运行时+C ABI/FFI；仅设计 v0.1，无实现/真实硬件/性能/认证；**不得宣称已支持 NPU**；OQ-NPU-01 目标待用户。
- **环境/CI**：Linux 全量 = GHA Linux full + 主线可移植性 spike（用户批准）；R-06 最小接入已落；CI 实跑待回填；本机无 WSL/Docker/Linux VM；QEMU 在 `C:\Program Files\qemu`；真机/干净 VM/Fedora/RHEL/离线/arm64 ENV_BLOCKED。
- **锁/工作树**：B4-R4 已收口（锁已释放）；docs/verify/reviewer 有各自 WIP；主分支 head 以 `git log` 为准；主线 `status/manifest.json` tests=1749、round=B4-R5/40。

## 2. 下一步

1. **主线**：完成 B4-R4（Linux full job + A-02..A-06 适配；门/提交/CI 回填）；之后按 GAP-25/GL-11/P0、M-01 证据重生成、R-06 实跑、M-08 继续。
2. **修复**：**F-01 优先**（MIT→MITNC，重生成 SBOM/元数据）；F-03/F-05/F-06/F-02/F-07；门中只读、门后开工；每项证据/提交。
3. **docs**：提交 D0/QEMU/HTML 结果（当前 WIP），补教程/证据；IR-13 复评。
4. **verify**：Linux full 首跑/适配支持；F-01 后审计/证据刷新；事实索引；F/M/L/E 更新。
5. **independent-review**：提交响应矩阵/复评计划（4 文件待门后提交）；候选 C 冻结后复评；**L2 先保持，L3 由用户定**。
6. **Lead**：HANDOFF 去重（完成）；22/manifest/release notes 刷新（M/L 项）；候选 C 冻结/复评编排；**P0 不 waiver**；L-09..L-11、R-09 签核待用户/Lead。
7. **用户待定**：L2/L3 定级；F-01 修复窗口/是否另派；真机/NPU 硬件；CI/环境；候选 C 时点。

## 3. 关键索引

- 规则：`AGENTS.md`｜Gate/阶段：`规划清单/Man三环Gate清单.md`｜待修：`规划清单/Man语言-待修清单.md`
- 决策/规范：`设计文档/19`、17、22、24、25（NPU）；历史：21、`docs/l6`、`docs/l7`、`docs/l9.5`
- 计划：`BOMB-01全栈首发清单`、`全栈炸弹首发与野蛮生长`、`Man-App应用版路线`、`Man语言暴力测试规划`
- 技术坑位：`KNOWN_PITFALLS.md`（技术参考；当前主线 WIP）
- 并行：`规划清单/Man并行AI分工与协作.md`；评审：`docs/l9.5/independent-review-*`；验证：`docs/l9.5/verify-*`、`release-*`、`linux-test-portability-*`；文档：`docs/l9.5/gl-05/06/07-*`、`docs/manual/**`
- 兼容：`compat/README.md`；编辑器/Pure/UI/驱动：各仓 AGENTS/README/设计文档

> 历史详情见 git 历史；旧逐轮日志/重复 Lead 留言/8 份重复副本已删；**不要追加旧副本**。

# Man 语言开发 · 交接文档（新窗口第一读）

> 2026-12-22 Lead 整理（17:31 去重，IR-14）：**只保留一份当前内容**；旧历史/重复副本/旧 Lead 留言已删（git 历史可查）。**规则看 `AGENTS.md`；决策看 `设计文档/19`；当前值看 `status/manifest.json`。**
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**，见根目录 `LICENSE`；source-available，非 OSI 开源/FSF 自由软件；排除 Anthropic。
> ⚠️ **维护约定**：更新 HANDOFF 只改当前内容，**禁止追加/复制旧副本**（IR-14 曾出现 8 份重复）；只保留一份；历史在 git。

## ▶ 用户恢复（2026-12-22 17:20）

> 用户“继续”：**暂停结束，恢复工作**；不再自动暂停；下次暂停由用户指示。
- **主线**：恢复 **B4-R4**（17:26 开 gate：Linux full CI job + A-02..A-06；WIP 未提交）；B4-R3 已收口；不重做已绿轮。
- **修复 AI**：**F-01 优先**（SBOM/许可 MIT→MITNC）；F-02/F-03、F-05..F-07 随后；门中只读、门后开工；只修不推新特性。**截至 17:31 仍未见修复提交，F-01 仍开放。**
- **并行/评审**：`task-7`（verify Linux/发布线）、`task-8`（docs D0/QEMU/HTML）、`task-9`（独立评审响应矩阵/复评）；按各自范围，不抢门。
- **Lead**：已恢复；NPU 设计已补（D104/25/GAP-32）；独立评审 L2 已出（`bf31096b`）。

## 1. 当前状态（2026-12-22 17:31）

- **Gate-L 未过；无已发布版本；1.0 未完成**（D103：1.0 = Gate-L + 全部设计清单项、无排除项；缺项不算；主线先/其他后；BOMB-01 既有清单不变）。
- **主线 B4**（`docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`）：
  - R1 `0f19c1d7`（lower body 临时/快速路径，tests 1747，门 914.2s）
  - R2 `a76930d7`+`008a7da8`（resolve 快路径；tests 1749；门 913.2s）
  - R3 `66f84b78`+`e7249d7e`+`45c11e59`（**R-06 最小 CI 接入**：`check.ps1` blocking Step docs contracts + manual examples；`ci.yml` Windows step；**M-02 manifest 刷新**；`crates/**` 零改动；tests 1749；门含新步骤 996.5s）；14:00 暂停指令下停止。
  - **R4 进行中**（17:26 gate 起；WIP：`crates/lanc/tests/checks.rs`、`cli.rs`、`.github/workflows/ci.yml` Linux full `continue-on-error` 观察期等；未提交/未跑/不计入；具体以主线台账为准）。**主线 WIP 勿动。**
- **独立评审 L2（`bf31096b`，task-6）**：**Gate-L NOT PASSED / 1.0 NOT COMPLETE / NOT READY TO RELEASE**；13 项发现（P0×3：GAP-03/07/25 未关、29/29 故障注入未执行；P1×6：证据过期、Linux full、真机/环境、F-01、F-03、L2 限制；P2×4：CI/Release 不可核验、18/BI/CI 收口、状态滞后、HTML 过期 IR-13）；**0 项关闭**；独立复核 verify/docs 声明均属实、无把计划写成完成。**task-9** 响应矩阵/复评进行中；**IR-14（HANDOFF 8 份重复）已由 Lead 去重（本文件）**。
- **修复（F）**：F-01（SBOM/许可 MIT→MITNC）最紧急；F-03 资产重建；F-02/F-05..F-07 发布线；**F-01 仍开放**（sbom/rpm/stage 仍 MIT）；修复未提交；需唤醒修复窗口或用户另派。
- **并行**：
  - docs `task-8`：D0 扩展 + QEMU 示例 + 教程/HTML；**IR-13 桌面 HTML 已在工作树重建、未提交**（独立重建一致）；gl-05 证据 17:26 重生成；待提交/复评。
  - verify `task-7`：Linux 可移植性 spike（76 lanc 文件分类、A-01..A-14、最小 Linux full v1、GHA 方案）、事实索引、P3 请求；未跑 Linux；M-08 支持主线。
  - **B4-R4 WIP**：A-02..A-06 测试适配 + Linux full CI job（观察期）；未提交/未跑，不计通过。
- **NPU**：D104/25/GAP-32（`06970eb3`）；语言不加 AI/NPU 关键字/张量；设备/驱动+运行时+C ABI/FFI；仅设计 v0.1，无实现/真实硬件/性能/认证；**不得宣称已支持 NPU**；OQ-NPU-01 目标待用户。
- **环境/CI**：Linux 全量 = GHA Linux full + 主线可移植性 spike（用户批准）；R-06 最小接入已落；CI 实跑待回填；本机无 WSL/Docker/Linux VM；QEMU 在 `C:\Program Files\qemu`；真机/干净 VM/Fedora/RHEL/离线/arm64 ENV_BLOCKED。
- **锁/工作树**：B4-R4 gate 持锁；docs/verify/reviewer 有各自 WIP；主分支 head 以 `git log` 为准。

## 2. 下一步

1. **主线**：**B4-R4 完成；B4-R5 继续**——① 跟踪 Linux full 新 run（preflight 是否过 → `cargo test --workspace` 失败清单 → 逐项修复 A-05/A-08/A-10/A-11/A-12 → 连续绿后移除 `continue-on-error`）；② 之后按 GAP-25（parse/verify1/moves）、GL-11、P0、M-01 证据重生成、R-06 实跑、M-08 继续。
2. **修复**：**F-01 优先**（MIT→MITNC，重生成 SBOM/元数据）；F-03/F-05/F-06/F-02/F-07；门中只读、门后开工；每项证据/提交。
3. **docs**：提交 D0/QEMU/HTML 结果（当前 WIP），补教程/证据；IR-13 复评。
4. **verify**：Linux full 首跑/适配支持；F-01 后审计/证据刷新；事实索引；F/M/L/E 更新。
5. **independent-review**：提交响应矩阵/复评计划（4 文件待门后提交）；候选 C 冻结后复评；**L2 先保持，L3 由用户定**。
6. **Lead**：HANDOFF 去重（完成）；22/manifest/release notes 刷新（M/L 项）；候选 C 冻结/复评编排；**P0 不 waiver**；L-09..L-11、R-09 签核待用户/Lead。
7. **用户待定**：L2/L3 定级；F-01 修复窗口/是否另派；真机/NPU 硬件；CI/环境；候选 C 时点。

## 3. 关键索引

- 规则：`AGENTS.md`｜Gate/阶段：`规划清单/Man三环Gate清单.md`｜待修：`规划清单/Man语言-待修清单.md`
- 决策/规范：`设计文档/19`、17、22、24、25（NPU）；历史：21、`docs/l6`、`docs/l7`、`docs/l9.5`
- 计划：`BOMB-01全栈首发清单`、`全栈炸弹首发与野蛮生长`、`Man-App应用版路线`、`Man语言暴力测试规划`
- 技术坑位：`KNOWN_PITFALLS.md`（技术参考；当前主线 WIP）
- 并行：`规划清单/Man并行AI分工与协作.md`；评审：`docs/l9.5/independent-review-*`；验证：`docs/l9.5/verify-*`、`release-*`、`linux-test-portability-*`；文档：`docs/l9.5/gl-05/06/07-*`、`docs/manual/**`
- 兼容：`compat/README.md`；编辑器/Pure/UI/驱动：各仓 AGENTS/README/设计文档

> 历史详情见 git 历史；旧逐轮日志/重复 Lead 留言/8 份重复副本已删；**不要追加旧副本**。
