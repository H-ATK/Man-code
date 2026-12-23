# 29 例 FI — Linux clean VM 子集（FI-B04/B06/B08/B09/B10/C01/C02/C04/D01/D02/D03/D04/E03/E04 + FI-B07 dnf）执行结果（C+2 冻结 E2=`be292d70`；verify-release；2026-12-23）

> 角色：并行 AI-2 `verify-release`（task-14）。Lead 恢复指示（16:15）：29 例 FI 计划 + 先跑可执行项（与 F-02 断电/磁盘满配合）；不默认 waiver、P0 不 waiver；不写通过。环境：Ubuntu 24.04.5 cloud clean VM（QEMU TCG；`-nic none` 离线；fresh overlay；VM；C+2 资产 E2 + C+1 回滚基线）。证据：`verify-fi-linux-vm-2026-12-23.json` + `verify-fi-linux-vm-offline-serial-2026-12-23.txt`（第一轮）+ `verify-fi-linux-vm-fix-corrected-raw-2026-12-23.txt`（修正重测）+ `verify-fi-b04-hardpower-boot1-2026-12-23.txt`（硬断电前串口）+ `verify-fi-b07-rocky10-dnf-2026-12-23.{md,json}` + raw。计划：`verify-29fi-execution-plan-2026-12-23.*`；A 组：`verify-fi-a-group-2026-12-23.{md,json}`。**F-04 带限制关闭待 independent/Lead；F-03 OPEN；C+2 非 release-ready/未发布；不写 29 例整体通过。**

## 1. 硬断电（FI-B04；安装中强杀 QEMU）

- 安装后台启动（`sh install.sh --prefix /opt/man-hp`）→ 收到 `HP_LAUNCHED` 后约 **2s** 强杀 QEMU 进程（硬断电；非 ACPI 优雅关机；`verify-fi-b04-hardpower-boot1-2026-12-23.txt`）。
- 重启同 overlay 离线检查：**`hp_file_count=0` / `hp_manifest=absent` / `hp_bin_lanc=absent`**（强杀早于文件落地；无半装）。
- 恢复：`--force` rc=0（视为 fresh）→ 重装 rc=0 → `lanc --version`=**E2+LLVM 23.1.7**、doctor **0/0**；写入用户文件→卸载 rc=0、**RESIDUE=no**、**用户文件保留**。
- **判定：PASS（早期硬断电；恢复 clean）**；**限制**：强杀点约 2s（未形成半装），**未覆盖安装后期（文件复制/写 manifest 中）中断**；Windows 中断待 Lead/用户。

## 2. 安装/升级/回滚/数据（B06/B10/C01/C02/E04/D02/D04/B09）

- **B10/D02/E04**（1) 段）：C+1 基线（version C+1 / doctor 0/0）→ C+2 `--force`（version **E2+LLVM** / doctor 0/0）→ 回滚 C+1（version C+1 / doctor 0/0 / `lanc new hello` exit0）；**工程 3 文件 sha256 在升级后、回滚后逐字节一致**；prefix 内用户文件保留。
- **C01/C02**：离线 `-nic none`（`NET ifaces: lo` only）下安装/version/doctor/new 可用；无自动更新等待；Linux hello build 受 TCG 环境限制（release linux-full / clean Win11 覆盖）；`target add --file` 未演练（FI-C01 记 PARTIAL）。
- **D04**（Linux `--modify-path`）：安装/升级/回滚后 `# >>> man-lang >>>` 标记均为 **1**（无重复）；卸载后 **0**；prefix 清除。Windows 升级/回滚后 PATH/菜单快照待 Lead/用户。
- **B09**：重复卸载 no-op（exit0/exit0）；卸载后重装 rc0 + doctor 0/0；最终卸载零残留。Windows 卸载器缺失/损坏 clean VM 待 Lead/用户（runner 4i 已覆盖损坏→失败/重装恢复）。
- **B06**：本轮 tar 链 + 既有 **C+2 clean Linux VM 59/0/2**（tar/deb/升级/回滚/SBOM/零残留）+ **Rocky 10.3 33/0/1**（原生 rpm）；**FI-B07（新）：Rocky 10.3 dnf**——`SELinux=Enforcing`、`dnf 4.20.0`、离线本地 rpm `dnf install` rc0、E2+LLVM、doctor 0/0、SBOM 两路径、用户文件保留、`dnf remove` rc0、**零残留**、**AVC=0** → PASS（`verify-fi-b07-rocky10-dnf-*`；RHEL 10 等效）。

