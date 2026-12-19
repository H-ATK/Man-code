# §18.8 安装验收：逐条可执行化（L7p）

> 来源：`14-工具链与发布安装.md` §7.2（原文档 §18.8 的 **15 条**；release 文档写
> 16 条是误计——多出来的一条是 CI 矩阵，单列在最后）。
>
> 口径：**能在本机跑的必须是真命令 + 真证据**；需要真实平台/安装器的标
> `SKIP（原因）`，不许把"命令层能跑"写成"安装验收通过"。
>
> 状态日期：2026-12-11 初版（Windows x86_64 本机；HEAD `96626f6`，890 条测试）；
> **2026-12-19 复核**（修复 AI 280 轮；当时 tests 1406；证据 `docs/l6/repair-280-install-acceptance-audit-2026-12-19.md`）；
> **2026-12-19 二次复核（修复 AI 285 轮；发布流程已补齐）**：Windows full 进入 `release.yml`、构建注入 commit、
> `SHA256SUMS` 覆盖全部 Windows 资产；证据 `docs/l6/repair-284-windows-full-release-and-sums-2026-12-19.md` +
> 本文件 §0.3；当前 HEAD/tests 以 `status/manifest.json` 为准（R16 门 1421）。

## 0. 本机可执行证据（已经跑过）

```powershell
$lanc = "target\debug\lanc.exe"

# #10：target 登记 + 交叉包构建
& $lanc target add aarch64-unknown-none
& $lanc new hello
cd hello
& $lanc build --target aarch64-unknown-none --freestanding
llvm-readobj --file-headers target\hello.elf    # EM_AARCH64；扩展名是 .elf

# #12：doctor 的 LLVM/自检项
& $lanc doctor                                  # 0 errors；D4 检查 LLVM

# 交叉目标 smoke（#10 的旁证）
scripts\cross-smoke.ps1                         # aarch64/riscv64 出码+链接 PASS

# 便携包（#2/#13/#14/#15 的旁证）
powershell -File dist\package.ps1
# dist\out\man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip
#   752,898 bytes；SHA256SUMS 与 zip 实际 hash 一致
#   内容只有：bin/lanc.exe、README.md、mans.toml、manifest.json、sbom.spdx.json
#   sbom.spdx.json 是 SPDX-2.3（3 个文件；license=NOASSERTION）
#   解压后 bin\lanc.exe doctor -> 0 errors（D16 校验 4 个文件）
```

## 0.1 2026-12-19 复核：本机包实测（干净 PATH；无系统 LLVM/VS）

