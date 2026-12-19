# §18.8 安装验收：逐条可执行化（L7p）

> 来源：`14-工具链与发布安装.md` §7.2（原文档 §18.8 的 **15 条**；release 文档写
> 16 条是误计——多出来的一条是 CI 矩阵，单列在最后）。
>
> 口径：**能在本机跑的必须是真命令 + 真证据**；需要真实平台/安装器的标
> `SKIP（原因）`，不许把"命令层能跑"写成"安装验收通过"。
>
> 状态日期：2026-12-11 初版（Windows x86_64 本机；HEAD `96626f6`，890 条测试）；
> **2026-12-19 复核**（修复 AI 280 轮；当前 HEAD 以 `status/manifest.json` 为准，tests 1406；
> 证据 `docs/l6/repair-280-install-acceptance-audit-2026-12-19.md`；本机产物见 §0.2）。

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

## 1. 15 条逐条表

| # | 验收 | 可执行命令 / 检查 | 期望 | 本机状态 |
|---:|---|---|---|---|
| 1 | Windows 双击 EXE 免管理员 | `ISCC dist\windows\inno.iss` → 干净 VM 双击 `Setup-*.exe` | 不弹 UAC；装到 `%LOCALAPPDATA%\Man` | **PARTIAL**：本机装 Inno 6.7.3，`inno.iss` 编译通过；静默安装验过（`inno-smoke.ps1` ALL PASS）；**干净 VM 双击/免 UAC 未验**；安装器打的是 slim（`dist\stage`），非 full（D53 缺口，见 §0.1） |
| 2 | Windows doctor/hello/LSP | `lanc doctor`；`lanc new hello`；`cd hello; lanc run`；LSP 发 `initialize` | `0 errors`；hello 运行；回 `serverInfo` | **PARTIAL**：2026-12-19 干净 PATH 实测 full zip：`doctor` 0 errors/0 warnings（D4/D5/D6 走包内 LLVM）、`new`+`--check`+`build`+运行 exit 0；portable slim：doctor 3 errors（`E-DOCTOR-*` 可行动）+ `--check` 0；**安装器装完的环境**待 VM；full 包为 12-12 旧构建（§0.2） |
| 3 | Windows 卸载干净/PATH 恢复/可升级 | 安装 → 卸载 → `lanc --version`；重装 → `lanc doctor` | 卸载后命令不可用；PATH 恢复；重装绿 | **PARTIAL**：`inno-smoke.ps1` 静默装/卸 ALL PASS（D61 manifest、文件/根/开始菜单/HKCU 卸载项/PATH 条目零残留，真实 PATH 隔离未动）；**干净 VM 与升级安装未验** |
| 4 | Windows arm64 | arm64 runner 跑 `doctor`/`hello` | 全绿 | SKIP：无 Windows arm64 机器/runner（Linux arm64 runner 见 #7） |
| 5 | Debian/Ubuntu `dpkg -i` | `dpkg -i man_*.deb`；`lanc doctor` | 0 errors | **PARTIAL**：deb 已存在（`man-lang_0.1.0_amd64.deb` 857,242 B；`usr/bin/lanc` ELF x86_64 2,069,448 B；control `Architecture: amd64`、无 Depends、说明 clang/ld.lld 为运行期依赖；**无私有 LLVM**）；**未在 Debian/Ubuntu 宿主/容器实跑 `dpkg -i`**（本机无 Linux/WSL；Alpine 非 Debian，不冒充） |
| 6 | Fedora/RHEL `rpm -i` | `rpm -i man-*.rpm`；`lanc doctor` | 0 errors | SKIP：本机无 `rpmbuild`/rpm；无 Fedora/RHEL 宿主（rpm 未打） |
| 7 | Linux aarch64 | aarch64 Linux runner | 全绿 | **PASS（runner 已接入，build+CLI；边界见右）**：CI `ubuntu-24.04-arm` job 实跑 green（run `50448348753`/`50448592567`：Rust 1.100.1/LLVM+LLD/Format/Build lanc/`new`/`--check`/`--emit-ir`/`fmt --check`）；`lanc build`/产物运行在 arm64 宿主=§18.4b 未交付（跳过）；Linux 全量测试按 OQ-U-01 不适用（Windows oracle） |
| 8 | `tar.zst` + `install.sh --prefix` 无 root | `tar -tf`；`sh install.sh --prefix $HOME/.local`；卸载 | 非 root 可装；卸载干净 | **PASS（QEMU+Alpine，分两段实测）**：`dist/package.sh` 产 `tar.zst` + `SHA256SUMS` + manifest（28 断言，含解包/可执行/`--version`/`--check`）→ 解包目录 `sh install.sh --prefix /tmp/inst` → 安装后 `bin/lanc --version` → `--uninstall` 清净（`docs/l7/linux-package-sh-smoke-2026-12-15.md`）；D61 安装/卸载 31 断言（`scripts/linux-install-smoke.ps1`） |
| 9 | Android `.so`（可选） | `file` / `readelf -h` / `nm -D` | 是 ELF .so、符号可见 | SKIP：L7d 未做 Android 目标，不能假装 |
| 10 | `lanc target add` + `lanc build --target` | 见 §0 | target 列表出现；产物机器类型正确（`.elf`） | **PASS（本机）**：aarch64 ELF `EM_AARCH64` |
| 11 | 离线安装可用 | 断网；`lanc target add --file <目录|.tar>`；重跑 | 成功；`doctor --target` 绿 | SKIP：本机无网络隔离环境；`--file` 单测已覆盖 |
| 12 | 不依赖系统 LLVM（全量）；slim 缺 LLVM 报错 | 全量包在无 LLVM 的 PATH 跑 `doctor`；slim 包同跑 | 全量绿；slim 给出可行动错误码 | **PARTIAL（2026-12-19 实测）**：full zip（12-12 构建）在 PATH 仅 System32/Windows、无 MAN_LLVM 下 `doctor` 0 errors（D4/D5/D6 → 包内 LLVM）、hello 构建+运行成功；slim portable 同环境 `E-DOCTOR-LLVM`/`E-DOCTOR-LLD`/`E-DOCTOR-CLANG` 3 errors + 建议（`--check` 仍 0；`build` 报“跑不了 clang”）；**但当前 HEAD 的 full 包不存在、Windows full 未进发布流程**（见 §0.1 发现 1）；installer/deb 为 slim（D53 缺口） |
| 13 | 安装包不含编辑器/UI 库/系统源码 | `tar -tf`/`Get-ChildItem` 审计包内容 | 无 `Man编辑器开发`/`Man应用ui库`/`Pure系统开发`/`.git` | **PASS（2026-12-19 复核）**：portable 7 文件、full 449 文件、deb 11 条目，均无编辑器/UI 库/系统源码/.git（四产品边界见 D50）；full 含私有 LLVM/CRT/SDK 库，属工具链自身 |
| 14 | SHA256SUMS/签名/SBOM/LICENSE | `Get-FileHash`/`sha256sum -c`；签名验证；SBOM 文件 | 校验通过；签名可验；SBOM/LICENSE 在包内 | **PARTIAL**：portable zip hash = `SHA256SUMS` ✓；full/deb hash 与 dev-latest asset digest 一致但**不在 `SHA256SUMS`**；full/slim manifest 每文件 sha256；`sbom.spdx.json` SPDX-2.3/MIT；**LICENSE=MIT 在包内**；**签名按 D48 1.0 不做**（发布说明写明，不算签名） |
| 15 | 包体积预算 | `Get-Item`/`du -sh` | 全量 <800MB；slim <80MB；target 20–150MB | **PARTIAL**：full zip 149,038,027 B（~142MB <800MB）✓、slim portable 922,473 B（<80MB）✓、deb 857,242 B、Inno 2.77MB；**target 包 20–150MB 未产**（§18.4b 未交付）；体积按压缩包计（解压后 full 446MB） |
| 16 | 安装完整性/可启动 smoke（Windows 安装后 `lanc doctor`/`hello`） | 见 #1/#2 | 安装后可用 | **PARTIAL**：`inno-smoke.ps1` 覆盖静默装/卸与 doctor；干净 VM 未验；安装器为 slim（需系统 LLVM 或另装 full） |

