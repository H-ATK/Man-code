# 待修专项第 479 轮（修复 AI 新窗口 463–502 第 17 轮）：D61 升级硬杀时间点矩阵（5 个状态）+ 临时复查（2026-12-22）

> 修复 AI 新窗口（463–502）第 17 轮；项目 **479**；goal 轮次头 18/40。
> 来源：待修 **F-02 余项**：硬杀/中断时间点矩阵（477 仅探了复制中期；478 探只读/权限）；不改产品代码。
> 范围：探针（`%TEMP%` 隔离）；`docs/l7/release-fault-injection-smoke-d61.md` §3f、证据/索引/验收/待修；**不碰核心/CI/主线 WIP**。

## 1. 矩阵设计

- 夹具 A(9.9.8，7 文件：`bin\lanc.exe`、`README.md`、`mans.toml`、`LICENSE`、`mans.lock`、`lib\man\llvm\bin\fake-llvm.txt`、`A-only.txt`) / B(9.9.9，8 文件：A 集合换成 `B-only.txt` + **200MB `blob.bin`**，复制期足够长)。
- 每个 offset：新 prefix → `install.ps1 -ModifyPath`（A）→ 写用户文件 → 启 `-Force` 升级 B → 到点 `Stop-Process -Force`（若仍运行）→ 等 600ms → 记录状态/备份目录/PATH → 清理。offset = 700 / 1300 / 2300 / 2600 / 5000 ms。

## 2. 结果（实测；探针 `probe_exit=0`）

| kill@ | 被杀 | manifest 版本 | README | lanc | A-only | B-only/blob | 用户文件 | 新备份目录 | PATH | 解读 |
|---|---|---|---|---|---|---|---|---|---|---|
| 700ms | 是 | 9.9.8 | A | A | 在 | 无 | 在 | 0 | 含 prefix\bin | 启动/preflight 期：**旧安装完好**（尚未触碰） |
| 1300ms | 是 | 9.9.8 | A | A | 在 | 无 | 在 | 0 | 含 prefix\bin | 仍在 preflight（200MB blob 哈希）：**旧安装完好** |
| 2300ms | 是 | 9.9.8 | A | A | 在 | 无 | 在 | **1** | `C:\Existing`（**bin 条目已被移除**） | 备份完成、**旧卸载进行中**（PATH 已移除、文件/manifest 尚未删）被杀：A 文件完好但 PATH 条目缺失；备份在 |
| 2600ms | 是 | 9.9.8 | A | A | 在 | 无 | 在 | **1** | 含 prefix\bin | 备份完成、卸载开始前被杀：**A 完好 + 多余备份目录**（可删） |
| 5000ms | 否（已退出） | **9.9.9** | B | B | 无 | B-only+blob 在 | 在 | 0 | 含 prefix\bin | 升级已完成：B 完整、备份已清 |

- 5 个采样点覆盖：**未触碰**（700/1300）→ **已备份/卸载中**（2300/2600）→ **复制中/半装**（477 的 2300ms 命中；时序随机器波动）→ **已完成**（5000）。
- 共同点：**用户文件始终保留**；已完成时备份自动清除；硬杀**不会自动回滚**（catch/EXIT trap 不执行），但备份目录在需要时保留（`%TEMP%\man-upgrade-backup-*`），可手工恢复（477 已验证）。
- **2300ms 状态提示**：旧卸载**先移除 PATH 条目**再删文件 → 在「PATH 已移除、文件未删/部分删」窗口被杀时，A 仍完整但 **`lanc` 不在 PATH**（用户重新开 shell 后需重加 `%prefix%\bin` 或从 `install-manifest.json` 的 `path_entries` 补回）；备份目录可辅助恢复。**如实记录该窗口，不宣称硬杀无损。**

## 3. 恢复指引（与 477/478 合并，供操作者）

1. 若有 `%TEMP%\man-upgrade-backup-*`（取最新/对应 prefix）：先修复权限/空间；把备份 `files\*` 复制回 prefix、`install-manifest.json` 覆盖回；按旧 manifest `path_entries` 补 PATH；删除本次新装残留（对比 manifest 之外的额外文件，保留用户文件）；随后 `install.ps1 -Uninstall` 应仅剩用户文件。
2. 若 700/1300ms 状态（旧安装完好、无备份）：无需恢复；直接重跑升级即可（若 PATH 未动）。
3. 若 2300ms 窗口（A 文件完好、PATH 条目缺失、备份在）：补回 PATH（`install-manifest.json.path_entries`）即可；备份目录可删。
4. 若 5000ms 状态（B 已完成）：无需恢复；备份已清。

## 4. 边界 / 余项（如实）

- **断电**（真实掉电/文件系统缓存）未测（仅进程 TerminateProcess）；**磁盘真满**未实测；**rpm 装/升/滚**（WSL 无 rpm/pip/sudo；CI 有断言）；**离线**、**clean Linux/Windows VM**、**arm64** 未做（环境/owner）。
- 时序随机器负载波动（200MB blob 的 preflight 哈希/复制时长不固定）→ 矩阵是**采样**，不是相位精确界标；已记录各状态可识别特征（manifest 版本/README/lanc/备份/PATH）。
- 候选 C 未冻结；F-05 CI 请求（`docs/l7/release-ci-hook-request-2026-12-22.md`）仍待主线/Lead 应用；本轮 release run 510 in_progress（head `934c502a`）/512 pending（head `b1d569b8`），dev-latest 仍 portable 旧 `baee3aba`、无 provenance → 非一致集。
- 口径：**Gate-L 未过、无发布、1.0 未完成**；测试数不变。

## 5. 待修清单同步

- **F-02 余项**：+ 硬杀时间点矩阵（479；5 状态 + 恢复指引）；**剩**：磁盘真满、断电、rpm（env-blocked）、离线、clean VM/arm64。
- F-03/F-05（owner 主线/Lead）、F-04、临时目录余项、§18.8、DAP 长期不动。

## 6. 主线 / 锁 / 清理

- 主线 B4-R9/B4-R10 进行中；本轮无门/锁冲突；提交按 owner 校验取/放；未触碰主线/并行 WIP；`C:\tmp\f02-killmatrix.ps1`、`f02_km.log`、`th479.log` 已清；无备份/测试 key/temp 残留。
