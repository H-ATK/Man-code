# F-04 Windows clean VM 验收（Lead，2026-12-23；发现真实打包缺陷）

> **结论：F-04 Windows 未通过；C+1 的 Windows full/Inno 在干净 Win11 上 `lanc build hello` 失败（缺 `uuid.lib`）**。F-04/F-03/F-02 仍 OPEN；F-01（许可/SBOM 元数据）不受影响（已按 task-21/Lead 签核关闭，带限制）。**不是 Gate-L/1.0 通过/发布声明。**

## 1. 环境/资产

- Hyper-V **Gen1 BIOS VM `Man-F04-Win11-BIOS`**（8GB/4vCPU/100GB `win11-bios.vhdx`）；Windows 11 Enterprise LTSC 2024 Evaluation（build 26100），用户手动安装；本地管理员 `man`；PowerShell Direct 连通。
- C+1 资产（`Man大文件\candidate-c1-6881e9a3`；E=`6881e9a3`）拷入 guest `C:\Users\man\Desktop\ManTest`，SHA256 与归档一致：
  - full zip `cc9a3e62…`（153,457,026B）；portable `aebc2a56…`（1,839,479B）；Inno `37c8137e…`（89,779,007B）；`SHA256SUMS` `a04457ee…`；provenance `50182398…`（6,213B）。
- 测试期间 **Ethernet 禁用**（`net_offline: Disabled`；结束后恢复 Up）→ 离线验收；PowerShell Direct 为 VMBus，不受断网影响。
- 原始结果/日志：`Man大文件\f04-windows\f04-win-tests.log`（Lead 运行；guest 输出有编码乱码但关键结果/退出码可读）。

## 2. 实测结果

| 测试 | 结果 |
|---|---|
| full zip：`--version` | exit 0；`lanc 0.1.0 (commit 6881e9a3d0b5be7d5e9daeed5185c2c8c0a4bbf12a7972fc89382479b09c3482)` + **LLVM 23.1.7** + host x86_64-pc-windows-msvc |
| full zip：`doctor` | exit 0；**0 errors, 0 warnings**（D16 448 文件；D4-D6 LLVM 23.1.7） |
| full zip：`new hello` / `--check` | exit 0 / exit 0 |
| full zip：`build` | **FAIL exit 1**：`lld-link: error: could not open 'uuid.lib': no such file or directory`；无 `target\hello.exe` |
| Inno 静默安装 | `/VERYSILENT …` **exit 0**；prefix `%LOCALAPPDATA%\Programs\Man` 存在；`install-manifest.json` 存在 |
| Inno：`--version`/`doctor` | exit 0；commit E + LLVM 23.1.7；**0 errors, 0 warnings** |
| Inno：`new`/`--check`/`build` | new exit 0；--check exit 0；**build FAIL exit 1（同 uuid.lib）** |
| Inno 卸载 | `unins000.exe /VERYSILENT` **exit 0**；prefix **不存在**；residue 空（零残留）；unins 存在 |
| portable（slim） | `--version` commit E；`LLVM 未找到`；`doctor` exit 1（D4/D5/D6 3 errors）→ clean VM 无系统 LLVM；**slim 需要系统 LLVM 23.x 的预期限制**，不作为缺陷；F-04 full/Inno 为主 |
| 离线 | 全流程 `Ethernet=Disabled`；结束后恢复 Up |
| 升级/回滚、持久 clean Windows、Inno 内部 | **未做**（本轮仅 clean 安装/卸载/离线/full+portable；Inno 内部未读） |

## 3. 根因（已确认）

- **`dist/package.ps1` 的 Windows SDK lib 复制过滤器 `Where-Object { $_.Name -notmatch 'd\.lib$' }` 把 `Uuid.Lib` 当成调试库排除了**（PowerShell `-notmatch` 默认忽略大小写；`Uuid.Lib` 以 `d.lib` 结尾）。
- 证据：
  - 本机 SDK：`C:\Program Files (x86)\Windows Kits\10\Lib\10.0.26100.0\um\x64\Uuid.Lib` 存在（ucrt 无；um 有 1 个）；
  - C+1 full zip 中 `uuid` 匹配数 = **0**；C 归档 full zip 中 `uuid` 匹配数 = **0**；`lib/man/msvc/lib/x64/um/` 有 426 个 `.lib`，但无 `uuid.lib`；
  - `lanc build hello` 的 `lld-link` 需要 `uuid.lib`（CRT/默认库引入），找不到 → 失败。
