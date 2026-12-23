# 29 例故障注入（FI）执行计划与结果——C+2 冻结 E2=`be292d70`（verify-release；2026-12-23 恢复轮）

> 角色：并行 AI-2 `verify-release`（task-14）。依据：用户 2026-12-23 16:15 “全按建议来”（pause lifted）；Lead 指示：29 例 FI 执行计划（0/29）→ 列可执行 vs ENV_BLOCKED/需演练/需用户签；先跑可执行项（与 F-02 断电/磁盘满配合）；**不默认 waiver、P0 不 waiver**；F-04 带限制关闭已签核（`f04-closure-with-limitations-2026-12-23.md`）；F-03 保持 OPEN；C+2 非 release-ready/未发布。

> 机器可读：`verify-29fi-execution-plan-2026-12-23.json`；用例目录保留原样：`verify-fault-injection-cases-2026-12-22.json`。**执行结果**：A 组 `verify-fi-a-group-2026-12-23.{md,json}`；Linux clean VM `verify-fi-linux-vm-2026-12-23.{md,json}` + raw；FI-B07 dnf `verify-fi-b07-rocky10-dnf-2026-12-23.{md,json}` + raw；F-04 关闭证据复核 `verify-f04-closure-evidence-review-2026-12-23.md`。**不写“29/29 通过”。**

## 0. 结果摘要（本轮执行后；不默认 waiver、P0 不 waiver）

- **29 例处置**：EXECUTED_VERIFY **17** / PARTIAL **12** / NEEDS_MAINLINE **0** / NEEDS_DRILL **0**；**不写 29/29 通过**（C03 已执行限定 PASS；**E01 候选证据已由 B5-R25 `b7ed0596` 重生成 + verify 复核 → EXECUTED**；**E02 → PARTIAL（H3 8h 今晚 22:00 待）**；FI-FIND-01/02 修复+clean VM 19/19（交付 `28cecbb6`））。
- **A 组 7/7 PASS**：A01 篡改→sums/strict 拒绝；A02 截断→sums+dpkg -x/tar 失败；A03 sums 篡改→strict 拒绝；A04 C+1 冒充 E2→commit-mismatch（strict+audit-packages）；A05 SBOM 许可篡改→18 findings（基线 0）；A06 禁用内容 0；A07 审计先于 VM 流程。
- **Linux clean VM**：第一轮 49 PASS/4 FAIL（4 FAIL 均为脚本 bug：C04 路径/cwd、D01/4c 冲突路径）→ fix 轮修正；B04 硬断电（安装早期 ~2s）恢复 clean；D03 损坏 manifest 拒绝+恢复；C04 缺 LLVM→doctor rc1/4 errors、`--check` rc0；D04 标记 1/1/1/0；B09 重复卸载/重装/零残留；B10/D02 工程 hash 保留；E04 回滚启动 PASS。**2 个真实 gap**：**FI-FIND-01**（D01：install.sh 不校验 payload 完整性；0 字节 lanc 仍 --force 安装；随后 version 无输出 rc0/doctor rc0；有效包恢复）；**FI-FIND-02**（B08：fresh 安装磁盘满留半装，无 manifest，--uninstall/--force 拒绝，需手工 rm）。
- **FI-B07 PASS**：Rocky 10.3（SELinux Enforcing；dnf 4.20.0）离线本地 rpm `dnf install`/`dnf remove` rc0；E2+LLVM/doctor 0/0/SBOM 两路径/零残留/用户文件保留/AVC=0。
- **Windows/Lead 证据映射**：B01 silent install、B02/B03 同版本升级/回滚、B05 零残留、B10 外部数据、E03 full 启动/portable slim、E04 回滚启动；**版本夹具/交互 UAC/Windows 注入仍待 Lead/用户**。
- **未执行/部分（不默认 waiver、P0 不 waiver）**：**E02-H3 8h overnight**（Lead 今晚 22:00 C+2 worktree 后台；E02 其余已重生成）；**Windows clean VM 注入**（Lead/用户）；**Linux 安装后期中断**（可选）；**物理/arm64/真实断电**（ENV_BLOCKED/用户签）；**Inno 内部**（限制）。**E01 已执行（B5-R25 候选证据；verify 复核）**；**C03 已执行（限定 PASS）**；**P0 不 waiver；不写 29/29**。

