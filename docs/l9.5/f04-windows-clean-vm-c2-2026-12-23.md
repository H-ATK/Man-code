# F-04 Windows clean VM 复测（C+2 / E2=`be292d70`；Lead，2026-12-23）

> **结论：C+2 在 clean Win11 上 full/Inno `lanc build hello` PASS、hello.exe 运行 exit 0、doctor 0/0、Inno 安装/卸载 exit 0 零残留、离线通过**；IR-26 的 Windows 复测项由本证据满足。**F-03/F-04 仍 OPEN**（余项：Windows 升级/回滚/持久 clean Windows/Inno 内部、C+2 clean Linux VM、RHEL/Rocky、arm64、物理；Fedora C 28/0、C+1 clean Linux VM 59/0 由 verify）。**不是 Gate-L/1.0/发布声明**；C+2 待 verify 审计 + independent P8；F-01 保持 CLOSED_BY_REVIEW（元数据独立）。

## 环境/资产

- Hyper-V **Gen1 BIOS VM `Man-F04-Win11-BIOS`**（8GB/4vCPU/100GB `win11-bios.vhdx`；Windows 11 Enterprise LTSC 2024 Evaluation build 26100；本地管理员 `man`；用户手动安装）。
- 本 VM 为 F-04 C+1 测试同一台 clean Win11；**测试前已清 C+1/预测试残留**（`Desktop\ManTest`、`Desktop\ManFix`、`AppData\Local\Man` 等；`Program Files` 无 Man；桌面空；无 Man 安装；`desktopBefore` 仅本轮新建的 `ManC2`）；**无 Hyper-V checkpoint**（`Checkpoint-VM` 因 junction 存储拒绝访问 0x80070005 失败，已如实记录；非全新 OS 重装，VM 限制）。
- C+2 资产（release `51250121568` success；head E2=`be292d70`；归档 `Man大文件\candidate-c2-be292d70`；source F2b=`dee27428`）拷入 guest `C:\Users\man\Desktop\ManC2`：
  - full zip `2bf9c95a150dca22a77ac14974dc5bf5be1a5f71bdeaf14daa45a43d7bd6f970`（149.91MB）
  - portable `a40e4a18beacee4d38789472486308ca4a2cf41f087a822c8fe2ce8daeafcc16`（1.75MB）
  - Inno `faef1cec0533ab40089c81ce508b1263c64da715384d10ae044a5e09578632b8`（87.03MB）
  - 归档 deb `a1bf8ec8…`/rpm `d57859f5…`（本轮 Windows 未用）
  - provenance：commit E2=`be292d70…`；sums_ok=true；is_signed=false；is_release=false；run=51250121568
  - SHA256SUMS 全 match=True（verify 归档器 C2_DOWNLOAD_DONE）
- **离线**：测试期间 `Ethernet` 禁用（`offline: disabled`）；PowerShell Direct 经 VMBus 不受影响；结束时恢复网卡（`net_after` 空输出，未作通过断言）。
- 原始结果：`Man大文件\f04-windows\f04-win-c2test.log`（Lead 运行；guest 输出有编码乱码，关键退出码/文本可读）。

## 实测结果（C+2 正式资产）

| 测试 | 结果 |
|---|---|
| full：`--version` | exit 0；`lanc 0.1.0 (commit be292d707f52b8bc54568d8424d517691de4a24ac1e49927df1992e77d01c250)` + **LLVM 23.1.7** + host x86_64-pc-windows-msvc |
| full：`doctor` | exit 0；**0 errors, 0 warnings** |
| full：`new hello` / `--check` | exit 0 / exit 0 |
| full：`build` | **exit 0**；`target\hello.exe` 存在；**运行 exit 0** |
| Inno：静默安装 | `/VERYSILENT …` **exit 0**；prefix 存在 |
| Inno：`--version`/`doctor` | exit 0，commit E2 + LLVM 23.1.7；**0 errors, 0 warnings** |
| Inno：`new`/`--check`/`build`/运行 | exit 0 / exit 0 / **exit 0**；`hello.exe` 存在且**运行 exit 0** |
| Inno：卸载 | `unins000.exe /VERYSILENT` **exit 0**；prefix **不存在**；residue 空（零残留） |
| portable（slim） | `--version`=E2；LLVM 未找到；doctor exit 1（clean VM 无系统 LLVM；**slim 预期限制**，不据此判产品缺陷） |
| 离线 | 全程 `Ethernet=Disabled`；结束后恢复 |
| 升级/回滚、持久 clean Windows、Inno 内部 | **未做**（F-04 余项） |

## 与 C+1 缺陷对比

- C+1（E=`6881e9a3`）clean Win11：full/Inno `doctor` 0/0、new/check、Inno 安装/卸载零残留通过，但 **`lanc build hello` FAIL：`lld-link: error: could not open 'uuid.lib'`**（Lead F-04 首测；`docs/l9.5/f04-windows-clean-vm-lead-2026-12-23.md`）。
- C+2（E2=`be292d70`，含 repair 482/483：`package.ps1` 显式 debug 清单→um 454；`requiredLibs`；clean-SDK smoke `-RequireAll28`）clean Win11：**build/hello PASS**（本记录）；修复 AI fix-482 预测试（lanc=E 重建资产）亦 PASS；C+2 windows-full release job success。
- 结论：**IR-26 的 C+2 clean Win11 `uuid.lib` 复测项满足**；IR-26/IR-27 最终关闭待 verify 审计 + independent P8；F-03/F-04 余项不关。

## 边界/待办

- **F-03/F-04/F-02 仍 OPEN**：Windows 升级/回滚/持久/Inno 内部、C+2 clean Linux VM、RHEL/Rocky、arm64、物理（FB 真机 ENV_BLOCKED）；C+1 clean VM 59/0/2 NOTE、Fedora C 28/0、C 历史无 SBOM 保留；H3-overnight；29 FI；P0；GAP-25/GL-11；1.0 其余线。
- C+2 release `51250121568`/9 项归档/clean Win11 本记录；verify C+2 审计（Strict/audit-packages/SBOM/WSL rpm/clean-SDK inventory `-RequireAll28`/9 项/provenance/EV/readiness）与 independent **P8** 收口；C+2 冻结/关闭意见由 Lead/用户定；C/C+1 归档保留为缺陷证据；B5 不入 C+2。
- **Gate-L NOT PASSED；1.0 未完成；无发布；P0 不 waiver；L2；VM≠真机；不写 C+2 release-ready/F-04 通过**。