- **CI 未捕获的原因（推断，待 verify/独立复核）**：`inno-smoke.ps1` 的 clean-PATH 只清 PATH/`MAN_LLVM`/`MAN_HOME`，未清 VS/SDK 的 `LIB` 等环境变量；GHA Windows runner 上可能仍能从系统 SDK/PATH 找到 `uuid.lib`，而 F-04 干净 VM 没有系统 SDK，暴露出 D53 self-contained 缺口。F-04 本机/干净 VM 正是为此而做。

## 4. 影响/后续

- **C+1（E=`6881e9a3`）的 Windows full/Inno 在 clean Win11 上无法构建 hello**；Linux C+1 clean VM 与 C+1 的 Linux full/doctor/hello（GHA）不受此 Windows 打包缺陷影响；**F-03/F-04 仍 OPEN；F-04 Windows 未通过**。
- **F-01**：许可/SBOM 元数据（Windows/Linux SBOM/LICENSE 齐全）独立于该构建库缺陷；Lead 已按 task-21 建议签核关闭（带限制：C 历史无 SBOM、Inno 内部未读、self-consistency）；**不因本次 F-04 发现回退 F-01 元数据结论**；F-03/F-04 仍须修复/复验后才谈关闭。
- **C+1 冻结 E 保留**；修复 `package.ps1`/重打 full/Inno 应作为 **C+2（或新候选）**：修复→重打→clean Win11 复测（full+Inno `lanc build hello`）→9 项/Strict/审计/verify/independent 复审；**不能把 C+1 直接当 release-ready**。
- **修复 owner**：用户已恢复修复 AI；建议修复 AI 改 `dist/package.ps1`（复制所有 SDK libs，或排除调试库时显式保留 `uuid.lib` / 仅排除已知调试库名），并做本地/CI 复核（clean env 不带 `LIB`）；F-04/F-03/F-02 待修清单登记。
- **F-04 剩余**：Windows 修复后 clean VM 复测（full/Inno build/hello、升级/回滚、持久 clean Windows、Inno 内部）、C+1 clean Linux VM（verify）、Fedora/RHEL、arm64、物理；真机/物理 ENV_BLOCKED。
- 边界：VM≠真机；WSL 非 clean OS；C+1 不是发布；Gate-L NOT PASSED；1.0 未完成；P0 不 waiver；L2。

## 5. 独立复核补充（independent `6d4ad299`，2026-12-23）

- independent 只读复核确认：C+1 full zip `cc9a3e62…`/449 entries 中 **`uuid`=0、`d.lib`=0**；C full zip `71f1f384…` 同样 `uuid`=0 → **C 与 C+1 同受影响**；`package.ps1` 的 `-notmatch 'd\.lib$'` 在 C+1/E 树=当前树未修。
- **根因范围更广**：本机 SDK `um\x64` 中以 `d.lib$` 结尾的 **release lib 共 28 个**（`Uuid.Lib`、`dxguid.lib`、`dsound.lib`、`ADSIid.Lib`、`amstrmid.lib`、`mfuuid.lib`、`wbemuuid.lib`、`taskschd.lib`、`winscard.lib`、`hid.lib`、`gpmuuid.lib`、`vss_uuid.lib` 等）被一并误排；修复应复制全部 SDK release libs 或仅显式排除 debug 清单，**不要用宽泛 `d\.lib$`**。
- independent 结论：**IR-26 [P1] OPEN**（C/C+1 Windows full/Inno 缺 uuid.lib 及 27 个 release lib；F-04 Windows 未通过；C+1 非 release-ready；C+2 待 Lead 定）；**IR-27 [P2] OPEN**（F-03/CI clean-PATH 未检出；建议 clean-SDK link smoke 清 `LIB`/`LIBPATH`/VS 环境 + SDK release lib 完整性断言）；**IR-08/F-03 重开 OPEN**；F-04 OPEN；F-01 保持 closed（元数据独立）；C+1 冻结 E 保留为缺陷候选；C/C+1 归档保留；待修复→重打→clean Win11 复测→C+2→9 项/Strict/审计→independent P8。