## 1. 逐例计划与状态（29 例；执行后）

| ID | 组 | 场景 | P0 | 处置 | Owner | 证据/剩余 |
|---|---|---|---|---|---|---|
| FI-A01 | A | 制品字节被篡改（zip/deb/rpm 改 1 字节） | — | EXECUTED_VERIFY | verify | verify-fi-a-group-2026-12-23.{md,json} |
| FI-A02 | A | 制品截断/损坏（zip/deb/rpm 半包） | — | EXECUTED_VERIFY | verify | verify-fi-a-group-2026-12-23.{md,json} |
| FI-A03 | A | SHA256SUMS 本身错误/与资产不符 | — | EXECUTED_VERIFY | verify | verify-fi-a-group-2026-12-23.{md,json} |
| FI-A04 | A | 旧 commit 资产冒充候选（manifest.commit 不符） | ★静默错值 | EXECUTED_VERIFY | verify | verify-fi-a-group-2026-12-23.{md,json} |
| FI-A05 | A | SBOM/许可元数据与 LICENSE 不一致（如 MIT vs MITNC） | — | EXECUTED_VERIFY | verify | verify-fi-a-group-2026-12-23.{md,json} |
| FI-A06 | A | 禁用内容入包（.git/编辑器/UI库/Pure/系统源码） | — | EXECUTED_VERIFY | verify | verify-fi-a-group-2026-12-23.{md,json} |
| FI-A07 | A | 用未审计/旧资产做 clean-VM 验收 | — | EXECUTED_VERIFY | verify+Lead | verify-fi-a-group-2026-12-23.{md,json} |
| FI-B01 | B | 干净 Windows VM 双击 Inno 安装（免管理员/免 UAC） | ★无法启动 | PARTIAL | Lead/用户 | f04-windows-clean-vm-c2-2026-12-23.md; f04-windows-clean-vm-c2-persist-upgrade-2026-12-23.md；余：交互双击/UAC 免提权在 clean Win11 用户态验证（Lead/用户） |
| FI-B02 | B | Inno 升级（旧候选→新候选） | — | PARTIAL | Lead/用户 | f04-windows-clean-vm-c2-persist-upgrade-2026-12-23.md；余：版本号升级夹具（0.1.0↔0.1.1；F-02 fixtures；clean Win11 演练） |
| FI-B03 | B | Inno 降级/回滚（新候选→旧候选） | ★无法回滚 | PARTIAL | Lead/用户 | f04-windows-clean-vm-c2-persist-upgrade-2026-12-23.md；余：版本号降级/回滚夹具（0.1.0↔0.1.1）clean Win11 演练 |
| FI-B04 | B | 安装/升级中断（强杀/断电/VM 快照恢复） | ★无法启动 | PARTIAL | verify（Linux）/Lead-用户（Windows） | verify-fi-linux-vm-2026-12-23.{md,json} + raw；verify-fi-linux-vm-2026-12-23.*；余：安装后期中断（文件复制/写 manifest）与 Windows clean Win11 中断/快照恢复（Lead/用户）；本轮 Linux 强杀点为安装早期（~2s） |
| FI-B05 | B | 卸载零残留 / PATH 恢复 / 可重装 | — | PARTIAL | Lead/用户（Windows）/verify（Linux） | f04-windows-clean-vm-c2-2026-12-23.md; verify-fi-linux-vm-2026-12-23.*; repair runner inno-smoke；余：clean Win11 PATH/开始菜单/卸载项快照与卸载后重装（runner smoke 已测 PATH） |
| FI-B06 | B | Linux deb/rpm/tar 安装/卸载/升级/回滚 | — | EXECUTED_VERIFY | verify | verify-fi-linux-vm-2026-12-23.{md,json} + raw；verify-f04-candidate-c2-clean-vm-2026-12-23.*; verify-f04-rocky-rhel-clean-vm-2026-12-23.* |
| FI-B07 | B | Fedora/RHEL 真实 dnf 安装/升级/卸载/SELinux | — | EXECUTED_VERIFY | verify | verify-fi-b07-rocky10-dnf-2026-12-23.{md,json} + raw；verify-f04-rocky-rhel-clean-vm-2026-12-23.*（rpm 原生）；余：Fedora 43 dnf 未单独重跑（Fedora 28/0 为 rpm -ivh；RHEL 10 等效 Rocky 10 dnf 已 PASS）；RHEL 9 不支持边界不变 |
| FI-B08 | B | 权限/只读目录/磁盘不足/安装失败 | — | PARTIAL | verify（Linux）/Lead-用户（Windows） | verify-fi-linux-vm-2026-12-23.{md,json} + raw；verify-fi-linux-vm-2026-12-23.*；余：Windows clean VM 权限/只读/磁盘不足（Lead/用户）；Linux fresh-install 磁盘满半装 gap=FI-FIND-02 交 Lead/P8 |
| FI-B09 | B | 卸载器缺失/损坏/重复卸载 | — | PARTIAL | verify（Linux）/Lead-用户（Windows） | verify-fi-linux-vm-2026-12-23.{md,json} + raw；verify-fi-linux-vm-2026-12-23.*; docs/l7/release-fault-injection-smoke-inno.md（runner 4i）；余：clean Win11 卸载器缺失/损坏恢复（Lead/用户；runner 4i 已测损坏→失败/重装恢复） |
| FI-B10 | B | 升级/回滚/卸载不损坏用户工程与数据 | ★数据损坏 | EXECUTED_VERIFY | verify/Lead | verify-fi-linux-vm-2026-12-23.{md,json} + raw；verify-fi-linux-vm-2026-12-23.*; f04-windows-clean-vm-c2-persist-upgrade-2026-12-23.md |
| FI-C01 | C | 离线安装与离线运行（断网） | — | EXECUTED_VERIFY | verify/Lead | verify-fi-linux-vm-2026-12-23.{md,json} + raw；verify-fi-linux-vm-2026-12-23.*; verify-f04-candidate-c2-clean-vm-2026-12-23.*; f04-windows-clean-vm-c2-2026-12-23.md；余：`target add --file` 未演练（不阻断离线安装/运行结论）；物理 air-gap ENV_BLOCKED |
| FI-C02 | C | 运行中断网/无网启动（doctor/hello/LSP） | — | EXECUTED_VERIFY | verify/Lead | verify-fi-linux-vm-2026-12-23.{md,json} + raw；verify-fi-linux-vm-2026-12-23.*; verify-f04-candidate-c2-clean-vm-2026-12-23.*；余：Linux hello build/run TCG 环境限制（release/CI/clean Win11 覆盖） |
| FI-C03 | C | 无强制自动更新/遥测（运行态观察） | — | EXECUTED_VERIFY | verify+Lead | verify-c03-runtime-capture-2026-12-23.{md,json} + raw + verify-c03-static-audit-2026-12-23.json；**PASS 限定**（网络可用+filter-dump pcap+ss 1s；OS 后台 snapd/DNS/NTP 已归因；不宣称绝对零外连） |
| FI-C04 | C | 缺私有 LLVM/CRT（slim/截断包）或依赖缺失 | — | EXECUTED_VERIFY | verify/Lead | verify-fi-linux-vm-2026-12-23.{md,json} + raw；verify-fi-linux-vm-2026-12-23.*; f04-windows-clean-vm-c2-2026-12-23.md |
| FI-D01 | D | 回滚失败（旧资产缺失/损坏/不兼容） | ★无法启动/无法回滚 | PARTIAL | verify（Linux）/Lead-用户（Windows） | verify-fi-linux-vm-2026-12-23.{md,json} + raw；verify-fi-linux-vm-2026-12-23.*；余：Windows clean VM 回滚失败路径（Lead/用户）；Linux payload 损坏 gap=FI-FIND-01 交 Lead/P8；copy 阶段失败自动回滚由 repair 474/478 runner 覆盖（非 clean VM） |
| FI-D02 | D | 回滚后用户数据/工程完整 | ★数据损坏 | EXECUTED_VERIFY | verify/Lead | verify-fi-linux-vm-2026-12-23.{md,json} + raw；verify-fi-linux-vm-2026-12-23.*; f04-windows-clean-vm-c2-persist-upgrade-2026-12-23.md |
| FI-D03 | D | install-manifest 损坏/与文件不一致 | — | PARTIAL | verify（Linux）/Lead-用户（Windows） | verify-fi-linux-vm-2026-12-23.{md,json} + raw；verify-fi-linux-vm-2026-12-23.*; docs/l7/release-fault-injection-smoke-d61.md；余：Windows clean VM 已装 manifest 损坏（Lead/用户；D61 runner 4c/4e 覆盖安装前 manifest 异常） |
| FI-D04 | D | PATH/环境变量/开始菜单残留（升级/回滚后） | — | PARTIAL | verify（Linux）/Lead-用户（Windows） | verify-fi-linux-vm-2026-12-23.{md,json} + raw；verify-fi-linux-vm-2026-12-23.*; repair runner install-snapshot；余：Windows clean VM 升级/回滚后 PATH/开始菜单/卸载项快照（Lead/用户；D61 install-snapshot runner 正常路径） |
| FI-E01 | E | 静默错值回归（-O 级 / Man↔C 差分 / 错编译） | ★静默错值 | EXECUTED_VERIFY | 主线（M-01）+ verify 复核 | `b7ed0596`：conformance ok 15/0/0（108+118=226；target_runs=15）；H2 8/12/6/5；probes 8/0；grammar 5/0；elf_repro equal；`e01-e02-candidate-c2-evidence-2026-12-23.*`；verify 复核 JSON ✓；E02-H3 仍待 |
| FI-E02 | E | 数据损坏/内存安全回归（越界/溢出/未初始化/use-after-move/double-free） | ★数据损坏/静默错值 | PARTIAL | 主线（M-01/M-05）+ Lead/H3 | `b7ed0596`：cargo 1747/0/6；H1 120；H2 30（seed 2026122301）；fuzz smoke 2000/1000/500；**H3 8h 待今晚 22:00**；B10/D02 覆盖安装级数据保持 |
| FI-E03 | E | 无法启动（full 包缺 DLL/CRT/LLVM/入口损坏） | ★无法启动 | PARTIAL | verify（Linux）/Lead-用户（Windows） | verify-fi-linux-vm-2026-12-23.{md,json} + raw；verify-fi-linux-vm-2026-12-23.*; f04-windows-clean-vm-c2-2026-12-23.md；余：Windows clean VM 破坏/缺失 DLL/CRT/LLVM/入口注入（Lead/用户；portable slim 缺 LLVM 已验预期错误） |
| FI-E04 | E | 回滚后无法启动（版本回退后环境/数据不兼容） | ★无法启动/无法回滚 | EXECUTED_VERIFY | Lead/verify | verify-fi-linux-vm-2026-12-23.{md,json} + raw；f04-windows-clean-vm-c2-persist-upgrade-2026-12-23.md; verify-fi-linux-vm-2026-12-23.* |