> 产物为仓库 `dist\out\` 现有包（**构建期早于当前 HEAD**，见 §0.2 的 commit 标注）；命令/输出摘录见
> `docs/l6/repair-280-install-acceptance-audit-2026-12-19.md`。PATH 仅 `C:\Windows\System32;C:\Windows`，
> `MAN_LLVM`/`MAN_HOME` 未设。

| 包 | 大小 | 内容 | 干净 PATH 实测 |
|---|---:|---|---|
| `man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip` | 149,038,027 B | 449 文件：`bin/lanc.exe`、`lib/man/llvm/bin/*`（clang/ld.lld/lld-link/llvm-as/llvm-dwarfdump/…）、`lib/man/msvc/`（CRT/SDK 库）、LICENSE/manifest/mans.lock/mans.toml/README/sbom | `--version` 打印 `LLVM 23.1.7`；**doctor：D4/D5/D6 全部落到包内 `lib\man\llvm\bin\*`，0 errors 0 warnings**；`lanc new hello` + `--check` + **`lanc build`（exit 0，产出 `target\hello.exe`）+ 运行（exit 0）** |
| `man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip` | 922,473 B | 7 文件：`bin/lanc.exe` + LICENSE/manifest/mans.lock/mans.toml/README/sbom | `--version` 打印 `LLVM 未找到（doctor 的 D4 会说明怎么装）`；**doctor：D4/D5/D6 各 FAIL 且带 `E-DOCTOR-LLVM`/`E-DOCTOR-LLD`/`E-DOCTOR-CLANG` + 可行动建议（3 errors 0 warnings）**；`--check` 仍 exit 0；`lanc build` 失败（`错误：跑不了 clang：program not found` + `构建失败（编译驱动退出码 1）`） |
| `man-lang_0.1.0_amd64.deb` | 857,242 B | `usr/bin/lanc`（ELF x86_64，2,069,448 B）+ man/lanc 文档；control：`Architecture: amd64`，说明“只装 lanc 驱动；clang/ld.lld 是运行期依赖”（**无 Depends 字段**）；**无私有 LLVM**（slim 形态） | 未在 Debian/Ubuntu 实跑 `dpkg -i`（本机无 Linux/WSL；Alpine 非 Debian，不冒充） |
| `ManLang-Setup-0.1.0-x64.exe` | 2,772,637 B | Inno 安装包；`inno.iss` 的 `Source:` 指向 `dist\stage\*`（= slim 便携包 6 文件：lanc.exe+README/mans.toml/manifest，无 LLVM） | `inno-smoke.ps1` 静默装/卸 ALL PASS（既有；2026-12-13）；**清楚路径/干净 VM 双击未验** |

包内容审计（#13）：full 449 文件 / slim 7 文件，**均无** `Man编辑器开发`/`Man应用ui库`/`Pure系统开发`/`.git`（bad=0）。
校验（#14）：portable zip 的 sha256 = `dist\out\SHA256SUMS` 记录值；**full zip（`8dfcfb91…`）与 deb（`ce80dae4…`）不在 `SHA256SUMS` 里**（与 dev-latest asset digest 一致，但仓库内无记录）；full/slim 的 `manifest.json` 含每文件 sha256（448/6 项）+ `llvm_bundled/llvm/crt` 字段；`sbom.spdx.json` 为 SPDX-2.3、license=MIT；LICENSE（MIT）在包内。

**复核发现（发布/打包流程缺口；待修“交主线/后续”）**：
1. **Windows full 包未进发布流程**：`.github/workflows/release.yml` 只构建/上传 Linux full（`linux-full (ubuntu)` → `dev-latest`）；Windows full zip 仍是 **2026-12-12** 的旧包（manifest `commit=47dc7a0`；dev-latest 资产 `updated_at=2026-12-12`），且仓库**没有**可复现的 `dist/package-full.ps1`（当时 ad hoc 产出）；
2. **安装器/deb 是 slim 形态（非 full）**：`inno.iss` 打 `dist\stage`（无 LLVM）、deb 无私有 LLVM 且 control 无 Depends → 与 D53 “对外默认 full 自包含”不一致（AGENTS 已列“`dist/package.ps1` 仍只打 slim”缺口；现补：Inno/deb 同样 slim，Windows full 单独成 zip 未进安装器/发布流程）；
3. **commit 可追溯**：full zip 的 manifest 写 `commit=47dc7a0`，但 `bin\lanc.exe --version` 打印 `commit unknown`（构建时未烘入 MAN_COMMIT；Linux full 由 release.yml 传 `MAN_COMMIT=$GITHUB_SHA`）；slim portable manifest `commit=9ccf705`（2026-12-13）；
4. `SHA256SUMS` 只列 portable zip（full/deb/Inno 未列）。

## 0.2 复核所用产物（构建期早于当前 HEAD；按 manifest commit 标注）

- full zip：`dist\out\man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip`，manifest `commit=47dc7a0`，`kind=portable-zip-full`，`llvm_bundled=true`；
- slim portable zip：`dist\out\man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip`，manifest `commit=9ccf705`，`kind=portable-zip`；
- deb：`dist\out\man-lang_0.1.0_amd64.deb`（sha256 `ce80dae4c4c2fa435905f9a9d7530a83ab53940a21512bf11199bddb2d501420`）；
- Inno：`dist\out\ManLang-Setup-0.1.0-x64.exe`（sha256 `9cda4c15a626f6ec5458dcf2d70d15b2c5fda73e5d85722d4b35c8755f70e2fc`）；
- **当前 HEAD 构建的 Windows full 包尚不存在**（见 §0.1 发现 1）→ 新代码的 full 包无干净环境证据，故 #12 仍 PARTIAL。
  （**285 更新**：此条已被 §0.3 取代——Windows full 现由 `release.yml` 每次随 main 构建、上传并做干净 PATH sanity。）

## 0.3 2026-12-19 二次复核：发布流程补齐（284–285 轮，已实测）

> 284 轮提交 `505805c`/`60d8a7d`；证据 `docs/l6/repair-284-windows-full-release-and-sums-2026-12-19.md`。
> 以下均来自 release 实跑 + dev-latest 资产查询（API）与本机快照干净 PATH 实测。

**发布流程（`.github/workflows/release.yml`）**
- `windows-full (windows)`：LLVM 23.1.7 Windows tar.xz → `dist/package.ps1 -Full -LlvmBin $LLVM_BIN -Commit $GITHUB_SHA`（私有 LLVM 6 工具 + MSVC/UCRT/SDK libs + SBOM/manifest）→ **干净 PATH sanity**（`PATH=C:\Windows\System32;C:\Windows`；清 `MAN_LLVM`/`MAN_HOME`）：manifest `kind=portable-zip-full`/`llvm=23.1.7`/`commit=$GITHUB_SHA`/`crt` bundled/`llvm_bundled`；`--version` 含 `LLVM 23.1.7` + `commit $GITHUB_SHA`；`doctor` **0 errors, 0 warnings**；`new/check/build/run hello` exit 0 → 上传 `*-full.zip` + 重建 `SHA256SUMS`（由 dev-latest Windows 资产 digest，含 full/portable/deb/Inno）；
- `linux-full (ubuntu)`：`cargo build` 注入 `MAN_COMMIT=${{ github.sha }}` + sanity 校验 `commit $GITHUB_SHA`；上传 `-full.tar.gz` + `SHA256SUMS-linux`；
- `dist/package.ps1`：`-Commit`/构建注入 `MAN_COMMIT`（`--version`、`env --json` 不再 `commit unknown`）/`-LlvmBin` 注入 PATH/`SHA256SUMS` 合并更新（本地 full+portable 两行）；
- `scripts/publish-artifacts.ps1`：新增 `-UpdateSums`，并在上传后由 dev-latest 资产 digest 重建+上传 `SHA256SUMS`（285 实测：`-UpdateSums` exit 0，3 行 324 B）。

**release 实跑（`dev-latest`，2026-12-19）**
| run | 提交 | 结果 |
|---|---|---|
| `50455598540` | `505805c` | `linux-full` + `windows-full` 双 success；Windows full 153,096,900 B（`637d3533…`）；暴露旧远端 `SHA256SUMS` 仅 full 行 → 二改 |
| `50456358839` | `60d8a7d` | 双 success；Windows full 153,096,901 B（`7ff1e2fc…`）；`SHA256SUMS` **324 B / 3 行**（deb+full+portable） |
| `50456898785` | R16 收口 `1113001` | release success；Windows full 153,097,601 B（`ac758e5f…`，06:57:46Z）、Linux full 173,713,357 B（`262d904e…`）；`SHA256SUMS` 3 行（`ac758e5f…` + `ce80dae4…` + `baee3aba…`）、`SHA256SUMS-linux` 1 行（`262d904e…`） |

**当前 dev-latest 资产（2026-12-19 16:33 查询，release `50465216369` / `1ca78ba`）**：`linux-full.tar.gz` **173,715,617 B**（08:29:13Z，`58c5868e…`）、`windows-full.zip` **153,100,098 B**（08:31:15Z，`54e6ef24…`）、**`ManLang-Setup-0.1.0-x64.exe` 89,563,185 B**（08:31:14Z，`0cfd86c9…`，Inno full）、`windows-portable.zip` 834,480 B（12-12，`baee3aba…`）、`man-lang_0.1.0_amd64.deb` 857,242 B（12-12，`ce80dae4…`）、`SHA256SUMS` **419 B（4 行）**、`SHA256SUMS-linux` 106 B。后续 R21 收口 release `50465837716`（`55393dd`，含 286f）**success**，dev-latest 刷新为 R21 构建：`ManLang-Setup-0.1.0-x64.exe` **89,569,891 B**、windows full 153,101,142 B、linux full 173,718,020 B（`SHA256SUMS` 仍 419 B/4 行）。

**本机全新 full 构建复核（快照 `C:\tmp\man-origin-282` @ `ddd33e7`，`-Commit ddd33e7`）**：`dist/package.ps1 -Full -LlvmBin C:\Users\20823\llvm\bin` → full zip **149,624,882 B**（`87eb8e2f…`；manifest `commit=ddd33e7`、`crt=bundled`、448 files）；解压 449 文件、bad=0（无编辑器/UI 库/Pure/.git）；干净 PATH：`--version`=`lanc 0.1.0 (commit ddd33e7)` / `LLVM 23.1.7`、`env --json` commit=ddd33e7、doctor **0/0**（D4/D5/D6 包内 LLVM；D16 448 文件）、hello new/check/build/run exit 0。

**Inno 安装器 full 化（286）**：`inno.iss` 增 full 载荷（`lib\man\llvm\*`、`lib\man\msvc\*` + LICENSE/mans.lock/sbom）、ASCII 图标名、卸载空目录；`inno-smoke.ps1 -Full` 实测 ALL PASS → `ManLang-Setup-0.1.0-x64.exe` **89,474,700 B**（full stage 449 文件/446MB 压缩）；静默装/卸零残留；干净 PATH `--version`（含 commit）/doctor 0/0/hello exit 0；release `windows-full` 增加 Inno（choco 安装）+ `inno-smoke -Full` + 上传安装器与含安装器行的 `SHA256SUMS`；**实跑 `50465216369`（`1ca78ba`）双绿**：runner 上 `inno-smoke -Full` 通过、上传 `ManLang-Setup-0.1.0-x64.exe` **89,563,185 B**（`0cfd86c9…`），`SHA256SUMS` 419 B/4 行含安装器行。首跑至五跑连续暴露 runner 环境差异（裸 `powershell.exe` 不在路径、helper 用 `Get-FileHash` 受 pwsh7 `PSModulePath` 影响、8.3 短/长路径比较），逐层修复后才绿；全程未放宽断言（见 `docs/l6/repair-286-inno-full-installer-2026-12-19.md` §3b）。

**仍未做（§18.8 剩余）**：**deb 仍 slim**（`make-deb.py` 仅 lanc+docs，无私有 LLVM；D53 未达 → full deb 或 waiver）；干净 Windows VM 双击/免 UAC/升级未验；Debian/Ubuntu `dpkg -i`、rpm、Windows arm64、Android、网络隔离、target 包 §18.4b、干净 Linux full 端到端（release 资产本机下载受限；QEMU+Alpine tar.zst/install.sh 已 PASS）。

## 1. 15 条逐条表

| # | 验收 | 可执行命令 / 检查 | 期望 | 本机状态 |
|---:|---|---|---|---|
| 1 | Windows 双击 EXE 免管理员 | `ISCC dist\windows\inno.iss` → 干净 VM 双击 `Setup-*.exe` | 不弹 UAC；装到 `%LOCALAPPDATA%\Man` | **PARTIAL**：本机装 Inno 6.7.3，`inno.iss` 编译通过；静默安装验过（`inno-smoke.ps1` ALL PASS）；**干净 VM 双击/免 UAC 未验**；**286：安装器已 full 化**（`inno.iss` 含私有 LLVM/CRT + LICENSE/mans.lock/sbom；`ManLang-Setup-0.1.0-x64.exe` **89,474,700 B**；`inno-smoke -Full` ALL PASS：静默装/卸、full 载荷、干净 PATH doctor 0/0 + hello、零残留；**release 实跑 `50465216369` 双绿**：`windows-full` 构建并上传 `ManLang-Setup-0.1.0-x64.exe`（**89,563,185 B**，digest `0cfd86c9…`，SHA256SUMS 含该行），§0.3）；**干净 Windows VM 双击/免 UAC/升级仍未验** |
| 2 | Windows doctor/hello/LSP | `lanc doctor`；`lanc new hello`；`cd hello; lanc run`；LSP 发 `initialize` | `0 errors`；hello 运行；回 `serverInfo` | **PARTIAL（285 更新）**：full 包现由 `release.yml` 构建并随 dev-latest 发布（R16 构建 153,097,601 B；每轮 CI 干净 PATH sanity：`doctor` 0/0 + `new/check/build/run` exit 0，§0.3）；本机快照新 full 干净 PATH 实测同一套通过；portable slim：doctor 3 errors（`E-DOCTOR-*` 可行动）+ `--check` 0；**安装器装完的环境/干净 VM** 待验；安装器仍 slim |
| 3 | Windows 卸载干净/PATH 恢复/可升级 | 安装 → 卸载 → `lanc --version`；重装 → `lanc doctor` | 卸载后命令不可用；PATH 恢复；重装绿 | **PARTIAL**：`inno-smoke.ps1` 静默装/卸 ALL PASS（D61 manifest、文件/根/开始菜单/HKCU 卸载项/PATH 条目零残留，真实 PATH 隔离未动）；**干净 VM 与升级安装未验**；286：full 安装器 `inno-smoke -Full` 静默装/卸 ALL PASS（full 载荷 9 项、安装根含 `lib` 零残留、PATH 精确恢复）；**release `50465216369` 在 runner 上实跑同一 smoke 通过**（见 §0.3） |
| 4 | Windows arm64 | arm64 runner 跑 `doctor`/`hello` | 全绿 | SKIP：无 Windows arm64 机器/runner（Linux arm64 runner 见 #7） |
| 5 | Debian/Ubuntu `dpkg -i` | `dpkg -i man_*.deb`；`lanc doctor` | 0 errors | **PARTIAL**：deb 已存在（`man-lang_0.1.0_amd64.deb` 857,242 B；`usr/bin/lanc` ELF x86_64 2,069,448 B；control `Architecture: amd64`、无 Depends、说明 clang/ld.lld 为运行期依赖；**无私有 LLVM**）；**未在 Debian/Ubuntu 宿主/容器实跑 `dpkg -i`**（本机无 Linux/WSL；Alpine 非 Debian，不冒充） |
| 6 | Fedora/RHEL `rpm -i` | `rpm -i man-*.rpm`；`lanc doctor` | 0 errors | SKIP：本机无 `rpmbuild`/rpm；无 Fedora/RHEL 宿主（rpm 未打） |
| 7 | Linux aarch64 | aarch64 Linux runner | 全绿 | **PASS（runner 已接入，build+CLI；边界见右）**：CI `ubuntu-24.04-arm` job 实跑 green（run `50448348753`/`50448592567`：Rust 1.100.1/LLVM+LLD/Format/Build lanc/`new`/`--check`/`--emit-ir`/`fmt --check`）；`lanc build`/产物运行在 arm64 宿主=§18.4b 未交付（跳过）；Linux 全量测试按 OQ-U-01 不适用（Windows oracle） |
| 8 | `tar.zst` + `install.sh --prefix` 无 root | `tar -tf`；`sh install.sh --prefix $HOME/.local`；卸载 | 非 root 可装；卸载干净 | **PASS（QEMU+Alpine，分两段实测）**：`dist/package.sh` 产 `tar.zst` + `SHA256SUMS` + manifest（28 断言，含解包/可执行/`--version`/`--check`）→ 解包目录 `sh install.sh --prefix /tmp/inst` → 安装后 `bin/lanc --version` → `--uninstall` 清净（`docs/l7/linux-package-sh-smoke-2026-12-15.md`）；D61 安装/卸载 31 断言（`scripts/linux-install-smoke.ps1`） |
| 9 | Android `.so`（可选） | `file` / `readelf -h` / `nm -D` | 是 ELF .so、符号可见 | SKIP：L7d 未做 Android 目标，不能假装 |
| 10 | `lanc target add` + `lanc build --target` | 见 §0 | target 列表出现；产物机器类型正确（`.elf`） | **PASS（本机）**：aarch64 ELF `EM_AARCH64` |
| 11 | 离线安装可用 | 断网；`lanc target add --file <目录|.tar>`；重跑 | 成功；`doctor --target` 绿 | SKIP：本机无网络隔离环境；`--file` 单测已覆盖 |
| 12 | 不依赖系统 LLVM（全量）；slim 缺 LLVM 报错 | 全量包在无 LLVM 的 PATH 跑 `doctor`；slim 包同跑 | 全量绿；slim 给出可行动错误码 | **PASS（285 复核；边界：installer/deb 仍 slim）**：full 包由 `release.yml` 构建，CI 每轮在**干净 PATH**（System32/Windows、无 MAN_LLVM/MAN_HOME）sanity：manifest `crt=bundled`/`llvm_bundled`、`doctor` 0 errors/0 warnings（D4/D5/D6 → 包内 LLVM）、hello 构建+运行 exit 0（§0.3，run `50455598540`/`50456358839`/`50456898785`）；本机快照新 full 同环境实测通过；slim portable 同环境 `E-DOCTOR-LLVM`/`E-DOCTOR-LLD`/`E-DOCTOR-CLANG` 3 errors + 建议（`--check` 仍 0；`build` 报“跑不了 clang”）；**边界**：Inno/deb 仍是 slim（#1/#16/D53 缺口），非 full 包 |
| 13 | 安装包不含编辑器/UI 库/系统源码 | `tar -tf`/`Get-ChildItem` 审计包内容 | 无 `Man编辑器开发`/`Man应用ui库`/`Pure系统开发`/`.git` | **PASS（285 复核）**：portable 7 文件、full 449 文件（新本地 full 449 文件 bad=0；release full 同脚本构建）、deb 11 条目，均无编辑器/UI 库/系统源码/.git（四产品边界见 D50）；full 含私有 LLVM/CRT/SDK 库，属工具链自身 |
| 14 | SHA256SUMS/签名/SBOM/LICENSE | `Get-FileHash`/`sha256sum -c`；签名验证；SBOM 文件 | 校验通过；签名可验；SBOM/LICENSE 在包内 | **PASS（286 复核；边界：签名按 D48 不做）**：`SHA256SUMS` 由 release Windows job 从 dev-latest 资产 digest 重建 → **419 B / 4 行**（deb `ce80dae4…`、full `54e6ef24…`、portable `baee3aba…`、**`ManLang-Setup-0.1.0-x64.exe` `0cfd86c9…`**，逐行与资产 digest 一致；§0.3）；`SHA256SUMS-linux` 含 Linux full（`58c5868e…`）；`dist/package.ps1`/`publish-artifacts.ps1 -UpdateSums` 本地/上传亦维护合并；full/slim manifest 每文件 sha256；`sbom.spdx.json` SPDX-2.3/MIT；**LICENSE=MIT 在包内**；**签名按 D48 1.0 不做**（发布说明已写明，不算签名） |
| 15 | 包体积预算 | `Get-Item`/`du -sh` | 全量 <800MB；slim <80MB；target 20–150MB | **PARTIAL（286 更新）**：dev-latest full zip **153,100,098 B**（~146MB <800MB）✓、本机新构建 149,624,882 B（~143MB）✓、slim portable 834,480 B（dev-latest；本机 922,473 B，<80MB）✓、deb 857,242 B、**Inno full 89,563,185 B（release 构建；本机 89,474,700 B；~85MB）✓**（旧 slim 2.77MB）；**target 包 20–150MB 未产**（§18.4b 未交付）；体积按压缩包计（解压后 full ~446MB） |
| 16 | 安装完整性/可启动 smoke（Windows 安装后 `lanc doctor`/`hello`） | 见 #1/#2 | 安装后可用 | **PARTIAL（286 更新）**：`inno-smoke -Full` 覆盖“静默安装 → 干净 PATH `--version`/`doctor` 0/0/`new/check/build/run hello` → 静默卸载零残留”**ALL PASS**；**release `50465216369` 在 GitHub runner 上实跑通过并上传 `ManLang-Setup-0.1.0-x64.exe`（89,563,185 B）**；安装器已 full（私有 LLVM/CRT）；**干净 VM 安装后 smoke 仍未验** |

> 注：上表 #16 与“额外的 CI 矩阵”不同；§18.8 正文列 15 条 +#16（安装后 smoke），CI 矩阵单列在 §2。

## 2. 额外的 CI 矩阵（不是 §18.8 的 15 条）

| 项 | 要求 | 状态 |
|---|---|---|
| CI | Windows x64/arm64 + Linux x64/aarch64 的 build/test/install smoke | **Linux x64 + Linux arm64 + Windows x64 已实跑绿**（`.github/workflows/ci.yml`：`windows-latest` 全量套件/打包/smoke；`ubuntu-latest` build+CLI/build smoke；`ubuntu-24.04-arm` build+CLI/check/emit-ir/fmt，2026-12-19 接入）；**发布矩阵（`.github/workflows/release.yml`，284 起）**：`linux-full (ubuntu)` + `windows-full (windows)` 双 job 实跑成功（run `50455598540`/`50456358839`/`50456898785`；含干净 PATH full sanity、commit 校验、`SHA256SUMS` 重建/合并）；Windows arm64 runner 未加（无宿主）；Linux aarch64 全量测试按 OQ-U-01 不适用；证据 `docs/l6/repair-279-ci-arm64-2026-12-19.md`、`docs/l6/repair-284-windows-full-release-and-sums-2026-12-19.md`、`docs/l9.5/ci-runs-2026-12-16.md` |

## 3. 结论（不粉饰；2026-12-19 二次复核）

- **PASS（285）**：#7（Linux arm64 runner，build+CLI；产物构建=§18.4b）、#8（QEMU+Alpine tar.zst/install.sh）、#10（交叉 target build）、**#12**（full 由 release 构建 + 干净 PATH CI sanity：doctor 0/0、hello build+run；slim 给出可行动 `E-DOCTOR-*`；边界：installer/deb 仍 slim）、#13（包内容审计：portable/full/deb 均干净；新本地 full 449 文件 bad=0）、**#14**（`SHA256SUMS` 3 行覆盖 deb+full+portable 且与资产 digest 一致；`SHA256SUMS-linux` 覆盖 Linux；SBOM/LICENSE 在包内；**签名按 D48 不做**）。
- **PARTIAL**：
  - #2：full/干净 PATH 已由 release 持续验证；**安装器装完的环境/干净 VM 双击/免 UAC** 未验；安装器仍 slim；
  - #1/#3/#16：Inno 静默装/卸 ALL PASS（`inno-smoke.ps1`）；**干净 VM 双击/免 UAC/升级**未验；安装器为 slim（需另装 full）；
  - #5：deb 已打（amd64、slim、无 Depends），**未在 Debian/Ubuntu 实跑 `dpkg -i`**；
  - #15：full/slim 实测达标（full 153,097,601 B）；**target 包未产**（§18.4b）。
- **SKIP**：#4（Windows arm64 无宿主）、#6（无 rpmbuild/Fedora 宿主）、#9（Android 目标未做）、#11（无网络隔离环境）。
- **发布/打包缺口（280 发现 → 284–286 复核）**：① Windows full 未进 `release.yml` → **已修**（`windows-full` job，双绿）；② 记“无 `dist/package-full.ps1`” → **更正**（`dist/package.ps1 -Full` 已有，284 补 `-Commit`/PATH/合并）；③ **Inno 已修（286）**：安装器 full 化（本机 `inno-smoke -Full` ALL PASS；**release `50465216369` 在 runner 上实跑通过**，`ManLang-Setup-0.1.0-x64.exe` 89,563,185 B 上 dev-latest，`SHA256SUMS` 4 行含安装器）；**deb 仍 slim**（D53 未达 → full deb 或 waiver，**仍开放**）；④ full `--version` commit unknown → **已修**（构建注入 `MAN_COMMIT`；两 full 均校验）；⑤ `SHA256SUMS` 未覆盖 full/deb/Inno → **已修**（由 dev-latest 资产 digest 重建；含安装器行；`publish-artifacts.ps1 -UpdateSums` 维持）。
- **仍开放（平台/宿主/安装器类）**：**deb 默认 full（D53）或 waiver**；干净 Windows VM 端到端；Debian/Ubuntu `dpkg -i`；rpm（无 rpmbuild/Fedora）；Windows arm64；Android（可选）；网络隔离；target 包 §18.4b；干净 Linux full 端到端（QEMU+Alpine tar.zst/install.sh 已 PASS；release 资产本机下载受限）。
- 1.0 冻结前要把上表 **全部变绿**，或逐条写 waiver（写进发布说明）；当前剩余均为平台/宿主/安装器形态类。以上缺口已同步 `Man语言开发\规划清单\Man语言-待修清单.md`（§3.2 §18.8 条 + 交主线发现）。
