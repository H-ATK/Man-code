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
> **2026-12-19 三次复核（修复 AI 287 轮；D53 打包全形态 full 化）**：Linux 默认 **full `.deb`**（`--full-tree`；私有 LLVM/LLD 在 `/usr/lib/man-lang`，`/usr/bin/lanc` 启动器）进入 `release.yml`；ubuntu runner 实跑 `dpkg -i` → 干净 env `--version`/doctor 0/0/hello → `dpkg -r`；`SHA256SUMS-linux` = tar+deb 2 行；证据 `docs/l6/repair-287-full-deb-2026-12-19.md`。
> **2026-12-19 四次复核（修复 AI 290 轮；full `.rpm` 加入发布 + 发布串行化）**：`make-rpm.py --full-tree`（同一 `/usr/lib/man-lang` 布局 + `/usr/bin/lanc` 启动器；`Requires: glibc`）→ `rpmbuild -bb`；linux job 实跑 `rpm -qpl`/`--requires` + `rpm2cpio|cpio` 解包干净 env doctor/hello + `rpm --root` 安装/查询/卸载；`windows-full: needs: linux-full` + `concurrency` 串行化修复发布竞态；`SHA256SUMS` 5 行 / `SHA256SUMS-linux` 3 行；证据 `docs/l6/repair-290-full-rpm-2026-12-19.md`；当前 HEAD/tests 以 `status/manifest.json` 为准（R24 门 1435）。
> **2026-12-19 五次复核（修复 AI 312 轮；R36 收口/dev-latest/CI 核对；未重跑打包/安装器）**：R36 收口 `5af7b17`（官方门 1491；P-51 最终测试 **1493**）；23:41 核对 dev-latest **一致**（`SHA256SUMS` 5/5、`SHA256SUMS-linux` 3/3；= 310 `1b7ee4e` release），R36 收口 release 随后覆盖（23:51 中间态，最终态见 §0.4 00:57 复核）；R35 release `3ca50ca` 为并发取消（非失败）；开放项不变 → 详见 §0.4；当前 HEAD/tests 以 `status/manifest.json` 为准。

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

**当前 dev-latest 资产（2026-12-19 18:25 查询，release `50474888945` / `75597f4`）**：`man-lang-0.1.0-1.x86_64.rpm`（**full**）**129,137,226 B**（10:19:23Z，`da5ab425…`）、`man-lang_0.1.0_amd64.deb`（full）172,551,162 B（`07e5ab56…`）、`linux-full.tar.gz` 173,737,011 B（`51f32b8b…`）、`windows-full.zip` 153,135,812 B（`933d4665…`）、`ManLang-Setup-0.1.0-x64.exe` 89,574,376 B（`5ab74a00…`）、`windows-portable.zip` 834,480 B（12-12，`baee3aba…`）、`SHA256SUMS` **514 B（5 行）**、`SHA256SUMS-linux` **291 B（3 行）**。

**本机全新 full 构建复核（快照 `C:\tmp\man-origin-282` @ `ddd33e7`，`-Commit ddd33e7`）**：`dist/package.ps1 -Full -LlvmBin C:\Users\20823\llvm\bin` → full zip **149,624,882 B**（`87eb8e2f…`；manifest `commit=ddd33e7`、`crt=bundled`、448 files）；解压 449 文件、bad=0（无编辑器/UI 库/Pure/.git）；干净 PATH：`--version`=`lanc 0.1.0 (commit ddd33e7)` / `LLVM 23.1.7`、`env --json` commit=ddd33e7、doctor **0/0**（D4/D5/D6 包内 LLVM；D16 448 文件）、hello new/check/build/run exit 0。

**Inno 安装器 full 化（286）**：`inno.iss` 增 full 载荷（`lib\man\llvm\*`、`lib\man\msvc\*` + LICENSE/mans.lock/sbom）、ASCII 图标名、卸载空目录；`inno-smoke.ps1 -Full` 实测 ALL PASS → `ManLang-Setup-0.1.0-x64.exe` **89,474,700 B**（full stage 449 文件/446MB 压缩）；静默装/卸零残留；干净 PATH `--version`（含 commit）/doctor 0/0/hello exit 0；release `windows-full` 增加 Inno（choco 安装）+ `inno-smoke -Full` + 上传安装器与含安装器行的 `SHA256SUMS`；**实跑 `50465216369`（`1ca78ba`）双绿**：runner 上 `inno-smoke -Full` 通过、上传 `ManLang-Setup-0.1.0-x64.exe` **89,563,185 B**（`0cfd86c9…`），`SHA256SUMS` 419 B/4 行含安装器行。首跑至五跑连续暴露 runner 环境差异（裸 `powershell.exe` 不在路径、helper 用 `Get-FileHash` 受 pwsh7 `PSModulePath` 影响、8.3 短/长路径比较），逐层修复后才绿；全程未放宽断言（见 `docs/l6/repair-286-inno-full-installer-2026-12-19.md` §3b）。

**Linux 默认 full `.deb`（287）**：`make-deb.py --full-tree` 把 full stage 打成 `/usr/lib/man-lang/{bin/lanc,lib/man/llvm/{bin,lib},README.md,mans.toml,mans.lock,LICENSE,manifest.json,man-env.sh}` + `/usr/bin/lanc` 349 B 启动器（设 `LD_LIBRARY_PATH` 后 exec）；`Depends: libc6`、`Installed-Size 551769`、19 data entries；`release.yml` linux-full 构建（`dpkg-deb -I/-c` 断言）→ **ubuntu runner 实跑**：`sudo dpkg -i` → 干净 env（无 `MAN_LLVM`/`MAN_HOME`）`/usr/bin/lanc --version` 含 LLVM 23.1.7+commit → `doctor` **0 errors, 0 warnings** → `new/--check/build/run hello` → `sudo dpkg -r` 无 `/usr/bin/lanc`、`/usr/lib/man-lang`、`/usr/share/man-lang` 残留（日志 `DEB SANITY OK`）；run `50467852940` 双绿；`man-lang_0.1.0_amd64.deb` **172,532,446 B**（原 857,242 B slim 被替换）、`SHA256SUMS-linux` **197 B/2 行**（tar `bbed5c6b…` + deb `d733083e…`）；Windows `SHA256SUMS` 的 deb 行同步新 digest（`d733083e…`）。首跑 `50467352721` 因 `dpkg-deb -c | head/grep -q` + `pipefail` 假失败（deb 本体已生成），287b 改为列表落文件后绿（见 `docs/l6/repair-287-full-deb-2026-12-19.md`）。