## 2. 批次/执行顺序

- **B0 本轮 verify 可执行项（已执行/正在执行）**（本轮执行（A 组 + Linux clean VM FI；结果见 verify-fi-a-group / verify-fi-linux-vm / 已有 C+2 clean VM/Rocky/Lead 证据））：FI-A01；FI-A02；FI-A03；FI-A04；FI-A05；FI-A06；FI-A07；FI-B04-Linux；FI-B06；FI-B08-Linux；FI-B09-Linux；FI-B10；FI-C01；FI-C02；FI-C04；FI-D01-Linux；FI-D02；FI-D03-Linux；FI-D04-Linux；FI-E03-Linux；FI-E04
- **B1 verify 下一可执行（需排期/窗口）**（待执行（本轮先出 Linux FI 结果后按时间/Lead 指示））：FI-B07 dnf（Rocky 10/Fedora clean VM；离线本地 rpm dnf install/remove）；FI-C03 运行态抓包观察（**已执行 17:35 恢复后：`verify-c03-runtime-capture-2026-12-23.*`；PASS 限定**）
- **B2 Windows clean VM（Lead/用户）**（需 Lead/用户 Windows VM 窗口；D61/Inno runner smoke 已覆盖子集（不等价 clean VM））：FI-B01 交互双击/UAC 免提权；FI-B02 版本号升级夹具；FI-B03 版本号回滚夹具；FI-B04 Windows 安装/升级中断/快照恢复；FI-B05 PATH/开始菜单/重装（clean VM）；FI-B08 Windows 权限/只读/磁盘不足；FI-B09 卸载器缺失/损坏（clean VM）；FI-D01 Windows 回滚失败路径；FI-D03 Windows 已装 manifest 损坏；FI-D04 Windows 升级/回滚后 PATH/菜单快照；FI-E03 Windows 缺 DLL/CRT/LLVM/入口注入
- **B3 主线/夜间（P0；不 waiver）**：FI-E01 候选证据已重生成（B5-R25 `b7ed0596`；verify 复核 → EXECUTED）；FI-E02 安全负例/回归/H1/H2 已重生成（→ PARTIAL）；**H3 8h 今晚 22:00 C+2 worktree 后台**（E02-H3 待）；**不写 29/29**
- **B4 ENV_BLOCKED / 需用户签（不默认 waiver）**（逐项交用户/Lead 签；不默认 waiver；P0 项不得以 waiver 关闭）：物理/真机、物理 air-gap、真实硬件断电（FI-B04 物理侧）；arm64 clean VM（GHA arm test 仅有）；Inno 内部未读（限制）；Windows 交互 UAC/双击（Lead/用户）；非 P0 的 C03 运行时抓包（若用户签接受静态+离线证据）

