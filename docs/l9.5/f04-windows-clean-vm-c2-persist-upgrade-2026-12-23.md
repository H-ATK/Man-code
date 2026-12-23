# F-04 Windows 余项：clean Win11 持久重启 + 真实包升级/回滚（C+2，Lead 2026-12-23）

> **结论：C+2 在 clean Win11 上：① Inno 安装→重启→仍可 `--version`=E2+LLVM 23.1.7、`doctor` 0/0、`new/--check/build/hello` 运行、卸载零残留（持久 PASS）；② 真实包升级/回滚 fix-482（commit E，预 C+2 验证构建）↔ C+2（E2）：A→B→A 安装 exit0、commit E→E2→E、doctor 0/0、build/hello 均 PASS、外部用户数据保留、卸载 exit0/零残留（PASS）。** F-04 仍 OPEN（余项见下）；F-03/F-02 仍 OPEN；不是 Gate-L/1.0/发布声明；C+2 非 release-ready。

## 环境/资产

- 同一 **clean Win11 LTSC Eval build 26100** Hyper-V Gen1 BIOS VM（`Man-F04-Win11-BIOS`；8GB/4vCPU/100GB；本地管理员 `man`；无 checkpoint 限制；VM≠真机）；测试期间离线（`Ethernet` disabled；PowerShell Direct 经 VMBus）。
- C+2 资产（E2=`be292d70`；归档 `Man大文件\candidate-c2-be292d70`）：Inno `faef1cec…`（87.03MB）；full `2bf9c95a…`。
- fix-482 资产（repair 482 验证构建；`Man大文件\f04-fix-482`；lanc=E=`6881e9a3`；package 修复；同版本 0.1.0；**预 C+2、非候选**）：Inno `727173d5…`（91,177,324B）。
- 原始日志：`Man大文件\f04-windows\f04-win-persist2.log`、`f04-win-upgrade.log`、`f04-win-doctor-userfile.log`；guest 输出有编码乱码，关键退出码/文本可读。

## 1. 持久重启（C+2 Inno 安装 → 重启 → 复验 → 卸载）

- 初始尝试 `f04-win-persist.ps1`：安装 exit0、version=E2；`Restart-Computer` 后脚本自身 post-reboot `Push-Location ...\Persist\work\hello` 因目录不存在报错（**脚本 bug / 非产品失败**），记为 `RECONNECT_FAILED`；未据此判通过。
- 重跑 `f04-win-persist2.ps1`（同一 VM，不重启）：guest `LastBoot=2026-12-23 13:15:08`；验证时 uptime 6.4min（**确已重启**）：
  - prefix 存在；`--version`=`commit be292d70…` + LLVM 23.1.7；`doctor` **0 errors, 0 warnings**；
  - `new hello` exit0；`--check` exit0；`build` exit0 → `hello.exe` 存在且运行 exit0；
  - 卸载 exit0；prefix 删除；residue 空（零残留）；离线。
- 结论：**C+2 Inno 安装在重启后仍可用，编译/运行正常，卸载零残留**（持久 clean Windows PASS）。

## 2. 真实包升级/回滚（clean Win11，离线）

- 序列：**A = fix-482 Inno（commit E；package 修复；预 C+2 验证构建）→ B = C+2 Inno（commit E2）→ A2 = 回滚 fix-482（commit E）**；三者同版本 0.1.0、同 AppId、同 Inno 包结构；**非版本号升级**（版本号升级/降级见 F-02 `inno-upgrade-smoke` fixtures 0.1.0↔0.1.1；C+1/C 回滚未测，C+1/C 为缺陷候选/历史）。
- 结果（`f04-win-upgrade.log`；13:28:56–13:33:46；离线）：
  - A install exit0；`--version` commit **E** + LLVM 23.1.7；doctor **0/0**；build exit0、hello 运行 exit0；外部 `user-data.txt` 在；
  - B upgrade exit0；commit **E2** + LLVM 23.1.7；doctor **0/0**；build/hello PASS；外部用户数据保留；
  - A2 rollback exit0；commit **E** + LLVM 23.1.7；doctor **0/0**；build/hello PASS；外部用户数据保留；
  - uninstall exit0；prefix **不存在**；residue 空（零残留）；离线。
- **D16 额外文件观察**：首次升级测试把 `my-notes.txt` 放在安装根（prefix）内，`doctor` 报 **1 error：D16 E-DOCTOR-MANIFEST「便携包内容与 manifest 不一致：my-notes.txt（未列入 manifest 的额外文件）」**；`f04-win-doctor-userfile.log` 证实安装根存在未列入 manifest 文件即触发 D16；**非产品构建缺陷**（D16 设计如此，manifest 完整性严格），C+2 干净安装/持久/升级外部用户数据场景 doctor 0/0；测试改为外部用户数据后 0/0。**用户文件不应放安装根**；F-02 Inno smoke 的“安装根用户文件保留”场景不因此判 doctor 通过（记录为限制/观察，交 verify/independent 判断是否需文档/测试补充）。

## 3. F-04 余项（仍 OPEN）

- C+2 clean Linux VM（verify；C+1 clean VM 59/0/2 NOTE 已有）；RHEL/Rocky clean VM（Fedora 43 C 28/0 已有）；arm64（CI arm test 有，clean arm VM 无）；物理/真机（ENV_BLOCKED）；**Inno 内部未读**（限制）；Windows 升级/回滚已补真实包（fix-482↔C+2，同版本；版本号升级/回滚 F-02 fixtures；C+1/C 回滚不测）；硬断电/磁盘满（F-02 余项）；clean Win11 同 VM/无 checkpoint；C+2 clean VM 未跑。
- **F-04/F-03/F-02 保持 OPEN**；F-01 保持 closed（元数据）；IR-26/27/25 closed；IR-28 open；C+2 冻结 E2；C/C+1 归档保留；B5 不入 C+2；Gate-L NOT PASSED；1.0 未完成；无发布；P0 不 waiver；L2。
