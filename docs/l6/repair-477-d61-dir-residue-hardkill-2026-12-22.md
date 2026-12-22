# 待修专项第 477 轮（修复 AI 新窗口 463–502 第 15 轮）：D61 卸载空中间目录残留修复 + 升级硬杀/手工恢复探针（2026-12-22）

> 修复 AI 新窗口（463–502）第 15 轮；项目 **477**；goal 轮次头 16/40。
> 来源：待修 **F-02 余项**（硬断电/强杀中断、权限/残留）；本轮实测发现 D61 `install.ps1` 卸载残留**空中间目录**（嵌套载荷）。
> 范围：`dist/windows/install.ps1`（`Ensure-Dir` 记录全部新建目录组件）、`dist/windows/install-upgrade-smoke.ps1`（新增「卸载仅剩用户文件/无空产品目录」断言）、`docs/l7/release-fault-injection-smoke-d61.md`（§3d）；**不碰核心/CI/主线 WIP**。

## 1. 发现：D61 卸载残留空中间目录（旧代码实测）

- 现象：`install.ps1` 的 `Ensure-Dir` 用 `New-Item -ItemType Directory -Path $Full -Force` 一次创建缺失祖先（`lib`、`lib\man`、`lib\man\llvm`、…），但 `Record-Dir` **只记录叶子目录**（如 `lib\man\llvm\bin`）；`install-manifest.json` 的 `dirs` 无中间层 → 卸载按 `dirs` 最深先删只删叶子，**留下空中间目录**。
- 旧安装器 × 新 smoke 实测：卸载后残留 `\lib`、`\sub`、`\lib\man`、`\lib\man\llvm`（再加上用户文件 `my-notes.txt`）→ D61「零残留」不成立（真实 full 包会留 `lib`、`lib\man`、`lib\man\llvm`、`lib\man\msvc`、`lib\man\msvc\lib`、`lib\man\msvc\lib\x64` 等空骨架）。
- 旧断言未覆盖（install-upgrade-smoke 只查文件级 "removed"；Inno 有 `[UninstallDelete] dirifempty` 故不受影响）。

## 2. 修（`dist/windows/install.ps1`：`Ensure-Dir`）

- `Ensure-Dir`：创建前沿 `$Full` 向上收集 root 内缺失的各级目录 → `New-Item -Force` → 按路径长度**浅→深**逐一 `Record-Dir`（仍只记录 root 内、`Record-Dir` 跳过 root 自身）。
- manifest `dirs` 因此包含中间层；卸载按最深先 `[IO.Directory]::Delete($full,$false)` 逐层删空目录 → 目录骨架全清；用户文件所在目录不空则保留（不变）。

## 3. smoke 扩展（`dist/windows/install-upgrade-smoke.ps1`）

- 步骤 5 卸载后新增断言：「uninstall leaves only the user file (no empty product dirs)」：`Get-ChildItem -Recurse -Force` 恰为 1 项且为 `my-notes.txt`。

## 4. 硬杀（`-Force` 升级中途被强杀）探针：状态与手工恢复（如实）