**Linux full `.rpm`（290）**：`make-rpm.py` 生成 spec + `rpmbuild -bb`：`/usr/lib/man-lang/…` 同一布局 + `/usr/bin/lanc` 启动器；`Requires: glibc`、`AutoReqProv: no`、`__os_install_post %{nil}`；linux job 实跑（`ubuntu-latest`）：`rpm -qp --qf`、`rpm -qp --requires`（`glibc`）、`rpm -qpl`（28 条；`/usr/bin/lanc`、bundled clang、无 `.git`）、`rpm2cpio | cpio` 解包 → 干净 env `--version` LLVM 23.1.7+commit / `doctor` 0/0 / hello → `rpm --root` `--initdb`/`-i --nodeps --noscripts`/`-q`/`-e`（装/查/卸，`/usr/bin/lanc` 与 `/usr/lib/man-lang` 无残留）→ **`RPM SANITY OK`**；run `50474888945` 双绿；`man-lang-0.1.0-1.x86_64.rpm` **129,137,226 B**（~123MB），`SHA256SUMS` 5 行含 rpm、`SHA256SUMS-linux` 3 行（rpm+tar+deb）。**发布竞态修复（290b/290c）**：首跑 `50473767542` 与 R24 收口 release `50473886658` 重叠（同一 push 含 crates+docs），Windows job 在 Linux 上传新 deb/rpm 前重建 `SHA256SUMS` → 旧 deb 行、缺 rpm；改 `windows-full: needs: linux-full` + workflow `concurrency`（`release-dev-latest`, `cancel-in-progress: false`）→ 验证 run 双绿、sums 逐行与资产 digest 一致。首跑日志另见 `rpmbuild` ~3m22s、`rpm size: 129120134`（该次构建；最终资产以 `75597f4` 为准）。

**仍未做（§18.8 剩余）**：干净 Windows VM 双击/免 UAC/升级未验；**rpm 在 Fedora/RHEL 实机 `dnf`/`rpm -i` 安装未验**（已在 ubuntu runner 以 `rpm --root --nodeps --noscripts` 验装/查/卸 + 解包运行）；Windows arm64；Android（可选）；网络隔离；target 包 §18.4b；干净 Linux full 端到端（tar 安装脚本 QEMU+Alpine 已 PASS；deb 已 ubuntu-latest runner 实跑；独立 Linux VM/裸机仍未验）。

## 0.4 2026-12-19 五次复核（312 轮）：R36 收口/dev-latest/CI 核对（**未重跑打包/安装器**）

> 口径：本轮**只核对**发布/CI/测试/清单状态与既有实测证据；本轮**不重跑** `dist/package.ps1`、`inno-smoke`、`make-deb/make-rpm` 或 QEMU 安装往返——**§1 逐条表的 PASS/PARTIAL/SKIP 结论不变**（270–290 轮实测证据沿用，包体积/文件数等仍见 §0.3 与表内标注）。当前值以 `status/manifest.json` 为准；本节是 2026-12-19 修复 AI 312 轮时点的快照。

**主线/测试快照**
- **R36 已收口**：`f45bf32`（GL-11c `HashMap<i64, i64>` 第一刀）+ `5af7b17`（R36 收口）；官方门（`6b44e0d`+R36）：**exit 0 / 1491 passed / 0 failed / 6 ignored / 575.6s**；P-51：310 `99a1117` 窗内落盘 → 最终 HEAD `1b7ee4e` 定向复跑 bin 63、checks 363+1 ignored、cli 19、dap 74 → **最终测试 1493**（=1491+310 cli 2）。
- **R37 进行中**（GAP-07 第五刀/HashMap 第二刀/Box；WIP）；**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

