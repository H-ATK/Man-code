# C+4 clean Win11 P20b + 图标断言 runbook（verify task-48；2026-12-24）

> 触发：用户 13:3x 批准 **C+4 内部候选**（D167）；Lead 指定 **pinned head = `7539ff37ec5d92394510af6412a2b72883ec8d0b038bd9e731165bb5af0e5866`**（R22+图标+B04 fix+P21b 闭环+D167；归档 `Man大文件\candidate-c4-7539ff37`）；repair task-47 构建 official C+4 full installer/archive（~20–30min）；R22 CI run `51517506048` pin 时 in_progress，回填 post-pin（若失败 C+4 中止）。**不发布、不重打 C+3、C+3 E4 9b504a93 冻结；C+4 非 release-ready；P0 不 waiver；L2；不代签。**
> 脚本：`scripts/verify-winfi-b04-p20b.ps1`（已扩展 `-CheckIcons` + `-ExpectedIconSha`；旧 P20b 证据不受影响）；本 runbook + helper `C:\ManVM\winfi-c4-p20b-run.ps1`（ASCII/BOM；待 C+4 installer 就位后由 Lead/用户运行）。

## 1. 输入（C+4 archive 就位后）

- **C+4 official full installer**：`Man大文件\candidate-c4-7539ff37\` 内 installer（名称/大小/SHA 以 repair task-47/归档 README 为准；**必须不是 TEMP full-fix `feb2fe1d…`**；C+4 official full 从 pinned head stage 真实 full 构建，含 D153 图标 + B04 fix）。
- **旧 C3 installer**：`ManLang-Setup-C3-0.1.0-x64.exe`（sha `fb79f43c…`；Legacy L 用）→ 放 guest `WinFI-R2V2`。
- **脚本**：`verify-winfi-b04-p20b.ps1`（含 `-CheckIcons`；sha 以 `Man大文件\...\b04-p20b\SHA256SUMS` 或 `C:\ManR2\c4-art\` 为准）。
- **图标规范**：`assets/brand/man-icon/man-icon.ico`，70,332B，sha256 `7b72b2282ad85a7a892fb6094382adbdc003e17e3aa0bd58a114cedf8e43709a`；安装后 `{app}\man.ico` 应同哈希；setup/unins 32×32 bitmap 应等于 man.ico bitmap；`lanc.exe` **已知无 PE 图标**（记录、不判失败）。

## 2. 运行（clean Win11 VM；用户/Lead 辅助；约 3–5 分钟）

- 归档/产物复制到 `C:\ManR2\c4-art\`（ASCII）：C+4 installer + `verify-winfi-b04-p20b.ps1` + 旧 C3 installer。
- **helper**（ASCII/BOM；重启 VM→拷入→pre-clean→Fresh/A/B/L 分别 200s→回收）：
  `powershell -NoProfile -ExecutionPolicy Bypass -File C:\ManVM\winfi-c4-p20b-run.ps1`
  输出：`C:\ManVM\winfi-c4-p20b\`（`mode-<m>/` + `final/` + helper log）。
- 或 guest 控制台逐 mode（可见）：
  ```
  cd C:\Users\man\Desktop\WinFI-R2V2
  powershell -NoProfile -ExecutionPolicy Bypass -File .\verify-winfi-b04-p20b.ps1 `
    -Installer .\<C+4-installer>.exe -OldInstaller .\ManLang-Setup-C3-0.1.0-x64.exe `
    -FixturesDir C:\Users\man\Desktop\WinFI-R2V2 -OutDir C:\Users\man\Desktop\WinFI-R2V2\b04-c4-p20b `
    -Mode Fresh -CheckIcons
  ```
  （再 `-Mode A` / `B` / `L`；每 mode 单独运行；`summary.json` 仅最后 mode，以 `result-<m>.json` 为准。）
- **注意**：helper 首跑前确保 C+4 installer/script 已在 `C:\ManR2\c4-art`；不要与 repair 构建/其他 VM run 并发；C+4 installer 未就位前不要跑。

## 3. 判据（P20b + 图标；全部满足=PASS；双卸载器/残留/图标断言失败=FAIL）

**B04（Fresh/A/B/L）**：单一 `unins000.exe+.dat`（无 unins001/额外 unins*；dat>1000B）；注册表/开始菜单 target=`unins000.exe`；卸载 exit0；`prefix=false/unins=[]/menu=0/reg=0/path=0`；Fresh clean；**L=旧 C3 中断（旧 unins000）→C+4 新装→单一 unins000**；无 145 残留。

**图标（`-CheckIcons`；Fresh/A/B/L 安装态各断言）**：
- `icon_installed_canonical`：`{app}\man.ico` sha256 == `7b72b228…`；
- `icon_manifest`：`install-manifest.json` 列 `man.ico` 且 sha 匹配；
- `icon_shortcuts`：开始菜单 `Man Language Docs.lnk` 与 `Uninstall Man Language.lnk` 的 `IconLocation` == `{app}\man.ico,0`（或含 man.ico）；
- `icon_registry_display`：HKCU 卸载项 `DisplayIcon` 含 `man.ico`；
- `icon_setup_bitmap`：C+4 setup exe 32×32 icon bitmap == `{app}\man.ico` bitmap；
- `icon_unins_bitmap`：`unins000.exe` 32×32 icon bitmap == `{app}\man.ico` bitmap；
- `lanc.exe` PE 图标：记录 `lanc_pe_icon_embedded`（**期望 false/已知限制，不判失败**；不得宣称 exe 自带图标）。
- 视觉/截图：本脚本为**程序化图标资源 + .lnk/注册表断言**（无 GUI 自动化/无截图）；如需视觉渲染由用户/Lead 在 VM 窗口人工确认（另记，不冒充自动化）。

## 4. 回传/判定

- 回传 `C:\ManVM\winfi-c4-p20b\`（mode/Fresh/A/B/L result/progress/console/unins 日志 + final）；verify 复核 raw（非只看 summary）→ 判定 C+4 P20b/图标 PASS/FAIL；归档 `Man大文件\candidate-c4-7539ff37\` 的 verify 子目录（或 `b04-c4-p20b-results\`）。
- **不代签**：C+4 非 release-ready；B04 fixed-build（C+3 旧构建仍 PARTIAL；C+4 独立）；E03 PARTIAL；29FI C+4 28/1（非 29/29）；readiness c3 4/24 保持、C+4 独立口径；F-03/F-02 OPEN；P0 不 waiver；C+3 冻结；不发布；L2。
