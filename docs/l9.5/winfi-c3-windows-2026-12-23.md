# Windows clean Win11 FI / C+3 资产复测（Lead；2026-12-23 20:1x–20:2x）

> **范围**：Lead 用 user 提供的 VM/PS Direct 窗口，在 `Man-F04-Win11-BIOS`（Windows 11 Enterprise LTSC Evaluation 26100；用户 `desktop-a0rk64t\man`，非管理员用户态）跑 **C+3 Windows 资产**与 Windows FI 项（B01/B02/B03/B05/B08/B09/D01/D03/D04/E03 中可自动化部分），并补 **IR-35** 的“C+3 Windows 新 hash 未 clean Win11 复测”边界。
> **限定**：同一 Win11 VM（脚本先清理 baseline，非全新快照）；**网络未禁用（Ethernet Up）、未抓包**；未做交互双击/UAC 提示、0.1.1 版本夹具、Windows 回滚失败、中断、DLL/CRT/入口注入；**不能写 29/29、F-04 全过、F-03/F-02 关闭、C+3 release-ready/发布**。

## 1. 资产

- **C+3 归档**：`Man大文件\candidate-c3-9b504a93`；E4 `9b504a93`；tar `dc6e629c…`；**交付 install.sh `38645def…`**（共享/本地重打 D116；非 GHA；run_id=local；未上 dev-latest）。
- **C+2（升级/回滚基线）**：`candidate-c2-be292d70`；Inno `ManLang-Setup-0.1.0-x64.exe`（`be292d70`；旧 install.sh 不参与 Windows）。
- 复制到 guest `C:\Users\man\Desktop\WinFI-C3`：C+3 full/portable/Inno/install.sh/sums/provenance + C+2 Inno（C2/C3 改名区分；首跑发现 `Copy-Item -ToSession` 目标目录会保留原名→修正为显式目标文件名）。

## 2. 结果（raw：`winfi-c3-windows-result-2026-12-23.json`、`winfi-c3-windows-extra-result-2026-12-23.json`、两份 `.log`）