**dev-latest 核对（修复 AI 311/312）**
- **2026-12-19 23:41 核对一致**：updated `15:37:31Z`；`SHA256SUMS` 514 B / 5 行 → **5/5 OK**；`SHA256SUMS-linux` 291 B / 3 行 → **3/3 OK**（资产 digest 逐行比对）；对应 **310 `1b7ee4e` release**（`99a1117`/`1b7ee4e` CI success）。
- 23:51 起 **R36 收口 `5af7b17` release 覆盖中**（`SHA256SUMS-linux` 15:46:57 已更新；windows/`SHA256SUMS` 仍 15:37:31）→ 发布中间态属预期；**以 R36 收口 release 最终态为准**（下一轮复核）。
- **2026-12-20 00:57 最终核对（修复 AI 316）**：dev-latest **已一致**（updated `16:51:36Z`）：`SHA256SUMS` 514 B/5 行 **5/5 OK**、`SHA256SUMS-linux` 291 B/3 行 **3/3 OK**；= **315 `8e20dff` release success**（deb 172,601,854 B @16:46:39Z；windows full 153,196,367 B @16:51:32Z）；此前 R34–R40 收口 release 全部成功或被并发取消（cancelled≠失败）。**R40 已收口**（`50a938f`；R1–R40 全部完成；稳定树门 `1497 / 0 failed / 6 ignored / 406.0s`；Gate-L 未过、无发布）；**R40 收口 CI `50513824217` 已 success**（3 job + 工件 1601 B；`e96c0b6` 回填）。315 的 CI windows flaky（`8e20dff`：`doctor_handshake_cleans_lsp_temp_dir` 与并行 `lsp_sweeps_dead_man_lsp_dirs_on_start` 的假死目录互踩）已由 316 改为**隔离 temp 根**修复（`7715955`；**CI `50514156065` success**，验证通过；见 `docs/l6/repair-316-doctor-lsp-temp-tests-hermetic-2026-12-20.md`）。
- **2026-12-20 01:19 复核（修复 AI 318）**：316 `7715955` release **success**（windows full 153,196,363 B @17:09:59Z；`SHA256SUMS` @17:10:02Z）；317 `0261d34`（`dap` 74→75）release in_progress → dev-latest 01:19 处于发布中间态（linux/`SHA256SUMS-linux` 17:17:03/05 已更新；windows/`SHA256SUMS` 17:09:59/17:10:02）。§1 的 PASS/PARTIAL/SKIP 结论与开放项不变。
- **2026-12-20 01:22 最终核对（修复 AI 319）**：**dev-latest 一致**（updated `17:22:35Z`）：`SHA256SUMS` 514 B/5 行 **5/5 OK**、`SHA256SUMS-linux` 291 B/3 行 **3/3 OK**；= **317 `0261d34` release success**（deb 172,601,748 B @17:17:03Z；linux sums @17:17:05Z；windows/`SHA256SUMS` @17:22:32/35Z）；318 `68a793a` release 随后 in_progress（`dap` 75→76）、319 `b99d067` CI/release 排队 → 若更新 dev-latest 下一轮追加；**安装验收判据/§1 结论/开放项不变**（318/319 均为测试加固与帮助文案，不改产品行为）。
- **2026-12-20 01:29 复核（修复 AI 321）**：318 `68a793a` CI `50516449094` **success**；其 release `50516449117` in_progress；319 `b99d067` release `50516838124` **cancelled**（并发取消≠失败）；`9e87a87`/`3d8a26a`/`b99d067`/`b1cc7d7`/`fbd9fba`/`5341c94`/`2a7883e`/`e2240f7` CI 仍在 windows runner 排队/in_progress；dev-latest 仍 `17:22:35Z` 一致 5/5+3/3（= 317 release）→ **318/320/321 release 完成后下一轮再核最终**；§1 结论/开放项不变（321 为 `lanc test` 选项校验，不改产品语义/安装判据）。
- **2026-12-20 01:34 复核（修复 AI 322）**：320 `5341c94` release `50517143553` **cancelled**；318 release 进行中 → dev-latest **中间态**（updated `17:29:22Z`：linux/`SHA256SUMS-linux` 17:29:19/21 已更新 = 3/3 OK；windows/`SHA256SUMS` 仍 17:22:31/35 = 317）；321 `1c96cf2` release pending、322 `a31b77d` CI 触发 → **下轮（323）核最终 5/5、3/3**；§1 结论/开放项不变（321 选项校验/322 纯测试补覆盖，不改产品行为）。
- **2026-12-20 01:37 最终核对（修复 AI 323）**：**dev-latest 一致**（updated `17:34:12Z`）：`SHA256SUMS` 514 B/5 行 **5/5 OK**、`SHA256SUMS-linux` 291 B/3 行 **3/3 OK**；= **318 `68a793a` release success**（deb 172,601,874 B @17:29:19Z；linux sums @17:29:21Z；windows full 153,195,761 B @17:34:04Z；`SHA256SUMS` @17:34:12Z）；319/320/321 release 均 **cancelled**（并发取消≠失败）；322 `a31b77d` release `50517752231` in_progress；323 `0b73a78` CI/release 触发 → 若 322 release 更新 dev-latest 下轮追加；§1 结论/开放项不变（321–323 为选项校验/测试/帮助文案，不改产品行为/安装判据）。
- **2026-12-20 01:42 复核（修复 AI 324）**：322 `a31b77d` CI `50517752228` **success**、release `50517752231` in_progress → dev-latest **中间态**（updated `17:39:46Z`：linux/`SHA256SUMS-linux` 17:39:46 已更新 3/3 OK；windows/`SHA256SUMS` 仍 17:34:12 = 318）；323 `0b73a78` CI/release pending；324 `b2571cd` CI 触发；`ddac1fa`/`d1abdf9`/`a31b77d` CI success → **下轮（325）核 322 release 最终 5/5、3/3**；§1 结论/开放项不变（323/324 为帮助文案，不改产品行为）。
- **2026-12-20 01:47 最终核对（修复 AI 325）**：**dev-latest 一致**（updated `17:44:36Z`）：`SHA256SUMS` 514 B/5 行 **5/5 OK**、`SHA256SUMS-linux` 291 B/3 行 **3/3 OK**；= **322 `a31b77d` release success**（linux/deb 17:39:46；windows/`SHA256SUMS` 17:44:36）；323 `0b73a78` CI success / release cancelled（并发）；324 `b2571cd` release in_progress；325 `faf98f7` CI 触发；`5e773b8`/`fe69fea`/`b2571cd`/`5c55236` CI 仍在 windows runner 排队 → 下轮核 324/325 release 最终；§1 结论/开放项不变（325 为测试目录卫生，不改产品行为）。
- **2026-12-20 01:55 复核（修复 AI 326）**：324 `b2571cd` CI `50518895378` **success**、release `50518895434` in_progress → dev-latest **中间态**（updated `17:51:53Z`：linux/`SHA256SUMS-linux` 17:51:53 已更新 3/3 OK；windows/`SHA256SUMS` 仍 17:44:32/36 = 322）；325 `faf98f7` CI in_progress/release pending；`5e773b8`/`fe69fea`/`675df38`/`92d1542` CI 排队；326 `3c63efe` CI 触发 → **下轮（327）核 324 release 最终 5/5、3/3**；§1 结论/开放项不变（326 为 DAP 步进/断点交互 bug 修复，不改安装判据/产品版本；DAP 属 GL-11e 支线）。
- **2026-12-20 01:58 最终核对（修复 AI 327）**：**dev-latest 一致**（updated `17:56:39Z`）：`SHA256SUMS` 514 B/5 行 **5/5 OK**、`SHA256SUMS-linux` 291 B/3 行 **3/3 OK**；= **324 `b2571cd` release success**（deb 172,603,332 B @17:51:50Z；linux sums @17:51:53Z；windows full 153,196,695 B @17:56:35Z；`SHA256SUMS` @17:56:39Z）；325 `faf98f7` release cancelled（并发）；326 `3c63efe` release in_progress；`675df38`/`92d1542`/`faf98f7`/`3c63efe`/`66a4126`/`9d89d99` CI 仍在 windows runner 排队；327 `c366899` CI 触发 → 下轮核 326 release 最终；§1 结论/开放项不变（326/327 为 DAP 支线 bug 修复/测试覆盖，不改安装判据/产品版本）。
- **2026-12-20 02:01 复核（修复 AI 328）**：dev-latest 仍 `17:56:39Z` 一致（5/5+3/3；= 324 release）；326 `3c63efe` release in_progress；327 `c366899` release pending；`d9dfb74`/`824de8b`/`c366899`/`9d89d99`/`66a4126` CI 仍在 windows runner 排队；328 `f0c8904` CI 触发 → **下轮（329）核 326/327 release 最终 dev-latest**；§1 结论/开放项不变（328 为 DAP stepIn 落入口断点同址双停 bug 修复 + setBreakpoints 中途更换覆盖；不改安装判据/产品版本）。
- **2026-12-20 02:05 复核（修复 AI 329）**：dev-latest 仍 `17:56:39Z` 一致（5/5+3/3；= 324 release）；326/327/328 release 仍在 windows runner 处理/排队（`c366899` pending、`f0c8904` pending、`3c63efe` 未见完成）；`16c5bfd`/`1eca594`/`f0c8904`/`d9dfb74`/`824de8b` CI in_progress；329 `68b7dbc` CI 触发 → **下轮（330）核 326–329 release 最终 dev-latest**；§1 结论/开放项不变（329 为 DAP 运行中 terminate/disconnect 无响应 bug 修复；不改安装判据/产品版本）。
- **2026-12-20 02:10 最终核对（修复 AI 330）**：**dev-latest 一致**（updated `18:09:41Z`）：`SHA256SUMS` 5/5 **OK**、`SHA256SUMS-linux` 3/3 **OK**；= **326 `3c63efe` release success**（deb 172,603,230 B @18:05:10Z；linux sums @18:05:13Z；windows full 153,196,315 B @18:09:37Z；`SHA256SUMS` @18:09:41Z）；327 `c366899` release pending；328 `f0c8904` release cancelled（并发）；329 `68b7dbc` release in_progress；`0e33dcd`/`4dbc0d1`/`68b7dbc`/`16c5bfd`/`1eca594` CI 仍在 windows runner 排队；330 `a8f70ed` CI 触发 → 下轮核 327/329 release 最终；§1 结论/开放项不变（326–330 为 DAP 支线修复/测试与临时目录卫生，不改安装判据/产品版本）。
- **2026-12-20 02:13 复核（修复 AI 331）**：dev-latest 仍 `18:09:41Z` 一致（5/5+3/3；= 326 release）；327 `c366899` release pending；329 `68b7dbc` release in_progress；330 `a8f70ed` release pending；`0c518c4`/`4629419`/`a8f70ed`/`0e33dcd`/`4dbc0d1`/`68b7dbc` CI 仍在 windows runner 排队；331 `f405298` CI 触发 → **下轮（332）核 327/329/330 release 最终 dev-latest**；§1 结论/开放项不变（331 为 DAP 运行中 setBreakpoints 立即处理 bug 修复；不改安装判据/产品版本）。
- **2026-12-20 02:16 复核（修复 AI 332）**：dev-latest 仍 `18:09:41Z` 一致（5/5+3/3；= 326 release）；327 `c366899` release pending；329 `68b7dbc` release in_progress；330 `a8f70ed` release **cancelled**（并发）；`295bd29`/`7c054ce`/`f405298`/`0c518c4`/`4629419` CI 仍在 windows runner 排队；332 `54d5eb2` CI 触发 → **下轮（333）核 327/329 release 最终 dev-latest**；§1 结论/开放项不变（332 为 DAP launch 错误路径测试覆盖；不改安装判据/产品版本）。
- **2026-12-20 02:19 复核（修复 AI 333）**：dev-latest 处于**发布中间态**（updated `18:17:03Z`：linux/`SHA256SUMS-linux` 18:17:03 已更新 3/3 OK；windows/`SHA256SUMS` 仍 18:09:37/41 = 326）；327 `c366899` release pending；329 `68b7dbc` release 进行中；330 `a8f70ed` cancelled；`90af26c`/`fc3357f`/`54d5eb2`/`295bd29`/`7c054ce`/`f405298` CI 仍在 windows runner 排队；333 `a79991f` CI 触发 → **下轮（334）核 327/329 release 最终 5/5、3/3**；§1 结论/开放项不变（333 为 DAP 运行中查询立即应答 bug 修复；不改安装判据/产品版本）。
- **2026-12-20 02:23 最终核对（修复 AI 334）**：**dev-latest 一致**（updated `18:22:08Z`）：`SHA256SUMS` 5/5 **OK**、`SHA256SUMS-linux` 3/3 **OK**；= **329 `68b7dbc` release `50521179244` success**（linux sums 18:17:03；windows full 18:22:04；`SHA256SUMS` 18:22:08；release 更新 18:22:15）；330/331/332 release 均 **cancelled**（并发）；333 `a79991f` release `50522681513` in_progress；334 `4149dbf` release `50523077557` pending；`3d63dfd`/`f6098cb`/`a79991f`/`90af26c`/`fc3357f` CI 仍在 windows runner 排队 → 下轮（335）核 333/334 release 最终；§1 结论/开放项不变（334 为 DAP 异常停住完善：exceptionInfo + 第二次机会；不改安装判据/产品版本）。
- **2026-12-20 02:26 复核（修复 AI 335）**：dev-latest 仍 `18:22:08Z` 一致（5/5+3/3；= 329 release）；333 `a79991f` release in_progress；334 `4149dbf` release pending；`56c449e`/`7ccb5db`/`4149dbf`/`3d63dfd`/`f6098cb`/`a79991f`/`90af26c`/`fc3357f` CI 仍在 windows runner 排队；335 `a570de5` CI 触发 → **下轮（336）核 333/334 release 最终 dev-latest**；§1 结论/开放项不变（335 为 DAP exceptionInfo 错误路径测试覆盖；不改安装判据/产品版本）。
- **2026-12-20 02:27 复核（修复 AI 336）**：dev-latest 仍 `18:22:08Z` 一致（5/5+3/3；= 329 release）；333 `a79991f` release in_progress；334 `4149dbf` release **cancelled**（并发）；335 `a570de5` release pending；`56c449e`/`7ccb5db`/`4149dbf`/`3d63dfd`/`f6098cb`/`a79991f`/`fde9464`/`8f8ef0f` CI 仍在 windows runner 排队；336 `16aa6c2` CI 触发 → **下轮（337）核 333/335 release 最终 dev-latest**；§1 结论/开放项不变（336 为 `lanc --help` 主帮助文案同步——含 F-4 撤销后 overflow 默认说明纠正；不改安装判据/产品版本）。
- **2026-12-20 02:36 最终核对（修复 AI 337）**：**dev-latest 一致**（updated `18:33:54Z`）：`SHA256SUMS` 5/5 **OK**、`SHA256SUMS-linux` 3/3 **OK**；= **333 `a79991f` release `50522681513` success**（linux sums 18:28:57；windows full 18:33:51；`SHA256SUMS` 18:33:54；release 更新 18:33:59）；334/335 release **cancelled**（并发）；336 `16aa6c2` release in_progress；337 `201dd47` release pending。**CI 事故与修复**：`50523152361`（`7ccb5db`）windows CI **failure**——`doctor_concurrent_runs_use_isolated_temp_dirs`（cli.rs:438 某 doctor 退出非 0）；根因 = `dir_writable` 固定探针 `.lanc-doctor-probe` 并发互踩（D2/D9 假失败；本地 240 并发复现 `[FAIL] D2 E-DOCTOR-HOME`）→ `201dd47` 改 `.lanc-doctor-probe-<pid>` + 回归 `doctor_concurrent_runs_ignore_legacy_shared_probe_churn`（旧代码 2/4 FAILED → 新代码 PASS；cli 22→23）；`fde9464`/`56c449e`/`4149dbf` CI success；332/333/336 CI 仍 in_progress/queued → 下轮（338）核 336 release 最终与 201dd47 CI；§1 结论/开放项不变（337 为 doctor 并发探针 bug 修复 + 全量自检；不改安装判据/产品版本）。
- **2026-12-20 02:39 复核（修复 AI 338）**：dev-latest 仍 `18:33:54Z` 一致（5/5+3/3；= 333 release）；336 `16aa6c2` release in_progress；337 `201dd47` release pending；**CI 再次命中同一 doctor 竞态**：`50523592396`（`16aa6c2`，336 帮助提交）windows failure 仍为 `doctor_concurrent_runs_use_isolated_temp_dirs`（cli.rs:438；与 336 帮助改动无关）→ 印证 337 `201dd47` 修复的必要性；`335` CI `50523395488` success；`fde9464`/`8f8ef0f`/`a570de5` CI success；`201dd47` CI `50524449830` 仍 in_progress；338 `7cc48d8` CI 触发 → **下轮（339）核 201dd47 CI 绿色与 336/337 release 最终 dev-latest**；§1 结论/开放项不变（338 为异常停住后步进语义测试覆盖；不改安装判据/产品版本）。
- **2026-12-20 02:48 窗口末轮全量门（修复 AI 339）**：**稳定树门 = 1520 passed / 0 failed / 6 ignored**（= 预期 1520 ✓）：快照 `man-origin-339`（`04c0621` + 设计文档/规划清单副本，防 tar 中文名乱码）`cargo test --workspace` → **1518 passed / 0 failed / 6 ignored**（121 个测试二进制，约 7min；`checks` 365/1 ignored 159.14s、`conformance` 14 passed 102.34s、`dap` 91、`cli` 23、`test_cmd` 24、`bin` 63、`enum_drop` 2、`audit_cap` 2）+ 显式跑 2 个 `#[ignore]` 门测试 `global_address_is_valid_at_runtime`（4.22s）、`fuzz_h1_structural_smoke`（1.83s）→ **1520**。**CI 验证**：`201dd47`（337 doctor 探针修复）CI `50524449830` **success**；`143f07a`/`c02e22b` CI success；`16aa6c2` CI failure 为修复前历史。**dev-latest 一致**（updated `18:44:33Z`：5/5+3/3 全 OK）= **336 `16aa6c2` release `50523592383` success**（linux sums 18:40:52；`SHA256SUMS` 18:44:33）；337 `201dd47` release cancelled；338 `7cc48d8` release in_progress；339 CI/发布触发。窗口 300–339 满 40 轮；goal 轮次若续至 340/341（项目 198/199，额度 200 未满）继续只做待修/收尾。§1 结论/开放项不变。
- **2026-12-20 02:52 复核（修复 AI 340）**：dev-latest 仍 `18:44:33Z` 一致（5/5+3/3；= 336 release）；338 `7cc48d8` release in_progress；337 cancelled；339 `e515246`/`13a90da` CI in_progress；**338 代码/证据 CI 全绿**（`7cc48d8` `50524741160`、`5bb8904` `50524789321`、`04c0621` `50524802382` success）；340 `991f3f4` CI 触发 → **下轮（341，goal 40/40 末轮）核 338/339/340 release 最终 dev-latest 与 340 CI**；§1 结论/开放项不变（340 为异常停住后 `stepIn` 测试覆盖；不改安装判据/产品版本）。
- **2026-12-20 03:01 最终门（修复 AI 341·goal 40/40 末轮）**：**稳定树门 = 1521 passed / 0 failed / 6 ignored**（= 预期 1521 ✓）：快照 `man-origin-341`（`77d9fd1` + 设计文档/规划清单副本）`cargo test --workspace` → **1519 passed / 0 failed / 6 ignored**（121 个测试二进制，约 9min；`checks` 365/1 ignored 159.15s、`conformance` 14 passed 109.53s、`dap` 92、`cli` 23、`test_cmd` 24、`bin` 63、`enum_drop` 2、`audit_cap` 2）+ 显式 2 个 `#[ignore]` 门测试 `global_address_is_valid_at_runtime`（4.22s）、`fuzz_h1_structural_smoke`（1.85s）→ **1521**（= R40 1497 + 317–340 共 +24）。**CI**：`13a90da`/`e515246`（339）CI success；338/337 全部 CI success；`201dd47`（337 doctor 修复）CI success；340 `991f3f4` CI `50526067557` in_progress；341 CI 触发。**dev-latest 一致**（updated `18:56:19Z`：5/5+3/3 全 OK）= **338 `7cc48d8` release `50524741262` success**（linux sums 18:51:35；windows 18:56:14；`SHA256SUMS` 18:56:19）；340 `991f3f4` release `50526067588` in_progress。**收尾**：临时目录 `lanc-*` 4 新（02:55；旧 3 已清）、`lanc-checks` 855/0.67MB、`lanc-tests` 22/0.13MB、无残留/孤儿、仓库干净/无锁、无新主线轮；**项目 199/200**（goal 40/40 上限；额度 200 差 1 轮，未虚报）；**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）；§1 结论/开放项不变；`docs/l6/repair-341-final-full-gate-and-wrapup-2026-12-20.md` 含窗口+goal 收尾总结与证据索引。
- 发布串行化/`concurrency` 生效：多轮 release 被后续发布取代时显示 **cancelled**（如 R35 `3ca50ca` release `50502891251` cancelled，其 CI `50502891255` success；**并发取消≠失败**，`1a562ca` 已更正）；R34 `8b3e472` CI/release success。

