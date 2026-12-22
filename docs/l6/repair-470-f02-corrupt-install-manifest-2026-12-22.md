# 待修专项第 470 轮（修复 AI 新窗口 463–502 第 8 轮）：F-02 余项 —— `install-manifest.json` 损坏 fail-closed + 部分旧安装卸载（2026-12-22）

> 修复 AI 新窗口（463–502）第 8 轮；项目 **470**；goal 轮次头 9/40。
> 来源：待修 **F-02 余项**（断电/中断/磁盘不足/权限/只读目录、卸载器损坏、**install-manifest 损坏**、离线、Linux、clean VM）。
> 范围：`dist/windows/install.ps1`（已安装 manifest 防御式读取 + fail-closed）、`dist/windows/install-upgrade-smoke.ps1`（新增 4g + 部分安装卸载）、`docs/l7/release-fault-injection-smoke-d61.md`（§3b）；**不碰核心/CI/主线 WIP**。

## 1. 发现的问题（旧 `install.ps1`；旧代码实测）

- `Uninstall-FromManifest` 对**已安装** `install-manifest.json` 直接 `ConvertFrom-Json`：manifest 损坏时抛裸错误 `ConvertFrom-Json : Invalid object passed in, ':' or '}' expected`（exit 1），`-Uninstall` 与 `-Force` 升级都不给可行动原因；虽在删除前中止（旧实测未删文件），但诊断不可行动、行为未固化到清单/测试。
- 另：升级/卸载遇到**部分旧安装**（清单内文件已被手工删/缺失）未在 smoke 中覆盖。

## 2. 修（`dist/windows/install.ps1`）

- 新增 `Read-InstalledManifest`（`try/catch` 解析）与 `Test-InstalledManifestShape`（`schema=1` + `product=man-lang` + `files` 存在）。
- `Uninstall-FromManifest` 校验失败即 `Fail "<manifest> is corrupt or not a Man install manifest (schema=1 / product=man-lang / files expected); refusing to guess or delete anything. Remove manually: <root>"` → exit 1，**不删任何文件/不删 manifest**；`-Uninstall` 与 `-Force` 升级（升级在删旧前经此函数）同路径生效，旧安装原样。
- 既有行为不变（正常 manifest 路径、`PathEntry` 精确还原、manifest 最后删、dirs 最深先删、不跟随 reparse、重复卸载 no-op）。

## 3. smoke 扩展（`dist/windows/install-upgrade-smoke.ps1`）

- **4g**：装入 A(9.9.8) → 备份 manifest → 写坏 `{broken json` → `-Uninstall` 须 exit≠0 且消息含 `corrupt|not a Man install manifest|refusing`、产品文件（`bin\lanc.exe`）未删、坏 manifest 仍在 → `-Force` 升级 B 须 exit≠0 同消息且 **A 原样**（版本/README/lanc/嵌套载荷/hash/PATH 全查）→ 还原 manifest 后 A 完好可继续。
- **步骤 5 部分安装**：卸载前先删一个清单内文件（`targets/A-only.txt`）→ 卸载仍 exit 0、产品文件零残留（仅用户文件保留）、PATH 恢复。

## 4. 验证（本机 `powershell` 5.1；`C:\tmp` 隔离）

| 运行 | 结果 |
|---|---|
| 新安装器 × `install-upgrade-smoke.ps1`（含 4g + 部分安装） | **ALL PASS**（exit 0） |
| 新安装器 × 既有 `install-smoke.ps1` | **ALL PASS**（回归） |
| 新安装器 × 既有 `install-snapshot.ps1` | **ALL PASS**（回归） |
| **旧安装器（`HEAD`）× 新 smoke** | **FAILED**：4g `-Uninstall` → `ConvertFrom-Json` 裸错误（无 corrupt/refusing 消息）；`-Force` 升级 → 虽中止但输出仍是 preflight 后裸错误、无清晰诊断 |

## 5. 附带：F-03 Linux 资产本地化尝试（本轮未成，如实）

- 本轮起 3 并发下载 dev-latest Linux 资产（tar/deb/rpm，~455MB）到 `C:\tmp\f03-linux`：首轮约 2.8MB/min/流；随后单流测试 20s **0 字节超时**（`curl (28)`）→ 放弃本轮下载（文件已清）。
- 结论：Linux 资产仍未下载/未并入本地全量 Strict；F-03 余项保持（CI run 502 同 C、digest 已核；待网络可用时下载或 WSL 重建）。**不虚报完成**。

## 6. 待修清单同步

- **F-02 余项**更新：`install-manifest.json` 损坏 fail-closed + 部分旧安装卸载已落（4g 通过；旧安装器对照 FAILED）；**剩**：断电/中断、磁盘不足、权限/只读目录（升级中复制失败的事务性回滚——当前仍为「先删旧再复制」，见 §7 边界）、卸载器损坏（Inno）、离线、Linux deb/rpm/tar 升级/回滚、clean VM。
- F-03/F-05 余项、F-04、临时目录、§18.8、DAP 长期不动。

## 7. 边界（如实，未修）

- **升级失败的事务性**：`install.ps1 -Force` 仍为「先按旧清单卸载 → 再复制新包」；若复制阶段失败（磁盘不足/权限/只读目录/中断），旧安装已被删、可能留下半装新文件（preflight 只覆盖坏包；**复制期故障未做成事务/回滚**）→ 属 F-02 剩余「中断/磁盘不足/权限/只读目录」；本轮未改该顺序（改动大、需评审），如实保留在待修。
- Inno `unins000.exe` 损坏/卸载器修复未覆盖；离线、Linux、clean VM 未做。
- 口径：**Gate-L 未过、无发布、1.0 未完成**；测试数不变（发布线安装器/文档改动）。

## 8. 主线 / 锁

- 主线 B4-R6 进行中（以 HANDOFF/台账为准）；本轮无主线门/锁冲突；提交按 owner 校验取/放；未触碰主线/并行 WIP；临时已清（`C:\tmp\f02old`、`f03-linux`、日志）。
