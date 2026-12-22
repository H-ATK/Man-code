# 待修专项第 471 轮（修复 AI 新窗口 463–502 第 9 轮）：F-02 余项 —— D61 升级事务化（备份→失败回滚，复制期故障不再毁旧安装）（2026-12-22）

> 修复 AI 新窗口（463–502）第 9 轮；项目 **471**；goal 轮次头 10/40。
> 来源：待修 **F-02 余项**（断电/中断、磁盘不足、权限/只读目录的事务性回滚；上一轮 470 已如实登记「`-Force` 先删旧再复制，复制期故障未回滚」）。
> 范围：`dist/windows/install.ps1`（升级路径备份/回滚）、`dist/windows/install-upgrade-smoke.ps1`（4h 真实故障注入 + B 夹具 z-conflict）、`docs/l7/release-fault-injection-smoke-d61.md`（§3c）；**不碰核心/CI/主线 WIP**。

## 1. 发现的问题（旧代码实测，P0 类）

- 旧 `install.ps1 -Force`：先按旧清单卸载 → 再复制新包；复制期失败（权限/只读/磁盘不足/冲突）时**旧安装已被删、新版未装完**。
- 旧安装器 × 4h 实测：升级失败后 `install-manifest.json` 消失、README/lanc/嵌套载荷变 B、A-only 丢失、B-only 残留 → **A 被毁、混合状态**、无回滚路径（「无法启动/无法回滚」）。

## 2. 修（`dist/windows/install.ps1`；仅升级路径）

1. **先备份**：旧 manifest（已通过 §3b 形状校验）+ 旧清单内仍存在的全部文件 → `%TEMP%\man-upgrade-backup-<guid>`；**备份失败 → 中止且未改任何东西**。
2. 再卸载旧安装、复制新载荷（manifest 驱动）、写新 manifest（原流程不变）。
3. **异常 → 回滚**：删除本次已复制的新文件/新建目录（`$installedDest`/`$dirs` 精确跟踪）→ 从备份恢复旧文件与旧 manifest → 补回旧 PATH 条目（`Add-PathEntry`，幂等无重复）→ 删备份 → `Fail "upgrade failed: …; previous install restored (v<old>)"`（exit 1）。
   - 回滚失败 → `Fail "… AUTOMATIC RESTORE FAILED … Previous files kept at: <backupDir>"`，**保留备份目录**供手工恢复。
4. 成功 → 删备份；`-Uninstall`/新装/升级/回滚既有语义不变；无测试钩子（用真实冲突故障注入）。

## 3. smoke 扩展（`dist/windows/install-upgrade-smoke.ps1`）

- B 夹具新增 `z-conflict.txt`（新根文件，排序靠后）：升级后应存在、回滚后应清除（断言已加）。
- **4h 真实故障注入**：在 `{prefix}\z-conflict.txt` 放一个目录（与 B 新载荷同名冲突）→ `-Force` 升级 B → 复制中途失败 → 断言 exit≠0 + 含 `previous install restored` + **A 原样**（版本 9.9.8/README/lanc/嵌套载荷/A-only/无 B-only/manifest hash/PATH 恰一次）→ 清理冲突目录。

## 4. 验证（本机 `powershell` 5.1；`C:\tmp` 隔离）

| 运行 | 结果 |
|---|---|
| 新安装器 × `install-upgrade-smoke.ps1`（含 4h；1/2/3/4a–4g/5/6 全回归） | **ALL PASS** |
| 新安装器 × 既有 `install-smoke.ps1` | **ALL PASS** |
| 新安装器 × 既有 `install-snapshot.ps1` | **ALL PASS** |
| **旧安装器（`HEAD`）× 新 smoke** | **FAILED（4h）**：无 `previous install restored`；升级失败后 A 被毁（version 空、README/lanc/嵌套载荷变 B、A-only 丢失、B-only 残留） |

- 无 `man-upgrade-backup-*` 残留；升级成功/失败路径均清理备份目录（恢复失败路径保留，供手工）。

## 5. 仍未覆盖（F-02 余项，如实）

- **硬断电/强杀**：无 journal；进程被杀可能停在半途、备份目录可能残留（备份在 `%TEMP%`）；未验（需隔离环境/断电注入）。
- **磁盘不足**：备份先失败 → 中止安全（未改）；备份占旧安装同等空间；复制期磁盘满 → 回滚先删新文件再恢复，若仍不足走「AUTOMATIC RESTORE FAILED + 保留备份」路径（未实测）。
- **Inno 卸载器损坏**、**离线**、**Linux deb/rpm/tar 升级/回滚**、**clean VM**（F-04/环境）未做。
- 口径：**Gate-L 未过、无发布、1.0 未完成**；测试数不变（发布线安装器/文档）。

## 6. 待修清单同步

- **F-02 余项**更新：D61 升级事务化（备份/回滚 + 4h 故障注入）已落；**剩**：硬断电/强杀中断、磁盘不足（回滚路径未实测）、Inno 卸载器损坏、离线、Linux deb/rpm/tar 升级/回滚、clean VM。
- F-03/F-05 余项、F-04、临时目录、§18.8、DAP 长期不动。

## 7. 主线 / 锁 / 清理

- 主线 B4-R6 进行中（以台账为准）；本轮无主线门/锁冲突；提交按 owner 校验取/放；未触碰主线/并行 WIP；临时（`C:\tmp\f02old`、日志、备份目录）已清。
