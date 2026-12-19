# workspace/ — 工作环境恢复清单与脚本

> **2026-12-19 调整**：**设计文档、规划清单已全部迁入对应项目仓**，不再放在 Desktop 根或 `workspace/` 镜像。
> `workspace/` 现在只保留 **恢复清单/脚本 + 本说明**；电脑全没时按本文恢复即可，设计文档随项目仓一起 clone 回来。

## 1. 内容

| 路径 | 内容 |
|---|---|
| `restore/workspace-manifest.json` | 10 个产品仓库的路径/remote/分支、恢复检查项、工具链入口 |
| `restore/restore-workspace.ps1` | 克隆/更新 10 个仓库并做完整性检查 |
| `README.md` | 本文件 |

**不再包含**：`design/*`、`gates`、`planning` 镜像（已删除）；设计文档/清单现在在项目仓内。

## 2. 设计文档/规划清单在哪里

| 内容 | 位置 |
|---|---|
| 语言设计文档（01–24 + README） | `Man语言开发\设计文档\` |
| 编辑器设计文档（01–26 + README + 台账） | `Man编辑器开发\设计文档\` |
| Pure 设计文档（总纲 + 01–18 + README） | `Pure系统开发\设计文档\` |
| 共享规划清单（三环 Gate、待修、暴力测试、交接） | `Man语言开发\规划清单\` |
| 应用 + 编辑器 UI 规划 | `Man应用ui库\docs\Man应用ui库-开发规划清单.md` |
| 嵌入式 UI 规划 | `embedded系统ui库\docs\Man-ui-embedded-开发规划清单.md` |
| 驱动库规划（四仓总规划） | `驱动核心库\docs\驱动库-开发规划清单.md` |

- 每个项目自己维护/提交自己的设计文档和清单；**不要复制回 Desktop 根或 `workspace/`**；
- 旧 Desktop 路径（`Man语言设计文档`、`Man编辑器设计文档`、`Pure系统设计文档`、Desktop 根各清单）已失效；
- 旧 `workspace/design|gates|planning` 镜像已删除；`workspace-manifest.json` 的 `mirrors` 为空。

## 3. 恢复步骤（电脑全没时）

```powershell
# 0) 安装 Git + PowerShell 7 + 网络
# 1) 克隆主仓库
git clone git@gh-man-code:H-ATK/Man-code.git C:\Users\20823\Desktop\Man语言开发
# 2) 恢复 10 个产品仓库 + 检查设计文档/清单
powershell -NoProfile -ExecutionPolicy Bypass -File C:\Users\20823\Desktop\Man语言开发\workspace\restore\restore-workspace.ps1 -BasePath C:\Users\20823\Desktop
# 3) 工具链（可选，默认只提示）
powershell -NoProfile -ExecutionPolicy Bypass -File C:\Users\20823\Desktop\Man语言开发\环境准备\下载大文件.ps1
# 4) 质量门
powershell -NoProfile -ExecutionPolicy Bypass -File C:\Users\20823\Desktop\Man语言开发\scripts\check.cmd
```

- `restore-workspace.ps1` 会克隆/更新 10 个仓库，并检查设计文档/清单/状态文件是否存在；
- 设计文档/清单不需要额外镜像恢复：它们已随各项目仓恢复；
- 只恢复文档时可用 `-SkipRepos`（仓库不多时一般不用）；工具链默认只提示，`-InstallToolchain` 才实际执行下载脚本。

## 4. 日常同步

- 设计文档/规划清单：在对应项目仓内正常编辑、提交、推送；
- `workspace-manifest.json`：仓库路径/检查项变化时更新；
- `scripts/sync-workspace.ps1`：保留为将来镜像用；当前 `mirrors=[]`，运行只会报告“镜像已最新”（无设计镜像可同步）；
- 不要再把 Desktop 根当作设计文档工作副本；项目仓内文档才是唯一来源。

## 5. 权威关系

- **规范/设计文档**：对应项目仓内的 `设计文档/`、`docs/`、`规划清单/` 为唯一来源；
- **恢复清单**：`workspace-manifest.json` 是恢复脚本的仓库/检查项映射源；
- **不要**重新创建 `workspace/design` 等镜像；不要把项目文档复制回 Desktop 根；
- 设计文档/清单的提交随各自项目仓库；`workspace/` 的改动只影响恢复脚本/清单/说明。