**近期修复对验收/重复运行的支撑（修复 AI 308–311；不改 §18.8 判据）**
- 308：`lanc doctor` D11 冒烟目录按 pid 隔离（`lanc-doctor-smoke-<pid>`）——修并发 doctor 互删 `smoke.man` 的偶发（R34 门第 2 次因此作废）；并发探针修前 20/60 D11 失败 → 修后 60/60 `0 errors`。
- 310：D10 优雅收尾（关 stdin→LSP EOF 回收；不再 `kill`）——修每次 doctor 漏 1 个 `man_lsp-<pid>`（实测 194 个）；6 并行 doctor 6/6 `0 errors`、0 新目录；DAP 测试 `TempDir` 重试。
- 311：`lanc lsp` 启动清扫死 PID 的 `man_lsp-<pid>` 目录（被强杀/旧版残留自愈；活进程不碰；其它 Unix 保守不删）。
- 309：子命令 `--help`/`-h` 统一——`lanc new --help` 不再创建 `--help/` 目录；`lsp`/`dap --help` 不再起服务；`--help` 的 doctor 项数改 **D1–D16**（实际含 D16 便携包校验）。
- 上述均不影响安装器/包内容/安装往返；安装验收证据仍以 270–290 轮为准。

**仍开放（与 §3 一致，未变）**：干净 Windows VM 端到端（双击/免 UAC/升级/卸载）；**rpm 的 Fedora/RHEL 实机**（已打 full rpm + runner `rpm --root` 验证）；Windows arm64；Android（可选）；网络隔离；target 包 §18.4b；干净 Linux full 独立 VM。**1.0 冻结前须全部变绿或逐条 waiver**；当前剩余均为平台/宿主/安装器形态类。

