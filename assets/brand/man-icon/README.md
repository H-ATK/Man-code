# Man 语言图标（D153；2026-12-24；当前）

> 用户选定：**彼岸花种子**（Lycoris radiata seed）作为 Man 语言图标。
> 来源设计：`assets/brand/seed-sprout/seed-lycoris-icon.svg`（透明母版）/ `seed-lycoris-1024.png`（白底母版）。
> 早先 D129 的“Man 字样 + 紫色花瓣”图标已归档到 `archive/d129-text-petals/`；概念稿仍在 `concepts/`。

## 设计

- **形态**：一颗黑玉/黑紫近球形种子；下缘一条柔和的**彼岸花红晕**；浅色**种脐**；少量高光与细微起伏。
- **没有**：芽、土、叶、根、水滴、文字、花、边框。
- 依据：石蒜（彼岸花）成熟种子近球形、黑色/深褐、有光泽（[石蒜 Lycoris radiata](http://www.iplant.cn/fsz/info/Lycoris%20radiata#1)、[彼岸花种子特征](https://www.lvcaod.com/cjwt/85074.html#1)）。
- 配色：黑紫 `#110C10 → #4A2B38`；红晕 `#D6586E → #8F2C43`；种脐 `#F3E2C2 → #C9AC80`。

## 当前文件（图标集）

| 文件 | 说明 |
|---|---|
| `man-icon.ico` | Windows 多尺寸 ICO（16/24/32/48/64/128/256；透明底；紧裁切） |
| `man-icon-1024.png` … `man-icon-16.png` | 透明底图标（1024/512/256/128/64/48/32/24/16；紧裁切，小尺寸更易辨认） |
| `man-icon-white-1024.png` / `man-icon-white-512.png` | 白底母版（保留设计原始留白） |
| `preview.png` | 尺寸预览（浅灰紫底仅展示；图标本身透明） |
| `make_icon.py` | 生成脚本（源：`../seed-sprout/seed-lycoris-icon-1024.png`；可复现/调参） |
| `archive/d129-text-petals/` | 旧 D129“Man + 花瓣”图标与旧 README（历史保留） |
| `concepts/` | 2026-12-23 的早期概念稿（M 花瓣、彼岸花、Q 扳手等，未采用） |

重新生成（仓库根目录）：

```powershell
python assets\brand\man-icon\make_icon.py
```

## 接入状态（重要）

- **品牌图标定稿**：`man-icon.ico` / `man-icon-*.png` / 白底母版已就绪。
- **下一次构建的源码接入已就绪（task-35，2026-12-24；post-C+3 源改动；未重打/未发布）**：
  - `dist/package.ps1` 把本目录 `man-icon.ico` stage 为包根 `man.ico`（进 manifest/SBOM/zip；doctor D16 覆盖）；
  - `dist/windows/inno.iss`：`SetupIconFile`（安装器/卸载器图标）+ `UninstallDisplayIcon`（Apps & Features）+ Start Menu Docs/Uninstall、Desktop Docs 快捷方式 `IconFilename`=`{app}\man.ico`；`[Files]` 安装 `{app}\man.ico`；`[InstallDelete]` 升级清理；
  - `dist/windows/inno-smoke.ps1` / `inno-upgrade-smoke.ps1` 已加图标/快捷方式 IconLocation/32×32 位图哈希断言（本地 TEMP ALL PASS；证据 `docs/l6/repair-495-*`）。
- **尚未重打 / 仍缺**：**C+3 = E4 `9b504a93` 冻结，未重新打包/未复测；C+3 的安装器/zip/exe/快捷方式仍无本图标**（不得回填 C+3）；下一次构建（C+4/新候选，由 Lead 定）才生效。**`lanc.exe` 自身无嵌入图标**（PE 无资源段；需 Rust/cargo 资源改动，已列请求给主线；此前快捷方式用 `{app}\man.ico`）。编辑器/Pure/系统 UI 图标未做（各仓后续）；**不发布**（D121–D126 发布冻结；`release.yml` 停用；dev-latest 已删）。
- 其他：D151“全体 AI 暂停”后，用户 11:0x/12:1x 恢复；本图标任务为用户直接指令；不改变主线/验证队列；接入细节见 `docs/l6/repair-495-icon-integration-2026-12-24.md`。

## 旧 D129 图标（归档）

`archive/d129-text-petals/`：白底 Georgia Bold `Man` + 上方 5 片紫色花瓣；旧 `man-icon-*.png`/`man-icon.ico`/`preview.png`/`make_icon.py`/`README.md` 原样保留。