## 3. P0 损失映射与当前覆盖（不 waiver）

| 损失 | 用例 | 当前覆盖（本轮/既有） | 仍待（不 waiver） |
|---|---|---|---|
| 数据损坏 | FI-B10、FI-D02、FI-E02 | B10/D02：Linux clean VM 工程 3 文件 sha 逐字节保留 + Lead clean Win11 外部数据保留（已执行）；E02：安装级数据损坏由 B10/D02 覆盖；**E02 候选 cargo/H1/H2/fuzz smoke 已重生成（B5-R25）→ PARTIAL；H3 8h 待 22:00** | **H3 8h**（Lead 22:00）；P0 不 waiver |
| 静默错值 | FI-E01、FI-E02、FI-A04 | A04：C+1 旧资产/commit 不符检出（本轮 PASS）；**E01：C+2 E2 conformance/差分/探针已重生成（B5-R25；verify 复核）→ EXECUTED；E02：cargo/H1/H2 已重生成 → PARTIAL（H3 待）** | **E02-H3 8h**（Lead 22:00）；P0 不 waiver |
| 无法启动 | FI-E03、FI-B01、FI-B04、FI-D01、FI-E04 | E04：Lead clean Win11 回滚可启动 + Linux 回滚 PASS；E03：clean Win11 full/Inno 启动 + portable slim 预期 + Linux 缺 LLVM 可行动错误/--check；B04：Linux 硬断电早期恢复 clean；B01：Lead clean Win11 silent 安装/启动；D01：Linux 旧 tar 截断保持可用 + payload 损坏 gap（FI-FIND-01） | **Windows 缺件注入（E03）**、**Windows 中断（B04）**、**Windows 回滚失败（D01）**、**交互 UAC（B01）**、**Linux 后期中断** → Lead/用户/排期；**FI-FIND-01 定级**；P0 不 waiver |
| 无法回滚 | FI-B03、FI-D01、FI-E04 | B03：Lead clean Win11 同版本回滚（E2→E）PASS；E04：Lead+Linux 回滚后可启动 PASS；D01：Linux 旧 tar 截断保持 C+2 可用；备份冲突→nothing changed；payload 损坏 gap | **版本号降级/回滚夹具（B03，0.1.0↔0.1.1）**、**Windows 回滚失败路径（D01）**、**FI-FIND-01** → Lead/用户/P8；P0 不 waiver |

