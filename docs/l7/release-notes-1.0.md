# Man 1.0 发布说明（草案；2026-12-22 修订；**非发布公告**）

> **Linux 支持边界（2026-12-23；IR-30；开发期/C+2 候选；未发布）**：RHEL/Rocky **10+（glibc ≥2.39）支持**（Rocky 10.3 clean VM 33/0/1 PASS）；**RHEL/Rocky 9（glibc 2.34）不支持**；`lanc` 需 glibc ≥2.39、bundled LLVM/libstdc++ 需 2.38/2.36；Fedora 43/Ubuntu 24.04 已验证；C+2 非 release-ready；F-04 带限制关闭（用户签核/independent P9 `8c4550f3`；非全过）；详见 `docs/l9.5/f04-closure-with-limitations-2026-12-23.md` 与 `docs/l7/acceptance-18.8.md`。


> **状态口径（2026-12-22）**：**Gate-L 未过；无任何已发布版本；1.0 未完成**。`dev-latest` 只是**滚动预发布**（开发期产物），不是 1.0 发布；对外不得写“已发布/可用/真机全验/1.0 完成”。
> 本文件是 1.0 的**对外说明底稿**：范围、实况、限制、waiver、回滚都写在这里，发布时取用；当前值（轮次/测试数/诊断码/门禁）以 `HANDOFF.md` + `status/manifest.json` 为准，**本文件不手写当前数字**。
> 2026-12-22 修订（修复 AI，F-07）：替代 2026-12-12 第 57 轮旧草案（旧稿的 MIT、935 测试、1.0 冻结、slim-only、L8/L9 列 1.x 等表述已过期，见 §10）。

## 1. 许可证（D92，2026-12-21 起）

- **MITNC-1.0（MIT + NO CLAUDE）**：SPDX `LicenseRef-MITNC-1.0`；全文见仓库根 `LICENSE`。对除 Anthropic, PBC 及其关联方/代表/爬虫/训练评估管线外的所有人保留 MIT 风格权利，并明确排除 Anthropic。
- **属 source-available，不是 OSI 开源 / FSF 自由软件**；此前文档中“MIT/开源”为历史口径。
- 发布元数据（F-01，2026-12-22 修）：`dist/sbom.ps1` 的 `licenseConcluded`/`licenseDeclared` 与 `dist/linux/make-rpm.py` 的 `License:` 已统一为 `LicenseRef-MITNC-1.0`；Inno/deb/zip 的 `LICENSE` 取自仓库 `LICENSE`。
- **旧资产**：此前构建的旧 zip/SBOM 中 MIT 元数据需经候选资产重建（F-03）后消除；重建前不得把旧资产当候选证据。

## 2. 1.0 范围（D103，最高优先）

- **1.0 完整交付 = Gate-L 语言核心 + 全部设计清单项，无排除项**：语言/编译器/工具链/GL/GAP；兼容（D93/D94）；包/验证（D97–D99）；嵌入式；编辑器；Pure/PC；UI 三库；四驱动库；服务器完整栈（GAP-27）；Man-App；N/MR/CC/UX；H4；宏/L10、GPU/NPU/加速器（D104：仅设计稿，无实现/硬件/性能/认证）、原生游戏/W2、P5/W3、完整 U5、GAP-26 认证、长尾/非产品线。**缺一项不算 1.0 完成；不以 1.x/后-BOMB/可选关闭。**
- **顺序**：主线核心先（P0 GAP-03/07/25、GL-11、真机/性能/手册/dogfood/契约等）；其他线路按 D72 阶段后置；**当前主线核心未完成**（P0 GAP-03/07/25 仍 🟡；GL-11 未完成，见 `三环`/`22`）。
- **硬平台/硬件边界（非目标）**：8/16 位、Xtensa/XT/AT、macOS host/target、Windows 内核驱动/反作弊、WebView/Electron、C++ ABI/动态加载、通用 Web/后端/云原生。Android 相关设计/目标/JNI/NDK 已彻底删除，不得恢复。
- **版本口径**：当前开发即 1.0 本体；**“1.0”是内部验收名**（Gate-L 验收对象），不是已发布版本；不另设“冻结/1.0 后版本”。