| 项 | 结果 | 说明/限定 |
|---|---|---|
| **C+3 full zip** | **PASS** | `--version` = `lanc 0.1.0 (commit 9b504a93…E4)` + LLVM 23.1.7 + host x86_64-pc-windows-msvc；`doctor` exit 0/0 errors；`new`/`--check`/`build`/`hello.exe` exit 0 |
| **C+3 portable zip** | **PASS（slim 预期）** | `--version` = E4；`doctor` exit 1 / 3 errors（无 bundled LLVM/LLD；slim 预期可行动错误） |
| **C+3 Inno 安装** | **PASS** | silent `/VERYSILENT` 用户态 `man` exit 0；PASS 安装后 `--version`=E4、doctor 0/0、hello exit 0 |
| **C+2→C+3 Inno 升级** | **PASS（同版本载荷）** | C+2 fresh→C+3 over：exit 0；version C+2→**E4**；doctor 0/0；Start Menu/Uninstall 项正常 |
| **C+3→C+2 Inno 回滚** | **PASS（同版本载荷）** | C+3→C+2 over：exit 0；version **E2**；doctor 0/0；再 C+2→C+3：exit 0；version E4；doctor 0/0 |
| **B01 交互双击/UAC** | **PARTIAL** | 非管理员用户态 silent per-user 安装 exit 0（无需提权）；**交互双击/UAC 提示未自动化**；不写“已验交互 UAC” |
| **B02/B03 版本号夹具** | **PARTIAL** | **0.1.0↔0.1.1 夹具未构建/未跑**；已验 **同版本 C+2↔C+3 载荷升级/回滚**；不写版本号升级/降级通过 |
| **B05 卸载零残留/PATH/重装** | **PASS** | 卸载 exit 0、prefix 不存在、residue=[]；**HKCU PATH 恢复**（安装加 `…\Programs\Man\bin`，卸载移除）；Start Menu/Uninstall 注册项清除；重装/再卸载正常 |
| **B08 权限/只读/磁盘不足** | **PASS（有限）** | 用**文件占位 `%LOCALAPPDATA%\Programs\Man`** 阻塞 prefix：Inno exit **4**；仅 blocker 文件、无半装（prefix_lanc=false）；移除后 clean；**非真磁盘满/ACL/只读注入** |
| **B09 卸载器缺失** | **PASS（缺失→重装修复）** | 重命名 `unins000.exe` 后重装 C+3 → uninstaller 恢复、version E4、doctor 0/0；卸载 exit 0、零残留；**损坏 uninstaller 未注入** |
| **D01 Windows 回滚失败** | **未跑（OPEN）** | 仅 C+2↔C+3 正常升级/回滚；旧资产缺失/损坏/不兼容回滚失败路径未注入；Linux 由 verify 覆盖 |
| **D03 已装 manifest 损坏** | **PASS（安全卸载）+ 观察** | 破坏 `install-manifest.json` 后 `--version`/`doctor` 仍 rc0（**未告警/未检出**——观察/限制）；Inno 卸载 exit 0、零残留、PATH/Start Menu/注册项恢复；恢复 manifest 后正常 |
| **D04 PATH/菜单/卸载项** | **PASS（安装/升级/回滚/卸载后）** | 安装加 HKCU PATH/Start Menu/Uninstall 项；升级/回滚后无重复（Start Menu=1 组、reg=1）；卸载清除 PATH/菜单/注册项；**未核对注册表全部子键/PATH 顺序逐字节** |
| **E03 缺件** | **PARTIAL** | full 缺 LLVM（备份/移走 `lib\man\llvm`）：`--version` rc0 显示“LLVM 未找到”，`doctor` rc1/4 errors（可行动）；portable slim 医生 3 errors；**DLL/CRT/入口损坏未注入** |
| **B04 Windows 中断** | 未跑 | 用户本轮列表未含 B04；Linux 早期/后期中断由 verify 覆盖；Windows 中断/快照恢复仍待 |
| **B10 外部数据** | 未复跑 | 既有 F-04 clean Win11/C+2 证据；本轮未重复；不写成“本轮通过” |
| **clean baseline** | 脚本清理后 prefix=false/PATH 无 Man/Start Menu 无 Man/Uninstall 无 Man；**同一 VM，非全新快照** | 末尾 final 同 clean |

## 3. IR-35 更新

- **已补**：C+3 **Windows 新 hash**（E4）在 clean Win11（同一 VM 清理）上完成 **Inno/full/portable + C+2↔C+3 升级/回滚 + 卸载/重装 + B05/B08/B09/D03/D04/E03（部分）**。
- **仍 OPEN（IR-35 不关闭）**：非 GHA/本地重打、同机 Windows+WSL2、Linux musl 交叉+C+2 LLVM、clean-SDK RunHello env 代理、full zip 反斜杠；**C+3 Rocky/RHEL/Fedora 未复测**；本轮 **非全新快照、在线（未禁网/未抓包）**；B02/B03 版本夹具、B04 中断、D01 Windows 回滚失败、E03 DLL/CRT/入口注入、B01 交互 UAC 未做；F-04/F-03 **不因此关闭**。
- **对 C+3 冻结的影响**：作为候选冻结的补充证据；**不改变 C+3 非 release-ready/未发布**；F-02/F-03 仍 OPEN；H3 22:00；29 FI 17/12/0/0（E02 待 H3；Windows FI 本批补入待 verify 归并）。
- **证据**：本文件、`winfi-c3-windows-result-2026-12-23.json`、`winfi-c3-windows-extra-result-2026-12-23.json`、`winfi-c3-windows-2026-12-23.log.txt`、`winfi-c3-windows-extra-2026-12-23.log.txt`；脚本 `C:\ManVM\winfi-c3.ps1`/`winfi-c3-extra.ps1`（host 临时；可复跑）。verify 复核 raw；不写通过/发布；P0 不 waiver；L2。