## 4. 发现（Lead 处置已落：`c2ba40e0`；独立 P9 `8c4550f3`）

> **Lead 处置（2026-12-23 16:5x）**：**FI-FIND-01** 按**阻断/P1-or-P0-candidate 待 independent（P10）定级**（**不写“非 P0”轻放**）；**FI-FIND-02** → **F-02**；**待修已登记，repair owner（用户已开修复 AI；Lead 不派修复子智能体）**；F-04 记录 §1.4 更新为“Linux 子集已做（含 gaps）；Windows/物理/安装后期未做”（Lead `c2ba40e0`）；**F-04 = CLOSED_WITH_LIMITATIONS（用户签核 + independent P9 `8c4550f3`；非全过）**；**F-03 保持 OPEN**；C+2 非 release-ready/未发布。**verify 待命**：repair 修复交付后 clean VM 复测 FI-FIND-01/02；Linux 安装后期中断补测（可选/排期）；C03 抓包窗口；Windows clean VM FI 批次（Lead/用户）；E01/E02 P0（主线/H3 22:00）。

| 发现 | 案例 | Lead 处置/级别 | 摘要 | 恢复/处置 |

| 发现 | 案例 | 级别 | 摘要 | 恢复/处置 |
|---|---|---|---|---|
| FI-FIND-01 | FI-D01 | **阻断/P1-or-P0-candidate 待 independent P10 定级（不写“非 P0”轻放）** | install.sh 升级/回滚不校验 payload 完整性：0 字节旧 bin/lanc 仍 --force rc=0；随后 lanc --version 无输出 rc0（bash ENOEXEC 回退）、doctor rc0 → 静默损坏安装 | 有效包 --force 重装恢复（实测）；tar 级损坏已在解包捕获；**待修已登记；repair owner；修复后 clean VM 复测（截断 payload 拒绝/恢复/无静默损坏）**；F-02/F-03 |
| FI-FIND-02 | FI-B08 | **F-02 待修（已登记；repair owner）** | Linux fresh 安装磁盘满（220MB loop）：ENOSPC rc1，但留半装（无 manifest）；--uninstall/--force 拒绝并要求手工 rm -rf | 手工清理（错误消息给出路径）→ 重装；**待修：fresh 失败清理/事务化/半装可安全卸载或显式修复；修复后 clean VM 复测（ENOSPC 半装清理/安全卸载）** |
| FI-FIND-03 | FI-B04 | 限制 | 硬断电强杀点约 2s（安装早期）→ 无半装；恢复 clean；未覆盖安装后期中断 | 后期中断/Windows 中断余项 |
| FI-FIND-04 | FI-D01/4c | 说明 | 备份阶段冲突→“nothing changed” rc1（fail-safe）；copy 阶段失败自动回滚由 repair 474/478 runner 覆盖；真实同清单资产冲突先 backup 阶段失败 | runner 不等价 clean VM；Windows 待 Lead/用户 |

