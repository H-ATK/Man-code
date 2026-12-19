# workspace/ — GitHub 工作环境备份与恢复

> **目的（用户 2026-12-14 要求）**：GitHub 不只存源码，还要存**恢复工作环境所需的文本资产**。
> 万一本机（`C:\Users\20823\Desktop`）全没了：克隆本仓库（`Man-code`）→ 运行恢复脚本 → 十个产品仓库（语言/编辑器/三 UI/四驱动库/Pure）+ 设计文档 + Gate/待修清单回到原路径 → 直接继续工作。
>
> 本目录是**备份镜像**，不是工作副本：日常改文档仍改 Desktop 上的工作副本；改完运行 `scripts\sync-workspace.ps1` 同步到本目录，再 `scripts\github-sync.ps1` 提交。

## 1. 包含什么

| 路径 | 内容 |
|---|---|
| `design/language/` | 语言设计文档（01–24 + README，25 文件） |
| `design/editor/` | 编辑器设计文档（01–26 + README + 工程台账） |
| `design/pure/` | Pure 系统设计文档（总纲 + 01–18 + README） |
| `design/ui/` | 应用+编辑器 UI 库开发规划清单 + man-ui backend 契约；嵌入式 UI 规划（`Man-ui-embedded-开发规划清单.md`）；系统 UI 另仓 `pure系统ui库`、嵌入式 UI 另仓 `embedded系统ui库` |
| `design/driver/` | 驱动库开发规划清单（四仓 core/common/iso/embedded 的包结构/接口/测试/验收）；驱动四仓本身为独立仓库 |
| `gates/` | `Man三环Gate清单.md`（三环 Gate 定义/C-01/GL/GE/GS/P） |
| `planning/` | `Man语言-待修清单.md`、`Man语言暴力测试规划.md` |
| `restore/` | `workspace-manifest.json`、`restore-workspace.ps1`（恢复脚本） |
| `scripts/sync-workspace.ps1`（仓库根） | Desktop 工作副本 → 本目录的镜像脚本（`-Check` 可 CI 校验） |

## 2. 不包含什么（以及为什么）

- **工具链二进制**：LLVM、Rust、QEMU、VS、Inno 等（体积大、平台相关、可重装）→ 由 `Man语言开发\环境准备\下载大文件.ps1` 按清单重新下载；版本以 `AGENTS.md`/脚本为准。
- **构建产物**：`target/`、`dist/out/`、日志、缓存 → 不入库（`.gitignore` + `github-sync.ps1` 拦截）。
- **密钥/凭据**：SSH key、PAT、证书 → 不入库；恢复后重新配置。
- **本机 IDE/个人配置**：`.vscode/`、`.idea/` 等。
- **大文件/下载内容**：放 `Man大文件` 或 GitHub Releases，不放在本仓库。

> 因此严格说：GitHub 备份的是**文本工作环境 + 可重装的工具链脚本**，不是整机镜像。若需要断网恢复，另行外置备份工具链/大文件。

## 3. 恢复步骤（电脑全没时）

```powershell
# 0) 安装 Git + PowerShell 7 + 网络
# 1) 克隆主仓库（含 workspace 备份）
git clone git@gh-man-code:H-ATK/Man-code.git C:\Users\20823\Desktop\Man语言开发
# 2) 恢复十个产品仓库 + 设计文档 + Gate/待修清单到原路径
powershell -NoProfile -ExecutionPolicy Bypass -File C:\Users\20823\Desktop\Man语言开发\workspace\restore\restore-workspace.ps1 -BasePath C:\Users\20823\Desktop
# 3) 装工具链（下载 LLVM/Rust 等，按清单）
powershell -NoProfile -ExecutionPolicy Bypass -File C:\Users\20823\Desktop\Man语言开发\环境准备\下载大文件.ps1
# 4) 质量门
powershell -NoProfile -ExecutionPolicy Bypass -File C:\Users\20823\Desktop\Man语言开发\scripts\check.cmd
```

- `restore-workspace.ps1` 会：克隆/更新 10 个产品仓库（语言/编辑器/三 UI/四驱动库/Pure）；把 `design/*` 镜像复制回 `Man语言设计文档`、`Man编辑器设计文档`、`Pure系统设计文档`、`Man应用ui库-开发规划清单.md`、`Man三环Gate清单.md` 等原路径；校验 `status/manifest.json`、`HANDOFF.md` 存在。
- 若只恢复文档：加 `-SkipRepos`；若暂不装工具链：加 `-SkipToolchain`（默认只打印命令，`-InstallToolchain` 才实际执行下载脚本）。
- 恢复后先读 `HANDOFF.md` → `status/manifest.json` → `AGENTS.md`，再按三环 Gate 顺序继续。

## 4. 日常同步（防止备份过期）

```powershell
# 改完任何设计文档/规划/清单后：
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\sync-workspace.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\github-sync.ps1 -Message "docs: ..."

# CI/提交前校验镜像是否最新（有差异则退出码 1）：
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\sync-workspace.ps1 -Check
```

## 5. 权威关系

- **日常编辑**：Desktop 上的工作副本（`Man语言设计文档\` 等）为工作副本。
- **备份**：本目录是镜像；`sync-workspace.ps1` 以 Desktop 为准覆盖镜像。
- **恢复**：`restore-workspace.ps1` 以镜像为准覆盖 Desktop 对应目录（会保留其他文件，但同名文档以备份为准）。
- **冲突处理**：恢复前若 Desktop 有未备份改动，先手动备份；脚本不合并、只覆盖文档镜像。

## 6. 维护规则

- 新增设计文档/规划：放进对应 Desktop 目录 → 运行 `sync-workspace.ps1`（自动镜像）→ 提交。
- 删除/改名：先改 Desktop，再运行 sync（脚本会删除镜像中不存在的旧文件）。
- 不要直接编辑 `workspace/design/`；会被下次 sync 覆盖。
- `workspace-manifest.json` 是恢复脚本的映射源；改路径/仓库名时同步更新。
