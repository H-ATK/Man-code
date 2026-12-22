# 待修专项第 478 轮（修复 AI 新窗口 463–502 第 16 轮）：D61 只读/权限失败与回滚失败路径探针（备份保留 + 手工恢复）+ 临时目录复查（2026-12-22）

> 修复 AI 新窗口（463–502）第 16 轮；项目 **478**；goal 轮次头 17/40。
> 来源：待修 **F-02 余项**：权限/只读目录失败与回滚路径（471 起标注「未实测」）。
> 范围：只读探针（不改产品代码）；`docs/l7/release-fault-injection-smoke-d61.md`（§3e）、证据/索引/验收/待修；**不碰核心/CI/主线 WIP**。

## 1. 探针设计（F-02 权限/只读；D61 `install.ps1 -Force`）

- 夹具 A(9.9.8)/B(9.9.9)；`MAN_INSTALL_PATH_KEY` 隔离 PATH 键；prefix 预创建（created_root=false）。
- 装 A（含 `bin\lanc.exe`、`lib\man\llvm\bin\fake-llvm.txt`、`A-only.txt`；写用户文件 `my-notes.txt`）。
- `icacls <prefix> /deny "<user>:(W)"` 拒绝写（实测 `write-probe` 写入被拒：`WRITE_DENIED(ok)`）。
- 运行 `-Force` 升级 B（挂起/结束捕获全部输出）。

## 2. 结果（实测，exit/输出逐字）

- **升级 exit=1**；输出：
  - `upgrade: backed up previous install (8 files) to %TEMP%\man-upgrade-backup-868e5533`
  - `upgrade failed: Access to the path 'bin' is denied.`（复制第一步 `Ensure-Dir $prefix\bin` 被拒）
  - `rolling back to the previous install...`
  - `rollback error: Access to the path '…\prefix\A-only.txt' is denied.`
  - **`error: upgrade failed: Access to the path 'bin' is denied.; AUTOMATIC RESTORE FAILED. Previous files kept at: %TEMP%\man-upgrade-backup-868e5533`**
- **失败后状态**：prefix 无产品文件（`lanc`/`manifest`/`README` 均 False——旧安装已按设计卸载、新复制未开始）；用户文件 `my-notes.txt` 保留；PATH=`C:\Existing`（旧条目已移除、未留悬空）；**备份目录保留**（8 文件）。
- **恢复（操作者修复权限后）**：`icacls <prefix> /remove:d <user>` → 从备份复制 `files\*` + `install-manifest.json` 回 prefix → manifest 9.9.8、`README=A readme`、`lanc=MZ A exe`、**A 文件 hash problems=[]**、无残留 B 文件；补 PATH（旧 manifest path_entries）；`-Uninstall` → exit 0、lanc/manifest 删除、**仅剩用户文件**（`\my-notes.txt`）、PATH=`C:\Existing`。
- 无 `man-upgrade-backup-*` 残留（处理后清理）；无测试 key/temp 残留。

## 3. 结论（如实）

- 只读/权限失败：**fail-closed**（明确错误、exit 1、不静默成功）；**自动回滚在目标仍不可写时必然失败** → 走 `AUTOMATIC RESTORE FAILED; Previous files kept at <backup>` 并**保留备份**；**手工恢复（修权限后）可行**，且不留悬空 PATH、用户文件保留。
- 设计含义：备份在 `%TEMP%`（可写位置），因此权限恢复后可从备份还原；若 `%TEMP%` 与安装根在同一受限卷/环境更坏，则备份也可能不可用（未测）。
- **磁盘不足**：与只读类似会进入「复制失败→回滚可能失败→保留备份」路径，但**"磁盘真满"未实测**（不伪造）；保留为余项。
- **硬杀**：见 477（无自动回滚，备份+手工恢复已验证）；时间点矩阵/断电未做。

## 4. 临时目录复查

- `temp-hygiene.ps1 -MinAgeHours 0.5 -DirsOnly -Force`：matched=10、**targets=0**、DELETED=0；余 10 项均为当日 `*.log/*.txt`（无产品目录残留）；JSON `docs/l6/repair-478-temp-hygiene-2026-12-22.json`。

## 5. 验证汇总 / 边界

- 本轮：只读/权限探针（如上）；临时复查（0 待清）；未改产品代码 → 测试数不变；`install-upgrade-smoke`/`install-smoke`/`install-snapshot` 未改动（477 已 ALL PASS）。
- 边界：WSL 非 clean OS；磁盘不足真实模拟、断电、硬杀矩阵、rpm 装/升/回滚（env-blocked）、离线、clean VM/arm64 未做；F-05/F-03 CI 请求仍待主线/Lead 应用（本轮 release run 510 queued/512 pending，dev-latest 仍 portable 旧 `baee3aba`、无 provenance → 非一致集）；**Gate-L 未过、无发布、1.0 未完成**。

## 6. 待修清单同步

- **F-02 余项**：+ 只读/权限失败与回滚失败路径（478：备份保留 + 手工恢复实测；自动回滚在仍不可写时失败属预期）；**剩**：磁盘不足真实模拟、硬杀时间点矩阵/断电、rpm（env-blocked）、离线、clean VM/arm64。
- F-03/F-05（owner 主线/Lead）、F-04、临时目录余项、§18.8、DAP 长期不动。

## 7. 主线 / 锁 / 清理

- 主线 B4-R9/B4-R10 进行中；本轮无门/锁冲突；提交按 owner 校验取/放；未触碰主线/并行 WIP；`C:\tmp\f02-readonly.ps1`、`f02_ro.log`、`th478.log` 已清；`Man大文件` 只读未改。