> 注：上表 #16 与“额外的 CI 矩阵”不同；§18.8 正文列 15 条 +#16（安装后 smoke），CI 矩阵单列在 §2。

## 2. 额外的 CI 矩阵（不是 §18.8 的 15 条）

| 项 | 要求 | 状态 |
|---|---|---|
| CI | Windows x64/arm64 + Linux x64/aarch64 的 build/test/install smoke | **Linux x64 + Linux arm64 + Windows x64 已实跑绿**（`.github/workflows/ci.yml`：`windows-latest` 全量套件/打包/smoke；`ubuntu-latest` build+CLI/build smoke；`ubuntu-24.04-arm` build+CLI/check/emit-ir/fmt，2026-12-19 接入）；Windows arm64 runner 未加（无宿主）；Linux aarch64 全量测试按 OQ-U-01 不适用；证据 `docs/l6/repair-279-ci-arm64-2026-12-19.md` + `docs/l9.5/ci-runs-2026-12-16.md` |

## 3. 结论（不粉饰；2026-12-19 复核）

- **PASS**：#7（Linux arm64 runner，build+CLI；产物构建=§18.4b）、#8（QEMU+Alpine tar.zst/install.sh）、#10（交叉 target build）、#13（包内容审计：portable/full/deb 均干净）。
- **PARTIAL**：
  - #2/#12：full zip 在**干净 PATH**（无系统 LLVM/VS）下 doctor 0 errors + hello build/run 成功；slim 给出可行动 `E-DOCTOR-*`；**但** full zip 是 12-12 旧构建（manifest `47dc7a0`；`--version` commit unknown）、当前 HEAD 的 Windows full 包不存在、Windows full 未进 `release.yml`（dev-latest 仍 12-12）且无 `dist/package-full.ps1`；installer/deb 仍 slim → D53“默认 full”未达；
  - #14：portable hash 有 `SHA256SUMS`；full/deb 只有 asset digest（不在仓库 `SHA256SUMS`）；manifest 每文件 sha256 + SPDX SBOM + MIT LICENSE 齐；**签名按 D48 不做**；
  - #15：full/slim 实测达标；target 包未产（§18.4b）；
  - #5：deb 已打（amd64、slim、无 Depends），**未在 Debian/Ubuntu 实跑 `dpkg -i`**；
  - #1/#3/#16：Inno 静默装/卸 ALL PASS（`inno-smoke.ps1`）；**干净 VM 双击/免 UAC/升级**未验；安装器为 slim。
- **SKIP**：#4（Windows arm64 无宿主）、#6（无 rpmbuild/Fedora 宿主）、#9（Android 目标未做）、#11（无网络隔离环境）。
- **发布/打包缺口（2026-12-19 发现，交主线/后续）**：① Windows full 不随 `release.yml` 构建/上传（dev-latest 仍 12-12）；② 无 `dist/package-full.ps1`（Windows full 不可复现构建）；③ Inno/deb 是 slim，与 D53“对外默认 full 自包含”不一致；④ full zip `--version` 未带 commit（manifest 有 `commit`）；⑤ `SHA256SUMS` 未覆盖 full/deb/Inno。
- 1.0 冻结前要把上表 **全部变绿**，或逐条写 waiver（写进发布说明）。以上缺口已同步 `Man语言开发\规划清单\Man语言-待修清单.md`（§3.2 §18.8 条 + 交主线发现）。