## 3. 发布形态与资产（dev-latest 滚动预发布）

- **默认 full 自包含**（D53）：私有 LLVM/LLD + std，用户零外部工具链依赖；slim 仅开发者预览，不作默认。
- 2026-12-22 快照的 `dev-latest` 资产形态：Windows full zip / portable zip、Linux full tar.gz、deb、rpm、Inno Setup exe、`SHA256SUMS`、`SHA256SUMS-linux`。
  - 已知**候选资产不自洽**（F-03 待重建）：portable zip 为旧产物、Inno 未列入 `SHA256SUMS`、zip manifest commit 旧；候选 commit 上重建并逐项校验后才是候选证据集。
- **哈希**：以发布页 `SHA256SUMS`/`SHA256SUMS-linux` 与候选审计输出为准（本文件不手写哈希）；审计步骤（F-06）与 provenance 工件（F-05）待落；F-03 完成前不得宣称资产集合格。
- **不签名（D48）**：只提供 `SHA256SUMS` 与 SPDX SBOM，**不是签名、不是签名替代**；1.0 不做签名。
- **SBOM**：SPDX 2.3（`dist/sbom.ps1` 生成；许可 `LicenseRef-MITNC-1.0`）；非签名、非认证。

## 4. 平台与验收实况（2026-12-22；**不写“真机全验”**）

- **Windows x86_64**：全量测试门最近通过（数值以 `manifest`/`HANDOFF` 为准）；Inno/deb/rpm 等安装器由 CI 构建（历史验收见 `docs/l7/acceptance-18.8.md`）；**干净 Windows VM 双击/UAC/升级-回滚 未验（需 Windows ISO/VM；GHA clean runner 脚本化已自动化）**。
- **Linux x86_64**：GHA `linux-full` job 处于**观察期**（`continue-on-error`；首跑 preflight 缺 `qemu-system-riscv64/32` 已修；第 2–4 跑 preflight 通过、`cargo test --workspace` 仍 exit 101、TAIL 注解未出现；首因待定位）——**未连续绿前不计 GAP-25 / L-01 / 1.0 通过**；deb/rpm 在 runner 构建/验证属历史记录；**Fedora/RHEL 实机 未验；Fedora/RHEL VM 需真镜像/待实跑**。
- **真机 / 物理 UEFI / 板卡 / NPU / arm64 / 物理 air-gap**：`ENV_BLOCKED`；**干净 VM / GHA clean runner 可作 clean VM/VM-offline 部分证据（标虚拟；待实跑）**；WSL 非 clean OS；Fedora/RHEL VM 需镜像；Windows VM 需 ISO/许可；未跑不写通过。
- **独立评审**：L2 只读首期已出（结论 **NOT PASSED / 1.0 NOT COMPLETE**；13 项发现，0 项关闭；`docs/l9.5/independent-review-*`）；审计级复评待候选冻结后（L2/L3 定级由用户）。

## 5. 性能（GAP-13 / GL-11d）

- 已落：**真实负载 6 项**（`bench/real/`）+ 真中位 + 原始样本/来源 + `scripts/real-bench.ps1` + 报告（`docs/l9.5/real-bench-report*.json`，R20/R21）。
- 仍缺（主线）：更大真实应用/多机/统计显著性/RSS、release 编译器基准、自动证据计数。
- **`shifts` 仍 <0.95**：按 OQ-17-01 waiver（下限 0.75；`docs/l7/waiver-shifts.md`）——是 waiver，**不是修复**；不拿微基准/改基准充数。

## 6. 安全与失败语义（四条要求摘要）