## 1. 15 条逐条表

| # | 验收 | 可执行命令 / 检查 | 期望 | 本机状态 |
|---:|---|---|---|---|
| 1 | Windows 双击 EXE 免管理员 | `ISCC dist\windows\inno.iss` → 干净 VM 双击 `Setup-*.exe` | 不弹 UAC；装到 `%LOCALAPPDATA%\Man` | **PARTIAL**：本机装 Inno 6.7.3，`inno.iss` 编译通过；静默安装验过（`inno-smoke.ps1` ALL PASS）；**干净 VM 双击/免 UAC 未验**；**286：安装器已 full 化**（`inno.iss` 含私有 LLVM/CRT + LICENSE/mans.lock/sbom；`ManLang-Setup-0.1.0-x64.exe` **89,474,700 B**；`inno-smoke -Full` ALL PASS：静默装/卸、full 载荷、干净 PATH doctor 0/0 + hello、零残留；**release 实跑 `50465216369` 双绿**：`windows-full` 构建并上传 `ManLang-Setup-0.1.0-x64.exe`（**89,563,185 B**，digest `0cfd86c9…`，SHA256SUMS 含该行），§0.3）；**干净 Windows VM 双击/免 UAC/升级仍未验** |
| 2 | Windows doctor/hello/LSP | `lanc doctor`；`lanc new hello`；`cd hello; lanc run`；LSP 发 `initialize` | `0 errors`；hello 运行；回 `serverInfo` | **PARTIAL（285 更新）**：full 包现由 `release.yml` 构建并随 dev-latest 发布（R16 构建 153,097,601 B；每轮 CI 干净 PATH sanity：`doctor` 0/0 + `new/check/build/run` exit 0，§0.3）；本机快照新 full 干净 PATH 实测同一套通过；portable slim：doctor 3 errors（`E-DOCTOR-*` 可行动）+ `--check` 0；**安装器装完的环境/干净 VM** 待验；安装器仍 slim |
| 3 | Windows 卸载干净/PATH 恢复/可升级 | 安装 → 卸载 → `lanc --version`；重装 → `lanc doctor` | 卸载后命令不可用；PATH 恢复；重装绿 | **PARTIAL**：`inno-smoke.ps1` 静默装/卸 ALL PASS（D61 manifest、文件/根/开始菜单/HKCU 卸载项/PATH 条目零残留，真实 PATH 隔离未动）；**干净 VM 与升级安装未验**；286：full 安装器 `inno-smoke -Full` 静默装/卸 ALL PASS（full 载荷 9 项、安装根含 `lib` 零残留、PATH 精确恢复）；**release `50465216369` 在 runner 上实跑同一 smoke 通过**（见 §0.3） |
| 4 | Windows arm64 | arm64 runner 跑 `doctor`/`hello` | 全绿 | SKIP：无 Windows arm64 机器/runner（Linux arm64 runner 见 #7） |
| 5 | Debian/Ubuntu `dpkg -i` | `dpkg -i man_*.deb`；`lanc doctor` | 0 errors | **PASS（287 复核；边界：runner 非独立 VM）**：`ubuntu-latest` 实跑 **full deb**：`sudo dpkg -i man-lang_0.1.0_amd64.deb`（172,532,446 B；`Depends: libc6`；`/usr/bin/lanc` 启动器 + `/usr/lib/man-lang` 私有 LLVM/LLD）→ 干净 env（`env -i`，无 `MAN_LLVM`/`MAN_HOME`）`/usr/bin/lanc --version` 含 `LLVM 23.1.7`+`commit` → `doctor` **0 errors, 0 warnings** → `new/--check/build/run hello` 通过 → `sudo dpkg -r man-lang` 后 `/usr/bin/lanc`、`/usr/lib/man-lang`、`/usr/share/man-lang` 均无残留（run `50467852940` linux-full success；见 §0.3） |
| 6 | Fedora/RHEL `rpm -i` | `rpm -i man-*.rpm`；`lanc doctor` | 0 errors | **PARTIAL（290；不再 SKIP）**：**full rpm 已打并进发布**（`man-lang-0.1.0-1.x86_64.rpm` 129,137,226 B；`Requires: glibc`；`rpm -qpl` 28 条含 `/usr/bin/lanc`+bundled clang、无 `.git`）；`ubuntu-latest` 实跑 `rpm2cpio|cpio` 解包 → 干净 env `--version`（LLVM 23.1.7+commit）/`doctor` 0/0/hello；`rpm --root` `--initdb`/`-i --nodeps --noscripts`/`-q`/`-e` 装/查/卸通过（`RPM SANITY OK`）；**边界：构建与安装验证在 Ubuntu（非 Fedora/RHEL 宿主）；`--root` 用 `--nodeps --noscripts`（无真实依赖解析/脚本/SELinux）；Fedora 实机 `dnf`/`rpm -i` 仍未验** |
| 7 | Linux aarch64 | aarch64 Linux runner | 全绿 | **PASS（runner 已接入，build+CLI；边界见右）**：CI `ubuntu-24.04-arm` job 实跑 green（run `50448348753`/`50448592567`：Rust 1.100.1/LLVM+LLD/Format/Build lanc/`new`/`--check`/`--emit-ir`/`fmt --check`）；`lanc build`/产物运行在 arm64 宿主=§18.4b 未交付（跳过）；Linux 全量测试按 OQ-U-01 不适用（Windows oracle） |
| 8 | `tar.zst` + `install.sh --prefix` 无 root | `tar -tf`；`sh install.sh --prefix $HOME/.local`；卸载 | 非 root 可装；卸载干净 | **PASS（QEMU+Alpine，分两段实测）**：`dist/package.sh` 产 `tar.zst` + `SHA256SUMS` + manifest（28 断言，含解包/可执行/`--version`/`--check`）→ 解包目录 `sh install.sh --prefix /tmp/inst` → 安装后 `bin/lanc --version` → `--uninstall` 清净（`docs/l7/linux-package-sh-smoke-2026-12-15.md`）；D61 安装/卸载 31 断言（`scripts/linux-install-smoke.ps1`） |
| 9 | Android `.so`（可选） | `file` / `readelf -h` / `nm -D` | 是 ELF .so、符号可见 | SKIP：L7d 未做 Android 目标，不能假装 |
| 10 | `lanc target add` + `lanc build --target` | 见 §0 | target 列表出现；产物机器类型正确（`.elf`） | **PASS（本机）**：aarch64 ELF `EM_AARCH64` |
| 11 | 离线安装可用 | 断网；`lanc target add --file <目录|.tar>`；重跑 | 成功；`doctor --target` 绿 | SKIP：本机无网络隔离环境；`--file` 单测已覆盖 |
| 12 | 不依赖系统 LLVM（全量）；slim 缺 LLVM 报错 | 全量包在无 LLVM 的 PATH 跑 `doctor`；slim 包同跑 | 全量绿；slim 给出可行动错误码 | **PASS（285 复核；边界：installer/deb 仍 slim）**：full 包由 `release.yml` 构建，CI 每轮在**干净 PATH**（System32/Windows、无 MAN_LLVM/MAN_HOME）sanity：manifest `crt=bundled`/`llvm_bundled`、`doctor` 0 errors/0 warnings（D4/D5/D6 → 包内 LLVM）、hello 构建+运行 exit 0（§0.3，run `50455598540`/`50456358839`/`50456898785`）；本机快照新 full 同环境实测通过；slim portable 同环境 `E-DOCTOR-LLVM`/`E-DOCTOR-LLD`/`E-DOCTOR-CLANG` 3 errors + 建议（`--check` 仍 0；`build` 报“跑不了 clang”）；**边界**：Inno/deb 仍是 slim（#1/#16/D53 缺口），非 full 包 |
| 13 | 安装包不含编辑器/UI 库/系统源码 | `tar -tf`/`Get-ChildItem` 审计包内容 | 无 `Man编辑器开发`/`Man应用ui库`/`Pure系统开发`/`.git` | **PASS（290 复核）**：portable 7 文件、full 449 文件（新本地 full 449 文件 bad=0；release full 同脚本构建）、**deb 34 行/19 文件（full）**、**rpm 28 条（full：`/usr/bin/lanc`+`/usr/lib/man-lang`+share；无 `.git`/编辑器/UI/Pure）**，均无编辑器/UI 库/系统源码/.git（四产品边界见 D50）；full/deb/rpm/Inno 含私有 LLVM/CRT/SDK 库，属工具链自身 |
| 14 | SHA256SUMS/签名/SBOM/LICENSE | `Get-FileHash`/`sha256sum -c`；签名验证；SBOM 文件 | 校验通过；签名可验；SBOM/LICENSE 在包内 | **PASS（290 复核；边界：签名按 D48 不做）**：`SHA256SUMS`（Linux job 上传后由 Windows job 从 dev-latest 资产 digest 重建；`needs: linux-full` 后不再竞态）**514 B / 5 行**：deb `07e5ab56…`、**rpm `da5ab425…`**、full `933d4665…`、portable `baee3aba…`、`ManLang-Setup` `5ab74a00…`，逐行与资产 digest 一致；`SHA256SUMS-linux` **291 B / 3 行**：rpm `da5ab425…`、Linux full `51f32b8b…`、deb `07e5ab56…`（与资产一致）；`dist/package.ps1`/`publish-artifacts.ps1 -UpdateSums` 本地/上传亦维护合并；full/slim manifest 每文件 sha256；`sbom.spdx.json` SPDX-2.3/MIT；**LICENSE=MIT 在包内**；**签名按 D48 1.0 不做**（发布说明已写明，不算签名） |
| 15 | 包体积预算 | `Get-Item`/`du -sh` | 全量 <800MB；slim <80MB；target 20–150MB | **PARTIAL（290 更新）**：full zip **153,135,812 B**（~146MB <800MB）✓、Linux full tar 173,737,011 B（~166MB）✓、full deb 172,551,162 B（~164.5MB）✓、**full rpm 129,137,226 B（~123MB）✓**、Inno full 89,574,376 B（~85MB）✓、slim portable 834,480 B（<80MB；明确为开发者便携包）✓；**target 包 20–150MB 未产**（§18.4b 未交付）；体积按压缩包/deb/rpm 计（解压后 full ~446MB） |
| 16 | 安装完整性/可启动 smoke（Windows 安装后 `lanc doctor`/`hello`） | 见 #1/#2 | 安装后可用 | **PARTIAL（286 更新）**：`inno-smoke -Full` 覆盖“静默安装 → 干净 PATH `--version`/`doctor` 0/0/`new/check/build/run hello` → 静默卸载零残留”**ALL PASS**；**release `50465216369` 在 GitHub runner 上实跑通过并上传 `ManLang-Setup-0.1.0-x64.exe`（89,563,185 B）**；安装器已 full（私有 LLVM/CRT）；**干净 VM 安装后 smoke 仍未验** |

