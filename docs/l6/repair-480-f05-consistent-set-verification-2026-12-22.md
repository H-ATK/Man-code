# 修复 AI 新窗口第 1 轮（项目 480）：F-05 一致 CI/dev-latest 集独立复核（run 51068716346 @ `b1d569b8`）——F-05 修复侧关闭（2026-12-22）

> 修复 AI 新窗口（480–519）第 1 轮；项目 **480**；新 goal 轮次 1/40（用户 22:05：清后台带发送目标、重开 40 轮；无待修即停）。
> 背景：用户 22:05 指示；已删除唯一计划任务（`14:00 暂停 AI 轮次提醒`，已 ended）并确认无后台 job；旧 goal 收口、新开 40 轮窗口。
> 本轮：**F-05 修复侧关闭**（CI 挂接已由主线应用 `a2443e97`；release run 51068716346 成功；provenance 已发布；本机独立复核通过）；**F-03 修复侧完成一致集验证**；不改产品代码、不改 workflow。

## 1. 一致集的构成（dev-latest；run 51068716346，head `b1d569b8`）

资产（9 项；digest 取自 release 页面 HTML、`release-provenance.json`、`SHA256SUMS` 三方交叉一致）：

| 资产 | 大小 | sha256 前 12 |
|---|---|---|
| `man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip` | 146.35MB / 153,457,027B | `71f1f384a3f5` |
| `man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip` | **1.75MB / 1,839,485B（新，非旧 `baee3aba`）** | **`cb3280e84675`** |
| `ManLang-Setup-0.1.0-x64.exe` | 85.63MB / 89,787,847B | `94a8c4802c83` |
| `man-lang-0.1.0-linux-x86_64-full.tar.gz` | 165.97MB / 174,031,668B | `802addbf63ab` |
| `man-lang_0.1.0_amd64.deb` | 164.84MB / 172,845,354B | `9eeb81ae32eb` |
| `man-lang-0.1.0-1.x86_64.rpm` | 123.32MB / 129,310,021B | `e4415cf14978` |
| `SHA256SUMS` | 514B | `15f87f0db245` |
| `SHA256SUMS-linux` | 291B | `15cb9514d919` |
| **`release-provenance.json`** | **6.06KB** | **`3ed9c0e042d8`** |

- `SHA256SUMS`（5 行）：deb、rpm、full、**portable（新 `cb3280e84675…`）**、Inno；**不含 provenance**（自引用；符合设计）。
- `SHA256SUMS-linux`（3 行）：rpm、tar、deb。
- 祖先检查（`git merge-base --is-ancestor`）：`f32dc2ca`、`a7ae78bf`、`0c7224aa`、`a2443e97` **均为 `b1d569b8` 祖先** → 满足独立评审「C > `a7ae78bf` 且含 `f32dc2ca`」的必要条件（**C 冻结仍由 Lead/verify/independent 决定**；`b1d569b8` 是当前一致集 head）。

## 2. 本机独立复核（已下载小件；大件不重下）