## 3. 故障/损坏注入（D03/C04/D01/B08）——含真实 gap

- **FI-D03（manifest 损坏）PASS**：破坏 `install-manifest.json` → `--uninstall` **拒绝 exit1**（"corrupt or not a Man install manifest; refusing to guess or delete anything"），`bin/lanc`/`lib/man` 未删；`--force` 亦拒绝；恢复 manifest 后 `--uninstall` exit0、零残留、用户文件保留。
- **FI-C04/E03（缺 bundled LLVM）PASS（修正后）**：实际 LLVM 路径 `<prefix>/lib/man/lib/man/llvm`（嵌套布局；见 §5）；移动后 `lanc --version` 显示 **LLVM 未找到**（非 23.1.7 正常输出）；doctor **rc=1 / 4 errors**（D4 + D16 manifest 缺 clang/ld.lld/llvm-as 等；可行动错误）；**`--check src/main.man` rc=0 仍可用**；恢复 LLVM → doctor 0/0。Windows portable slim 缺 LLVM→doctor 预期错误（Lead）。
- **FI-D01（回滚失败/旧资产损坏）PARTIAL + GAP**：
  1. **旧 tar 截断** → 解包 exit2；C+2 仍安装/可用、doctor 0/0（fail-safe）；
  2. **旧包 payload 损坏（`bin/lanc` 截为 0 字节）→ 真实 gap**：`install.sh --force` **rc=0 照装**（无 payload 完整性/自检）；随后 `lanc --version` **无输出且 rc=0**（bash 对 0 字节可执行回退）、`doctor` rc=0 无输出 → **静默损坏安装（非 fail-closed）**；**恢复**：用有效 C+1 包 `--force` → rc0/C+1/doctor 0/0（实测）；→ **FI-FIND-01**（交 Lead/P8 定级；F-02 余项；非数据损坏；不在本线改 dist）；
  3. **备份阶段冲突**（`<prefix>/lib/man/README.md` 置为目录）→ `error: cannot back up lib/man/README.md; upgrade aborted, nothing changed` **rc1**；C+1 原样（version C+1、LLVM；doctor 仅因冲突目录 1 error）；移除冲突+重装 C+2 → E2/doctor 0/0 → **fail-safe PASS**。
- **FI-B08（权限/只读/磁盘满）PARTIAL + GAP**：
  - 非 root 写只读目标：`mkdir: Permission denied` / `error: cannot create /opt/ro/man` **rc1**，无 lanc → **PASS**；
  - 220MB loop 磁盘满：`cp: error writing ... No space left on device`，安装 **rc1**、错误明确；但**留下半装**（`bin/`、`lib/`、`LICENSE`、`README.md`、`manifest.json`；**无 install-manifest.json**）；`--uninstall` rc1 与 `--force` rc1 均拒绝（"no install-manifest.json / existing install has no install-manifest.json; refusing to guess. Remove manually..."）；恢复=**手工 `rm -rf`**（message 给出路径）→ **FI-FIND-02**（gap：fresh install 无自动回滚/半装清理；非数据损坏；交 Lead/P8；Windows 权限/磁盘满待 Lead/用户）。

## 4. 第一轮 4 FAIL 说明（脚本 bug；非产品缺陷；fix 轮修正）

第一轮 49 PASS/4 FAIL：①C04 版本 grep（脚本 mv 错路径 `<prefix>/lib/man/llvm`，实际 `<prefix>/lib/man/lib/man/llvm`）；②C04 doctor（同上，LLVM 未移走）；③C04 `--check` cwd 错（应在 `hello/` 内）；④D01/4c 冲突目录建在 `<prefix>/README.md`（实际 README 在 `lib/man/`）→ 未触发冲突、升级成功故 C+1 断言失败。fix 轮（`verify-fi-linux-vm-fix-corrected-raw-2026-12-23.txt`）修正后：C04 三项 + 4c 均按预期；**原始 raw 保留如实**。**不把脚本 bug 写成产品缺陷/通过。**

## 5. 发现（交 Lead/P8；不写通过）