## 5. 需用户/Lead 签或排期（不默认 waiver）

- 物理/真机、物理 air-gap、真实硬件断电（ENV_BLOCKED；不宣称）
- arm64 clean VM（未跑；不宣称）
- Windows 交互 UAC/双击与 Windows 注入项（Lead/用户 VM 窗口）
- Inno 内部未读（限制保留）
- C03 运行时抓包（若不做，需用户/Lead 明确接受“静态审计+离线无外连”为限，不默认 waiver）
- E01/E02：E01 已执行（B5-R25 候选证据）；E02-H3 8h 今晚 22:00（Lead；不得 waiver）

## 6. 不宣称/边界

- 不写“29/29 通过/已执行”；不把 partial 写成 pass；不把 runner/夹具当 clean VM；不把 tree-equiv 当候选重生成；不写 C+2 release-ready/F-04 全过/Gate-L/1.0/发布
- F-04 带限制关闭：用户已签核（`f04-closure-with-limitations-2026-12-23.md`）；verify 证据复核 `verify-f04-closure-evidence-review-2026-12-23.md`（不代签；待 independent/Lead）；**F-03 保持 OPEN**；C+2 冻结 E2、非 release-ready/未发布；C/C+1/C+2 归档不动；B5 不入；H3 8h 由 Lead 今晚 22:00 后台（verify 不启动）。