> 注：上表 #16 与“额外的 CI 矩阵”不同；§18.8 正文列 15 条 +#16（安装后 smoke），CI 矩阵单列在 §2。

## 2. 额外的 CI 矩阵（不是 §18.8 的 15 条）

| 项 | 要求 | 状态 |
|---|---|---|
| CI | Windows x64/arm64 + Linux x64/aarch64 的 build/test/install smoke | **Linux x64 + Linux arm64 + Windows x64 已实跑绿**（`.github/workflows/ci.yml`：`windows-latest` 全量套件/打包/smoke；`ubuntu-latest` build+CLI/build smoke；`ubuntu-24.04-arm` build+CLI/check/emit-ir/fmt，2026-12-19 接入）；**发布矩阵（`.github/workflows/release.yml`，284 起）**：`linux-full (ubuntu)` + `windows-full (windows)` 双 job 实跑成功（run `50455598540`/`50456358839`/`50456898785`；含干净 PATH full sanity、commit 校验、`SHA256SUMS` 重建/合并）；Windows arm64 runner 未加（无宿主）；Linux aarch64 全量测试按 OQ-U-01 不适用；证据 `docs/l6/repair-279-ci-arm64-2026-12-19.md`、`docs/l6/repair-284-windows-full-release-and-sums-2026-12-19.md`、`docs/l9.5/ci-runs-2026-12-16.md` |