| 发现 | 案例 | 级别 | 摘要 | 恢复/处置 |
|---|---|---|---|---|
| **FI-FIND-01** | FI-D01 | **阻断/P1-or-P0-candidate 待 independent P10 定级（Lead `c2ba40e0`；不写“非 P0”轻放）** | `install.sh` 升级/回滚**不校验 payload 完整性**：解包后旧包内 `bin/lanc` 截断为 0 字节仍 `--force` rc=0 安装；随后 `lanc --version` 无输出 rc=0（bash ENOEXEC 回退）、`doctor` rc=0 无输出 → 静默损坏安装 | 有效包 `--force` 重装恢复（实测）；tar 级损坏已在解包捕获；**待修已登记（repair owner；F-02/F-03）；修复后 clean VM 复测（截断 payload 拒绝/恢复/无静默损坏）** |
| **FI-FIND-02** | FI-B08 | **F-02 待修（Lead `c2ba40e0`；已登记；repair owner）** | Linux fresh install 磁盘满：ENOSPC rc1，但留半装（无 manifest）；`--uninstall`/`--force` 均拒绝并要求手工 `rm -rf` | 手工清理（错误消息给出路径）→ 重装；**待修：fresh 失败清理/事务化/半装可安全卸载或显式修复；修复后 clean VM 复测（ENOSPC 半装清理/安全卸载）** |
| **FI-FIND-03** | FI-B04 | 限制 | 硬断电强杀点约 2s（安装早期）→ 无半装；恢复 clean；**未覆盖安装后期中断** | 后期中断/Windows 中断余项（Lead/用户/排期） |
| **FI-FIND-04** | FI-D01/4c | 说明 | 备份阶段冲突→“nothing changed” rc1（fail-safe）；copy 阶段失败自动回滚由 repair 474 `newdir`+478 只读/权限 runner smoke 覆盖；真实同清单资产冲突会先在 backup 阶段失败 | runner 证据不等价 clean VM；Windows 回滚失败路径待 Lead/用户 |
| — | FI-B04/B08 | 观察 | Linux install 布局 `<prefix>/lib/man/lib/man/llvm`（嵌套）；`bin/lanc` 为 symlink；doctor [ok] D4；与 C+2 clean VM 一致 | 非缺陷；如实记录路径（文档化建议） |

## 6. 状态/边界

- **本轮执行**：A 组 7/7 PASS（检测；`verify-fi-a-group`）；Linux 子集 49 PASS（+ fix 修正；含启动 B04/B06/B10/C04/D01/D02/D03/D04/E03/E04）；**FI-B07 PASS**（Rocky 10 dnf/SELinux）；Lead clean Win11 既有证据映射（B01/B02/B03/B05/B10/E03/E04 部分/同版本）。**2 个 gap（D01 payload 完整性、B08 半装）交 Lead/P8；非 29 例通过。**
- **未执行/部分（不默认 waiver、P0 不 waiver）**：Windows clean VM 注入（B01 交互 UAC、B02/B03 版本夹具、B04/B05/B08/B09/D01/D03/D04/E03 Windows 侧）→ Lead/用户；**E01/E02 P0**（候选 commit conformance/差分/探针；H3 8h 今晚 22:00 Lead 后台）→ 主线/Lead；**C03** 运行时抓包 → 窗口/签；物理/arm64/真实断电 → ENV_BLOCKED/用户签；Inno 内部 → 限制。
- **Lead 处置（`c2ba40e0`）**：FI-FIND-01 **阻断/P1-or-P0-candidate 待 independent P10 定级**（不写“非 P0”轻放）；FI-FIND-02 **F-02**；待修已登记（repair owner；修复后 clean VM 复测）；F-04 记录 §1.4 更新为“Linux 子集已做（含 gaps）；Windows/物理/安装后期未做”。
- **F-04 = CLOSED_WITH_LIMITATIONS**（用户签核 + independent P9 `8c4550f3`；**非全过**）；**F-03 保持 OPEN**；F-02/H3/29 FI/P0 保持 OPEN；F-01 closed（元数据）；IR-26/27/25 closed；IR-28 open；IR-29/30（P9 新）；C+2 冻结 E2、非 release-ready/未发布；C/C+1/C+2 归档不动；B5 不入；**不写通过**。
- **待命/下一可执行**：repair 修复交付后 clean VM 复测 FI-FIND-01/02；Linux 安装后期中断补测（可选/排期）；C03 抓包窗口；Windows clean VM FI 批次（Lead/用户）；E01/E02 P0（主线/H3 22:00）；不改 C+2/归档；不默认 waiver；P0 不 waiver。