- 夹具：A(9.9.8，含 `A-only.txt`、`lib\man\llvm\bin\fake-llvm.txt`) → B(9.9.9，含 `B-only.txt` + **200MB `blob.bin`** 使复制期可被中途强杀)；`Stop-Process -Force`（TerminateProcess，等价硬杀；`catch`/EXIT trap 不会执行）于升级启动 ~2.3s（备份→卸旧→复制 `blob.bin` 期间）。
- **硬杀后状态**（实测）：`install-manifest.json`=缺、`README.md`=缺、`bin\lanc.exe`=**B**、`blob.bin`=存在（部分/完整）、`A-only.txt`=缺、用户文件仍在；**备份目录保留**：`%TEMP%\man-upgrade-backup-<guid>`（8 文件 = 旧 manifest + 旧 A 文件，含 `A-only.txt`）。→ **硬杀不会自动回滚**（471 的备份/回滚靠进程内 catch；TerminateProcess 下不执行）——如实，不宣称硬杀自动恢复。
- **手工恢复（实测可行）**：把备份 `files\*` 复制回 prefix、`install-manifest.json` 覆盖回去 → `README`=A、`bin\lanc.exe`=A、manifest version 9.9.8、**A 文件 hash 全部一致（problems=[]）**；删除 B 残留 `blob.bin`（用户文件保留）；按旧 manifest `path_entries` 补回 PATH 条目；`-Uninstall` → exit 0、lanc/manifest 删除、**仅剩用户文件**（residue 1）、PATH 恢复 `C:\Existing`。
- 局限：恢复是**手工步骤**（需识别 `%TEMP%\man-upgrade-backup-*` 备份惯例）；备份目录在 `%TEMP%`（重启/清理可能丢）；无 journal 自动恢复；未做硬杀「复制开始前/卸载旧后」各时间点矩阵。

## 5. 验证（本机 `powershell` 5.1；`C:\tmp` 隔离）

| 运行 | 结果 |
|---|---|
| 新 `install.ps1` × `install-upgrade-smoke.ps1`（含新残留断言） | **ALL PASS**（`PASS: uninstall leaves only the user file (no empty product dirs)`） |
| 新 `install.ps1` × 既有 `install-smoke.ps1` / `install-snapshot.ps1` | **ALL PASS**（回归） |
| **旧 `install.ps1`（`HEAD`）× 新 smoke** | **FAILED**：`residue after uninstall: \lib, \sub, \my-notes.txt, \lib\man, \lib\man\llvm` |
| 硬杀探针（2300ms；2 次成功命中复制期） | 自动回滚不发生（预期）；备份目录保留；手工恢复 A hash 全对；清理后卸载仅剩用户文件、PATH 恢复 |
| 临时目录复扫（`-MinAgeHours 0.5 -DirsOnly`） | 清 **60 项/3.1MB**（当日门残留目录）→ 余 10 项（文件日志，保留）；JSON `docs/l6/repair-477-temp-hygiene-2026-12-22.json` |

## 6. 边界 / 余项（如实）

- **磁盘不足/只读目录**：复制期回滚路径仍未实测（备份先失败会中止；备份占旧安装同等空间；复制期满时回滚需先删新文件再恢复，若仍不足走 `AUTOMATIC RESTORE FAILED` + 保留备份目录——未实测）。
- **硬杀**：无自动回滚；仅备份目录 + 手工恢复已验证；时间点矩阵/断电未做。
- **rpm** 装/升/回滚仍 ENV_BLOCKED（WSL 无 rpm/pip/sudo；CI 有断言）；**离线**、**clean Linux/Windows VM**、**arm64** 未做。
- 候选 C 未冻结；F-05 CI 请求 `docs/l7/release-ci-hook-request-2026-12-22.md` 待主线/Lead 应用（本轮 release run 510/511 进行中/待跑，dev-latest 仍无新 portable/provenance）。
- 口径：**Gate-L 未过、无发布、1.0 未完成**；测试数不变（发布线安装器/文档）。

## 7. 待修清单同步

- **F-02 余项**：+ 空中间目录残留修复（477）+ 硬杀手工恢复探针（477）；**剩**：磁盘不足/只读回滚（未实测）、rpm（env-blocked）、离线、clean VM/arm64。
- 临时目录卫生余项：+477 复扫（60 项/3.1MB；当日目录清空、仅余日志文件）。
- F-03/F-05/F-04/§18.8/DAP 长期不动。

## 8. 主线 / 锁 / 清理

- 主线 B4-R9/B4-R10 进行中（以 HANDOFF/台账为准）；本轮提交前确认无门/锁；按 owner 校验取/放；未触碰主线/并行 WIP；`C:\tmp\old-install2.ps1`、`f02-hardkill.ps1`、`upg477*.log`、备份目录已清；`Man大文件` 只读未改。