---

## B5-R25 回填（2026-12-23 18:3x；`b7ed0596`；verify 复核）

- **E01 → EXECUTED_VERIFY**：候选 E2 `be292d70` 证据重生成（conformance ok 15/0/0；108+118=226；target_runs=15；H2 8/12/6/5；probes 8/0；grammar 5/0；elf_repro equal；`e01-e02-candidate-c2-evidence-2026-12-23.*`）；verify 复核 JSON ✓。
- **E02 → PARTIAL**：cargo 1747/0/6；H1 120；H2 30；fuzz smoke 2000/1000/500；**H3 8h 22:00 待**（Lead C+2 worktree 后台）。
- **计数：EXECUTED_VERIFY 17 / PARTIAL 12 / NEEDS_MAINLINE 0 / NEEDS_DRILL 0**；仍**不写 29/29**；P0 不 waiver；B5 不入 C+2/C+3；C+2 保留；C+3 E3 `f989ef49` 待资产；P10/P11 定最终。

---

## IR-36 / IR-37 / P11 更新（2026-12-23 20:2x；verify）

- **E3 作废**；C+3 = **E4 `9b504a93`**（D115/D116/D117；D116 本地重打 10 项归档 `candidate-c3-9b504a93`；clean VM 19/19）；P11 `b831db43`（IR-31/32/33/34 CLOSED_BY_REVIEW；IR-35 OPEN；IR-36 已还原+复核；IR-37 已更正）；C+3 未冻结/未 release-ready/未发布（冻结待 IR-37/P12；发布由用户）。
- **IR-36**：C+2 归档/audit/fixtures a01/a02 `SHA256SUMS` 18:23–20:07 被 repair-487 干跑经硬链改动（verify 未写；18:20 干跑 temp 副本）；20:07 还原 514B/88ff；verify 复核 ARCHIVE 9/9 bad=0、Strict OK/0、sums 5/5+3/3、provenance 一致、硬链断、a01/a02 副本复跑检测成立；**C+2 保留 DEFECT 2 + IR-36 注**；C+2 归档/fixtures 后续只读；29FI 计数仍 **17/12/0/0**（E01 EXECUTED/E02 PARTIAL；C03 限定 PASS）。
- 证据：`verify-ir36-c2-archive-recheck-2026-12-23.*`、`verify-ir36-a01a02-rerun-2026-12-23.txt`、`verify-ir36-c2-strict-2026-12-23.json`、`verify-ir36-a01-strict-2026-12-23.json`、`verify-ir36-a02-strict-2026-12-23.json`。