## 3. 结论（不粉饰；2026-12-19 二次复核）

- **2026-12-20 08:18 复核（修复 AI 342·新窗口 342–381 首轮）**：5h 间隔后 **mainline 于 08:17:13 重新取得 `ai-write.lock`（owner「mainline R1 08:17:13」）**→ 主线新轮开始；本轮只改 own 2 文件（`dap.rs`/`tests/dap.rs`），待修回填等锁释放。**dev-latest 一致**（updated 19:08:14Z：5/5+3/3 全 OK）= **340 `991f3f4` release `50526067588` success**（linux 19:03:41；windows 19:08:10）；340 CI success；341 `2857fdb`/`51d4e13` CI success（docs-only，未触发新 release）；342 `4cc8e73` CI/release 触发 → 下轮核。342 修复：`capabilities()` `supportsExceptionInfoRequest` false→true（334 已实现 exceptionInfo 但能力位未开 → 合规客户端不发；旧代码 FAILED 0.75s → 新代码 PASS 1.18s；`dap` 92→93）；§1 结论/开放项不变。
- **2026-12-20 08:35 复核（修复 AI 343·新窗口 2/40；主线 R1/40 已开跑）**：**主线 R1/40**：`f65c10a`（GAP-03 owned enum match move）+ `1b6694b`（收口）；R1 官方门 08:31:53 **1523 passed / 0 failed / 6 ignored**（511.7s；= 基线 1521 + R1 enum_drop 1 + 342 dap 1）；mainline 08:17:13 持锁 → 约 08:33 释放；本轮在其后提交（base `1b6694b`），未触碰主线文件/WIP。**CI/发布**：342 `4cc8e73` CI `50558564258` success + release `50558564244` success；`ba507ca` CI success；**dev-latest 一致**（00:31:45Z：5/5+3/3 全 OK）= **342 release**（linux 00:26:36；windows 00:31:41）；343 `dcf800f` CI/release 触发 → 下轮核。343 修复：`setBreakpoints` 对 `condition`/`hitCondition`/`logMessage` 不再静默当普通断点 → 逐项 `verified=false` + 说明 + 不安装（旧代码 FAILED 1.11s → PASS 2.25s；旧帮助 FAILED → 通过；`dap` 93→94）；计数 当前 1523（R1 门）→ 下一门 1524 预期；§1 结论/开放项不变。
- **2026-12-20 08:37 复核（修复 AI 344·新窗口 3/40）**：主线无新提交（R1 已落 `f65c10a`+`1b6694b`；R2 未开始）；无锁。CI：343 `dcf800f` CI `50560027776` in_progress、release `50560027780` pending；`67119c9`/`e1890e1`/`1b6694b` CI in_progress（windows runner 慢）→ 下轮核。**dev-latest 仍 `00:31:45Z` 一致（5/5+3/3）= 342 release**。344：补 `stepIn` 在间接调用返回行（`return cb(x)`）端到端（`double` 3 帧←`apply`←`main`；exit 20；当前代码通过 0.88s，纯补覆盖；`dap` 94→95）；计数 当前 1523（R1 门）→ 下一门 1525 预期；§1 结论/开放项不变。
- **2026-12-20 08:40 复核（修复 AI 345·新窗口 4/40）**：**主线 R2 进行中**（mainline 08:37:41 取锁；WIP 含 l-borrow/l-codegen-llvm/l-hir/l-mir/lanc audit/KNOWN_PITFALLS 等，未触碰；无新提交）。CI：343 `dcf800f` CI in_progress、release **cancelled**；344 `98bee1c` CI in_progress、release **cancelled**；`1b6694b` release in_progress；345 `e3ca80b` CI queued/release pending（windows runner 慢）→ 下轮核；**dev-latest 仍 `00:31:45Z` 一致（5/5+3/3）= 342 release**。345 修复：`stackTrace` 按 DAP `startFrame`/`levels` 分页（旧代码忽略参数回全部帧 FAILED 1.85s → PASS 0.88s；旧帮助 FAILED → 通过；`dap` 95→96）；计数 当前 1523（R1 门）→ 下一门 1526 预期；§1 结论/开放项不变。
- **2026-12-20 08:45 复核（修复 AI 346·新窗口 5/40）**：**主线 R2 进行中**（08:37:41 取锁 ≥8min；WIP 未触碰；无新提交）。CI：343 `e3ca80b` CI in_progress、release pending；344 `98bee1c` CI in_progress、release cancelled；`6b1af90` CI in_progress（windows runner 慢）→ 下轮核。**dev-latest 发布中间态**（updated `00:41:18Z`：linux 已更新 00:41:18；windows/`SHA256SUMS` 仍 00:31:41/45 = 342）→ 下轮核最终。346：补畸形/未知 DAP 请求健壮性端到端（未知命令/缺字段/类型错/evaluate 语法错·空串·未知变量/scopes 越界/负 startFrame 均不 panic 不挂起；launch 前纯表达式 evaluate 仍可求值=3 既有行为固化；`dap` 96→97；当前代码通过 0.98s 纯补覆盖）；计数 当前 1523（R1 门）→ 下一门 1527 预期；§1 结论/开放项不变。
- **2026-12-20 08:51 复核（修复 AI 347·新窗口 6/40）**：**主线 R2 进行中**（08:37:41 取锁 ≥14min；WIP 未触碰；无新提交）。**dev-latest 一致**（updated `00:46:11Z`：5/5+3/3 全 OK）= **`1b6694b`（R1 收口）release `50560013442` success**（更新 00:46:17；linux 00:41:18；windows 00:46:07；含 R1 enum_drop + 342 dap 能力位；基线 1523）。343/344 release cancelled；346 `0e41072` release in_progress；347 `9716411` release pending；345/346/347 CI in_progress（windows runner 慢）→ 下轮核。347：`stepOut` 返回地址恰有用户断点**可达场景**端到端（`let _ = touch(a)` → 返回地址=下一行起点且有 bp → 只停一次 reason=breakpoint，continue 直接 exit 3；当前代码通过 1.01s 纯补覆盖；`dap` 97→98；待修边界由「未复现危害」变为可达场景实测通过）；计数 当前 1523（R1 门）→ 下一门 1528 预期；§1 结论/开放项不变。
- **PASS（290 复核）**：**#5**（full deb 在 `ubuntu-latest` 实跑 `dpkg -i` → 干净 env `--version`/doctor 0/0/hello → `dpkg -r` 无残留；边界：runner 非独立 VM）、#7（Linux arm64 runner，build+CLI；产物构建=§18.4b）、#8（QEMU+Alpine tar.zst/install.sh）、#10（交叉 target build）、**#12**（full 由 release 构建 + 干净 PATH CI sanity：doctor 0/0、hello build+run；slim 给出可行动 `E-DOCTOR-*`；边界：portable slim 仅开发者包）、#13（包内容审计：portable/full/**full deb 19 文件**/**full rpm 28 条**/Inno 均干净；新本地 full 449 文件 bad=0）、**#14**（`SHA256SUMS` 5 行覆盖 deb+rpm+full+portable+Inno setup 且与资产 digest 一致；`SHA256SUMS-linux` 3 行覆盖 rpm+Linux full+deb；SBOM/LICENSE 在包内；**签名按 D48 不做**）。
- **PARTIAL**：
  - #2：full/干净 PATH 已由 release 持续验证；**安装器装完的环境/干净 VM 双击/免 UAC** 未验；安装器已 full（Inno 286 / deb 287）；
  - #1/#3/#16：Inno 静默装/卸 ALL PASS（`inno-smoke -Full`）；**干净 VM 双击/免 UAC/升级**未验；安装器已 full（Inno 286）；
  - #15：full/deb/Inno 实测达标（full 153.1MB、deb 172.5MB、Inno 89.5MB）；**target 包未产**（§18.4b）。
