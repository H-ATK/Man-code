# 修复 497（repair task-47）：C+4 内部候选构建/归档（pinned `7539ff37`；Linux 10 资产 + Windows full installer 图标+B04 修；2026-12-24）

> **触发**：用户 13:3x“按你的建议来”→ 批准启动 **C+4 内部候选**（D167；Lead 建议）；Lead D168 指定 **pinned head = `7539ff37ec5d92394510af6412a2b72883ec8d0b038bd9e731165bb5af0e5866`**（D167 state；含 R22 `a62031e6` + D153 图标 + B04 修 + P21b 闭环/docs + C+4 决策；D168 状态提交 `9b99b395` **不在源码树**；无 R23+）。**不发布、不重打 C+3、发布冻结；C+3 E4 `9b504a93` 冻结；C+2 保留；C+4 仅内部候选/非 release-ready；P0 不 waiver；L2。**
> 归档：`C:\Users\20823\Desktop\Man大文件\candidate-c4-7539ff37\`（10 items + provenance/SHA/README/audit/build/smoke/icon extras）；归档 SHA 副本 `docs/l6/repair-497-c4-archive-sha256-2026-12-24.json`；请求/事实 `docs/l9.5/parallel-verify-requests-repair-497-c4-2026-12-24.md`。本线不代签；clean VM/29FI/readiness/independent/C+4 验收归 verify/independent/Lead。

## 1. 基线/工作树/R22 CI

- **worktree**：`C:\tmp\c4-tree`（`git worktree add --detach` 于 pinned `7539ff37…`）；`git rev-parse HEAD` = `7539ff37ec5d92394510af6412a2b72883ec8d0b038bd9e731165bb5af0e5866`；起点 clean（0 dirty）；祖先核对：`a62031e6`/`f4668ab7`(图标)/`89e7dfbe`(B04 修)/`4c014919` 均为祖先（anc=0）；无 R23+；D168 `9b99b395` 未入源码树。
- **R22 CI run `51517506048`**：**pin 时 pending/unconfirmed**；archive 生成（13:53–13:56）时仍未观察到 post-pin 回填，故 archive README/JSON/LOCAL-BUILD 保留 `pending/unconfirmed at pin`、**未写 success**。**Post-pin 事实（Lead 13:5x；origin `fee5bfc9`）**：R22 CI run `51517506048` = **success（4 job 全绿）**；回填提交 **`fee5bfc9`**（`docs(gap-03): B6-R22/40——R22 CI 回填…+ IR-42 CLOSED_BY_REVIEW + 用户 13:53 本轮后暂停`）为 **docs-only**、在 pinned head 之后落库；C+4 pinned `7539ff37` 已含 R22 代码，**无需重打**；archive 追加 `R22-CI-BACKFILL-POSTPIN.md` 记录，**10 items/installer `9fd24720…` 未变**；archive audit 重跑 OK/findings=0。D168 口径见 `status/manifest.json`、`HANDOFF.md`、`docs/l9.5/mainline-40-rounds-2026-12-23-b6.md`。
- **C+3/C+2 未动**：C+3 `SHA256SUMS`=`98d3fd81…`（10/10 bad=0）、C+2 `SHA256SUMS`=`88ff6f05…`（9/9）；构建前后复核一致；C+3 未重打。

## 2. 构建（实际命令/时间；Windows+WSL2；local only）

- **Windows**（worktree；rustc/cargo 1.100.1；LLVM 23.1.7 `C:\Users\20823\llvm\bin`；ISCC 6.7.3；orchestration `C:\tmp\c4-build-win.ps1`；日志 `C:\tmp\c4-evidence` + archive）：
  1. `dist\package.ps1 -Full -LlvmBin C:\Users\20823\llvm\bin -OutDir C:\tmp\c4-out -Commit <pinned> -KeepStage` → full zip（首轮 `c40f8e19…`，57.1s）+ real full stage（LLVM/LLD 6 files 280.6MB；MSVC/UCRT/SDK 464 files 157.1MB；SBOM 476 files；D153 icon 70,332B `7b72b228…`）。
  2. `dist\package.ps1 -SkipBuild -OutDir C:\tmp\c4-out -Commit <pinned>` → portable zip（2.0s；SBOM 6 files）。
  3. `dist\package.ps1 -Full -SkipBuild -KeepStage -LlvmBin … -OutDir … -Commit <pinned>` → restage real full（23.4s；full zip 重新打包为 **`9dda7c0b…`**；**归档使用 restage 后最终包**；C+3 同样只归档 restage 后包）。
  4. `ISCC /DAppVersion=0.1.0 dist\windows\inno.iss`（worktree；107.3s）→ `dist\out\ManLang-Setup-0.1.0-x64.exe`（91,416,132B `9fd24720…`）。
  5. Smokes（worktree；详见 §4）：`inno-smoke -Full -EvidenceDir …`（154.1s，ALL PASS 50）；`inno-upgrade-smoke`（23.8s，ALL PASS）；`inno-interrupt-recovery-smoke -Json …`（38.9s，ALL PASS）。
  6. musl lanc：`cargo build --release --target x86_64-unknown-linux-musl -p lanc`（`MAN_COMMIT=<pinned>`，`RUSTFLAGS=-C linker=rust-lld`；26.8s；4,651,384B `90f5a8a4…`；static-pie ELF；`--version` commit pinned / LLVM 23.1.7（bundled tools）/ host x86_64-unknown-linux-gnu）。
- **Linux（WSL2 Ubuntu 24.04；C+2 archive tar 的 LLVM 23.1.7 tools 作 LLVM_BIN；OUT=/tmp/c4-out；日志 `build-linux-package-full.log` + archive）**：
  - `LANC=<musl> LLVM_BIN=<C+2 llvm bin> MAN_COMMIT=<pinned> PYTHON=python3 sh dist/linux/package-full.sh` → tar 174,204,804B `3482de67…`（SBOM 14 files；tar entries 16；manifest.commit=pinned/llvm=23.1.7/files=15/kind=portable-tar-full；install.sh 不在 tar）。
  - re-extract tar 为 full-tree → `make-deb.py --full-tree <stage> --version 0.1.0 --arch amd64 --out /tmp/c4-out` → deb 173,015,770B `230d823e…`（STRUCT_OK）；`make-rpm.py --full-tree <stage> --version 0.1.0 --arch x86_64 --out /tmp/c4-out` → rpm 129,483,238B `ca14c317…`（STRUCT_OK）。
  - 备注：`package-full.sh` tar 后删除 `stage-full`，首次直接 make-deb/rpm 失败（缺 `bin/lanc`）；按 C+3 同法重新解包 tar 作 full-tree 后成功（非源码问题；最终产物即上列）。
  - tar+交付 `install.sh`（`38645def…`）smoke（`smoke-wsl-linux-tar-installer.log`）：见 §4。
- **Post-process**：`dist/c4_postprocess.ps1`（本次新增，随本构建提交；C+3 脚本的 C+4 适配；无 GitHub upload/Release/dev-latest）：install.sh 校验 → SHA256SUMS 6 行/SHA256SUMS-linux 4 行 → artifacts audit Strict → provenance local（assets=9/items_total=10/sums_ok/unlisted=0/run=local）→ 10 items + ARCHIVE-SHA256/README + extras → archive audit Strict；二次运行修正 README 换行/`postprocess-step.log` 后 PASS（20.4s）。

## 3. 产物（10 items = 9 assets + release-provenance.json；归档 `candidate-c4-7539ff37`）

| file | bytes | sha256 |
|---|---|---|
| `man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip`（restage 后最终） | 153,753,123 | `9dda7c0b02534b8e85b976e6269dd1f554758c4fc9ceea3c88bc199f755fbf46` |
| `man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip` | 1,947,863 | `e1442f4566d139b88455d95b082300f03ab9f7fbda2485c1e31e930f2eafe554` |
| **`ManLang-Setup-0.1.0-x64.exe`**（C+4 official full installer；real full stage；D153 图标+B04 修） | **91,416,132** | **`9fd247203044a2ec603cf3e19995d6095afed859a5fbfbce0289f7277d096ed5`** |
| `man-lang-0.1.0-linux-x86_64-full.tar.gz` | 174,204,804 | `3482de6732c91f0a775ccf3ea3f80730b848088fc5fa9b8425435dade8936393` |
| `man-lang_0.1.0_amd64.deb` | 173,015,770 | `230d823eeecb678d0acded5576f4514868fc991d5333a3f0b441a537a83ce82d` |
| `man-lang-0.1.0-1.x86_64.rpm` | 129,483,238 | `ca14c317c4c6f8b2e54a4664acdafdbe8a13047d3d6bfc27bb1454765aefda7c` |
| `install.sh`（10th asset；不变） | 33,373 | `38645def84d79e5476d32696fb871fb8a3419ebc6a94e2e71ed9c2cd2fb382a1` |

- `SHA256SUMS` 6 行/592B；`SHA256SUMS-linux` 4 行/372B（与 C+3 同口径）；`ARCHIVE-SHA256.json`（10 items，4628? → 4,878B；schema `man-candidate-c4-archive/v1`；candidate C+4；commit/pinned_head `7539ff37…`；local_build=true; release_run=local；`r22_ci_at_pin` pending/unconfirmed；backfill 未观察到）。
- full zip：entries 478；manifest files 477（含 `man.ico`）、commit=pinned、llvm=23.1.7、kind=portable-zip-full。portable：entries 8；manifest files 7、含 `man.ico`。
- 归档 extras：`ARCHIVE-README.md`、`LOCAL-BUILD.md`、`postprocess-step.log`、`audit-step.log`、`provenance-step.log`、`archive-audit-step.log`、`install-verify-artifacts.json`（17,710B）、`install-verify-artifacts-archive.json`（34,027B）、`build-win-{full-package,portable,restage-full,inno-iscc}.log`、`build-linux-{musl-lanc,package-full}.log`、`smoke-win-inno-{full,upgrade,interrupt-recovery}.log`、`smoke-wsl-linux-tar-installer.log`、`icon-evidence.json`+`setup-icon.png`/`unins-icon.png`/`man-ico.png`、`b04-interrupt-recovery-evidence.json`。
- 归档 audit：artifacts `OK/findings=0`；archive `OK/findings=0`（extras 为 unlisted-local，允许）；provenance `assets=9 items_total=10 sums_ok=True unlisted=0 run=local local=True`；`install.sh` sha 匹配；10 items 与 SHA256SUMS 复核 0 bad。

## 4. 验证（本机；未发布；非 clean VM/非 C+3）

- **`inno-smoke -Full`（real full stage；ALL PASS，50 PASS；154.1s；`smoke-win-inno-full.log` + `icon-evidence.json`）**：D153 图标断言——canonical `man.ico` `7b72b228…`、Setup/unins/man.ico 32×32 bitmap 均 `e5f0438c…`、Docs/Uninstall `IconLocation`=`{app}\man.ico,0`、HKCU `DisplayIcon`→man.ico、install-manifest 列 `man.ico`；D61 零残留/路径/HKCU/菜单清；clean-PATH `--version` 显示 bundled LLVM 23.1.7、doctor 0 errors/0 warnings、new/check/build/run hello exit0；**installer hash 编译前后一致 `9fd24720…`**（无重打/确定性）。`lanc.exe` PE 无嵌入图标（已知限制；smoke 记录）。
- **`inno-upgrade-smoke`**：ALL PASS（升级/回滚/4i 损坏卸载器恢复/图标；23.8s）。
- **`inno-interrupt-recovery-smoke`**：ALL PASS（B04；38.9s；JSON `b04-interrupt-recovery-evidence.json`；A 注册表/B 开始菜单 target/ fresh/用户文件；重装单一 `unins000`、卸载零残留）。
- **Linux tar+交付 install.sh smoke（WSL；`smoke-wsl-linux-tar-installer.log`）**：tar manifest commit=pinned/llvm=23.1.7/files=15/entries 16/install.sh 不在 tar；lanc `--version` commit pinned、LLVM 23.1.7、host x86_64-unknown-linux-gnu；install rc0（payload 15 files verified；17 copied entries；self-check commit pinned）；installed doctor 0/0（D16 校验 15 文件）；corrupt incoming（0B lanc）`--force` rc1（2 validation-failure lines），安装保持 pinned；hello new/check/build/run 0/0/0/0（bundled LLVM）；user-keep.txt 保留 + `--uninstall` rc0、lib/man 消失；最终仅 user-keep。
- **F2P/对照**：TEMP full-fix `feb2fe1d…`（task-36）为修复验证用；本次 C+4 为 **pinned real full**（`9fd24720…`），**不是** TEMP full-fix；C+3 `fb79f43c…` 旧构建 B04 PARTIAL 保留（未被本次替换）。
- **verify clean VM / P20b（用户/Lead 运行；raw 归 verify/Lead；非本线判定）**：repair 只读观察到 `C:\ManVM\winfi-c4-p20b\mode-Fresh\summary.json` 13:54:35 **PASS**（elapsed 37s；installer sha `9fd24720…`，guest 名 `ManLang-Setup-C4-0.1.0-x64.exe`，old C3 `fb79f43c…`）；Lead 13:5x 报 **C+4 Windows clean VM 已 4/4 PASS（用户跑完；Fresh/A/B/L + `-CheckIcons`）**；raw/判定归 verify/independent/Lead；**本线不写 clean-VM 通过/验收**；Linux clean VM 仍待 verify task-48。
- **边界**：修复后重装不再产生 `unins001`/陈旧 `unins000`（v4 陈旧对照步骤 N/A；若双卸载器或真实路径残留=FAIL）；`[InstallDelete]` 在旧卸载器正运行的并发场景未实测；用户文件恰名 `unins???` 极端边角；Windows/Linux clean VM、图标 visual、29FI/readiness、independent/Lead 验收未完成——归 verify task-48 / independent task-44 / Lead。

## 5. 缺口/下一步（不代签；不写关闭/release-ready）

- **verify task-48**：clean Win11 VM 用 **C+4 official full installer（`9fd24720…`；archive `ManLang-Setup-0.1.0-x64.exe`）** 跑 P20b Fresh/A/B/L + `-CheckIcons`（Lead 13:5x 报 4/4 PASS，raw/复核归 verify）；（待）Linux clean VM（tar `3482de67…` + install.sh `38645def…`；deb/rpm；SBOM/包校验）；R22 CI/回填核（**success + `fee5bfc9`；仅 ci；release 未触发**）；29FI/readiness C+4 重算；归档 audit。
- **independent task-44/P21c/P22**：pinned/worktree/archive/audit/scope（R20 HOLD、无 R23、R-03/R-11 未纳入、lanc.exe PE 限制、C+3 冻结/C+2 保留、B04 fixed-build 非 C+3 vs C+3 旧 B04 PARTIAL）；不代签。
- **Lead**：R22 CI run `51517506048` 状态/回填（若失败/红→中止 C+4）；同步 `status/manifest.json`/`HANDOFF`/`19`/acceptance（本线未改共享/状态）；C+4 验收/关闭口径；C+4 非 release-ready；发布继续冻结（不 dev-latest/Release；`release.yml` 停用）；C+3 冻结；C+4 是否/何时成为新冻结候选由 Lead/用户定。
- **本线未做/未改**：C+3/C+2 归档未动；未改 crates/CI/package.ps1/inno.iss/install.sh（pinned 树原样）；未 GitHub upload；未发布；未写关闭/1.0/release-ready；未写 P20b/CI 通过；P0 不 waiver；L2。

## 6. 证据路径

- 归档：`C:\Users\20823\Desktop\Man大文件\candidate-c4-7539ff37\`（含 `ARCHIVE-SHA256.json`、`ARCHIVE-README.md`、`LOCAL-BUILD.md`、全部 build/smoke/icon/B04/audit 日志）。
- 本仓库：`docs/l6/repair-497-c4-internal-candidate-2026-12-24.md`、`docs/l6/repair-497-c4-archive-sha256-2026-12-24.json`（ARCHIVE-SHA256 副本）、`docs/l9.5/parallel-verify-requests-repair-497-c4-2026-12-24.md`、`docs/l6/repair-index-480-519.md` 497 行；构建脚本 `dist/c4_postprocess.ps1`。
- 本机临时（未入库）：`C:\tmp\c4-tree`（worktree）、`C:\tmp\c4-out`、`C:\tmp\c4-evidence`、`C:\tmp\c4-build-win.ps1`、`C:\tmp\c4linux.sh`、`C:\tmp\c4linux-smoke.sh`、`C:\tmp\c4-postprocess-step.log`。
- C+3/C+2 归档只读未动（C+3 `98d3fd81…`；C+2 `88ff6f05…`）；`release.yml` 未动。