- 下载：`release-provenance.json`（sha256 `3ed9c0e042d8…` = 页面 digest ✓）、`SHA256SUMS`（`15f87f0db245…` ✓）、portable zip（`cb3280e84675…` ✓）；均可从 `releases/download/dev-latest/` 直接取（GitHub API 22:05 仍 403 限流，未用 API）。
- `release-provenance.json`：`schema=man-release-provenance/v1`；`commit.full=b1d569b8545131db…`/`short=b1d569b8`/`source=GITHUB_SHA`；`ci.run_id=51068716346`、`run_url=https://github.com/H-ATK/Man-code/actions/runs/51068716346`、`ref=main`、`workflow=release`；**`is_release=false`、`is_signed=false`**（D48 无签名）；**`sums_ok=true`、`unlisted_in_sums=[]`**；`audit.sha256=a96b23ed…`、**`audit.findings=0`**、`verdict=OK (self-consistent for stated expect; not a clean-VM/install pass)`、`mode=artifacts`（CI 内对下载全集跑 `install-verify-artifacts -Strict`）；`limits` 如实声明「本地自洽/非构建来源证明/非签名非发布/候选仍需 F-03/F-06/F-04」。
- `run 51068716346` 页面：`success` ✓（API 403 时用 release/run 页面 HTML 核对；与 `f0c1d330` 回填一致）。
- **portable 包体审计**：解包 → `install-verify-artifacts.ps1 -PackageDir <extract> -ExpectCommit b1d569b8 -Strict` → **exit 0、findings=[]**；`manifest.json`：`product=man-lang`、`version=0.1.0`、**`commit=b1d569b85451…`**、6 文件、`kind`/`llvm_bundled`（slim，无内置 LLVM，符合 portable 语义）；含 `LICENSE`（MITNC-1.0：`MITNC`/`NO CLAUDE` 文本 ✓）、`sbom.spdx.json`（SPDX-2.3、`packages=[man-lang, LicenseRef-MITNC-1.0]`、namespace 含 commit）。
- **portable 实跑（slim + 系统 LLVM 23.1.7 在 PATH）**：`lanc --version` → `lanc 0.1.0 (commit b1d569b8545131db…)` + `LLVM 23.1.7`；`doctor` → **0 errors, 0 warnings**（D1/D2/D4/D5/D6/D7 ok；D3/D8/D14/D15 skip；D16 便携包完整 6 文件）；`lanc new hello` → `build` → 运行 `target\hello.exe` **exit 0**。
- **大件（full/Inno/tar/deb/rpm）本机未重下**（带宽 ~2–3MB/min）：其 digest 由 release 页面 HTML、provenance、SHA256SUMS 三方交叉一致；**CI 的 Strict 审计（对下载全集）findings=0 已记入 provenance**；本机 476 已对本地 `dist/out` 全量 strict；如需本机全量重审，可在后续下载（~15–40 分钟）。F-04 clean VM 仍待 verify/环境。

## 3. 待修清单变化（修完并验证 → 删除/更新）

- **F-05（发布 provenance 工件）→ 删除**：生成器 `dist/provenance.ps1` + CI 挂接（`a2443e97`，采纳 476 请求）+ run 51068716346 发布 `release-provenance.json` + 本机独立复核（commit/run/sums_ok/audit findings=0/is_signed=false/is_release=false/资产表与 sums、页面 digest 一致）→ 修复侧完成。
- **F-03（候选发布资产集）→ 更新**：**一致 CI/dev-latest 集已存在并复核**（`b1d569b8`；portable 新 `cb3280e8`、provenance `3ed9c0e0`、审计 findings=0；祖先含 `f32dc2ca`/`a7ae78bf`）；修复侧重建/校验动作完成；**剩**：Lead 冻结候选 C（`b1d569b8` 或更新）+ verify/independent 复评 + F-04 clean VM 用该集 + F-01 复评（owner/verify/环境；修复侧无动作）。
- **F-02 余项**（磁盘真满/断电未测；rpm 本地 env-blocked；离线/clean VM/arm64 环境）不动；F-04、临时目录余项、§18.8、DAP 长期不动。

## 4. 边界 / 口径

- **Gate-L 未过、无发布、1.0 未完成**；provenance `is_signed=false`/`is_release=false`；dev-latest 为 roll 开发构建（不按版本发布）；F-01 保持待 verify/independent/Lead 复评；F-04 clean VM/离线/arm64/真机未做。
- 候选 C 冻结与 F-01/F-03 最终关闭属 verify/independent/Lead；修复 AI 只提供复核证据。
- 本轮无产品/CI/workflow 改动；测试数不变；**主线 B5-R1（QEMU CI Stage 2 + gate）22:06 起进行中 → 本轮只读准备，提交等门后锁空闲**。

## 5. 主线 / 锁 / 清理

- 新窗口第 1 轮：已删计划任务 `schedule-b8396379…`（已 ended 的 14:00 提醒）；`schedule_list` 空；`job_list` 全 completed；旧 goal 收口、新 goal 40 轮 active。
- 主线 B5-R1 gate 进行中（锁 owner `mainline B5-R1 QEMU CI Stage 2 + gate`；cargo 活动）；提交按 D91 等门后抢锁；未触碰主线/并行 WIP；`C:\tmp\f05-verify` 证据保留至提交后清理；`Man大文件` 只读未改。