- **SKIP**：#4（Windows arm64 无宿主）、#9（Android 目标未做）、#11（无网络隔离环境）。**#6 已从 SKIP 升为 PARTIAL**（rpm 已打并在 runner 验证装/查/卸 + 解包运行；Fedora/RHEL 实机未验）。
- **发布/打包缺口（280 发现 → 284–287 收口）**：① Windows full 未进 `release.yml` → **已修**（`windows-full` job，双绿）；② 记“无 `dist/package-full.ps1`” → **更正**（`dist/package.ps1 -Full` 已有，284 补 `-Commit`/PATH/合并）；③ **Inno（286）+ deb（287）全修**：Inno full 89,545,854 B、**deb full 172,532,446 B** 均进 release 并在 runner 实跑通过；`portable.zip`（slim）明确为开发者便携包、不再作默认；`make-deb.py` 默认 slim 仅本地开发；④ full `--version` commit unknown → **已修**（构建注入 `MAN_COMMIT`；两 full/deb 均校验）；⑤ `SHA256SUMS` 未覆盖 full/deb/Inno → **已修**（Windows 4 行 + Linux 2 行，与资产 digest 一致；`publish-artifacts.ps1 -UpdateSums` 维持）。 **290 追加**：rpm 进入发布（§18.8 #6）；修复两次 release 重叠 + Windows 先于 Linux 重建 `SHA256SUMS` 的竞态（`windows-full: needs: linux-full`；workflow `concurrency` 串行化；首跑 `50473767542` 与 R24 收口 `50473886658` 重叠，验证 run `50474888945` 双绿且 sums 5 行/3 行逐行一致）。
- **仍开放（平台/宿主类）**：干净 Windows VM 端到端；**rpm 的 Fedora/RHEL 实机安装**（已打 rpm + runner `rpm --root` 验证；真实 Fedora 未验）；Windows arm64；Android（可选）；网络隔离；target 包 §18.4b；干净 Linux full 端到端（tar 安装脚本 QEMU+Alpine 已 PASS；deb/rpm 已 ubuntu-latest runner 实测；独立 Linux VM/裸机仍未验）。
- 1.0 冻结前要把上表 **全部变绿**，或逐条写 waiver（写进发布说明）；当前剩余均为平台/宿主/安装器形态类。以上缺口已同步 `Man语言开发\规划清单\Man语言-待修清单.md`（§3.2 §18.8 条 + 交主线发现）。