- **默认安全**：越界/整数溢出/未初始化/悬垂/数据竞争 = 编译报错或有定义失败；禁止静默错值；性能出口只能显式 `unchecked`/`unsafe` + 理由 + 审计。**GAP-03/07 关闭前不得宣称“安全子集无 UB”。**
- **简洁**：27 关键字；无分号/`->`/`pub`/核心宏/隐式转换；L10 宏为 1.0 交付但不塞入核心。
- **易用糖**：`@` 插值、表达式导向、模式糖、强诊断；编译期去糖、零成本、无隐藏分配。
- **可预测性能**：无 GC/异常/RTTI/隐藏分配；与 C/Rust 同量级（不承诺全面超越）。

## 7. 已知限制与缺口（发布时必须保留）

- **P0**：GAP-03（初始化/移动/析构剩余）、GAP-07（Cap/UserPtr/地址空间剩余）、GAP-25（编译器正确性）**均未关闭**；GL-11 系统级语言补齐未完成（完整清单见 `三环`/`22`，不在本文件重复）。
- **调试（GAP-24，主线）**：`lanc dap` 已支持断点/单步/暂停/栈帧/局部变量/输出转发/stepIn-pause 竞态/stepOut 返回地址守护等；**仍缺** DWARF CFI/内联帧、跨平台/裸机 DAP、行表回跳等。
- **LSP**：未做 definition/completion/documentSymbol/rename/formatting（GAP-21 主线）。
- **`lanc test`**：参数化/断言宏/失败消息/shuffle/跨文件 fixture 等保持非目标（OQ-22）；`assert`/`assert_eq`/`--filter`/`--exact`/`--jobs`/`--timeout` 已做。
- **发布线（F 组）**：F-02（升级/降级/回滚/离线/Inno 升级/P0 故障注入 smoke）、F-03（候选资产重建）、F-04（干净环境实跑回填）、F-05（provenance）、F-06（候选审计步骤）**未完成**；本文件 F-07 为发布说明修订。
- **回滚**：**无自动化回滚脚本/演练（R-11）**，见 §9。
- **平台**：真机/物理 UEFI/板卡/NPU/arm64/物理 air-gap 仍 `ENV_BLOCKED`；VM/GHA clean runner 部分可承接、待实跑；Linux full 观察期未绿；干净 Windows VM 端到端未验（需 ISO/VM）。
- **未实现范围**：D103 清单内除已落项外的全部（宏/L10、GPU/NPU、嵌入式/编辑器/Pure/服务器完整栈等按 D72 阶段后置）。

## 8. 兼容性与迁移

- `edition = "1"` 是唯一接受的 edition；`lanc migrate`/edition 2 **未实现**。
- 当前为带 waiver 的语义基线（D81/D90/D91）：破坏性变更只进 edition + 迁移；**当前无已发布版本，不承诺跨版本兼容**。
- 诊断码是契约（18 章全表；当前数量以 `manifest` 为准）；JSON 诊断为 0 基行列 + UTF-16 列（对齐 LSP）。

## 9. 回滚（当前未演练）

- **现状**：无自动化回滚/降级脚本与演练（R-11 / F-02 待做）；`dev-latest` 滚动替换，旧资产依赖发布历史/本地备份。
- **发布前必须补齐**：旧/新资产与哈希保留、回滚步骤、失败可识别、数据不损、可启动；并完成 ≥1 次演练。
- **未演练前不得宣称“可回滚已验证/可回滚”**。

## 10. 修订记录

- **2026-12-22（修复 AI，F-07）**：重写本草案，替代 2026-12-12 第 57 轮旧稿。更正：许可证 MIT→**MITNC-1.0（D92）**；明确 **Gate-L 未过/无发布/1.0 未完成**（D103 全范围）；D48 不签名；性能改真实负载口径并保留 `shifts` waiver；平台实况改为 Linux full 观察期/真机与干净环境 ENV_BLOCKED/独立评审 L2 NOT PASSED；移除旧稿的 slim-only 定位与过期测试数；新增 F 组发布线缺口、哈希/审计/provenance 与回滚现状；**不写“已发布/可用/真机全验/1.0 完成”**。
