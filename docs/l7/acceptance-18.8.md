# §18.8 安装验收：逐条可执行化（L7p）

> 来源：`14-工具链与发布安装.md` §7.2（原文档 §18.8 的 **15 条**；release 文档写
> 16 条是误计——多出来的一条是 CI 矩阵，单列在最后）。
>
> 口径：**能在本机跑的必须是真命令 + 真证据**；需要真实平台/安装器的标
> `SKIP（原因）`，不许把"命令层能跑"写成"安装验收通过"。
>
> 状态日期：2026-12-11（Windows x86_64 本机；HEAD `96626f6`，890 条测试）。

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

## 1. 15 条逐条表

| # | 验收 | 可执行命令 / 检查 | 期望 | 本机状态 |
|---:|---|---|---|---|
| 1 | Windows 双击 EXE 免管理员 | `ISCC dist\windows\inno.iss` → 干净 VM 双击 `Setup-*.exe` | 不弹 UAC；装到 `%LOCALAPPDATA%\Man` | **PARTIAL**：本机装 Inno 6.7.3，`inno.iss` 编译通过；静默安装验过（`inno-smoke.ps1` ALL PASS）；**干净 VM 双击/免 UAC 未验** |
| 2 | Windows doctor/hello/LSP | `lanc doctor`；`lanc new hello`；`cd hello; lanc run`；LSP 发 `initialize` | `0 errors`；hello 运行；回 `serverInfo` | PARTIAL：便携包解压后 `doctor` 0 errors（D16 绿）；LSP 已跑；**安装器装完的环境**待 VM |
| 3 | Windows 卸载干净/PATH 恢复/可升级 | 安装 → 卸载 → `lanc --version`；重装 → `lanc doctor` | 卸载后命令不可用；PATH 恢复；重装绿 | **PARTIAL**：`inno-smoke.ps1` 静默装/卸 ALL PASS（D61 manifest、文件/根/开始菜单/HKCU 卸载项/PATH 条目零残留，真实 PATH 隔离未动）；**干净 VM 与升级安装未验** |
| 4 | Windows arm64 | arm64 runner 跑 `doctor`/`hello` | 全绿 | SKIP：无 arm64 机器/runner |
| 5 | Debian/Ubuntu `dpkg -i` | `dpkg -i man_*.deb`；`lanc doctor` | 0 errors | SKIP：无 Linux 容器/宿主，deb 未打 |
| 6 | Fedora/RHEL `rpm -i` | `rpm -i man-*.rpm`；`lanc doctor` | 0 errors | SKIP：无 Linux 容器/宿主，rpm 未打 |
| 7 | Linux aarch64 | aarch64 Linux runner | 全绿 | SKIP：无 arm64 runner |
| 8 | `tar.zst` + `install.sh --prefix` 无 root | `tar -tf`；`sh install.sh --prefix $HOME/.local`；卸载 | 非 root 可装；卸载干净 | **PASS（QEMU+Alpine，分两段实测）**：`dist/package.sh` 产 `tar.zst` + `SHA256SUMS` + manifest（28 断言，含解包/可执行/`--version`/`--check`）→ 解包目录 `sh install.sh --prefix /tmp/inst` → 安装后 `bin/lanc --version` → `--uninstall` 清净（`docs/l7/linux-package-sh-smoke-2026-12-15.md`）；D61 安装/卸载 31 断言（`scripts/linux-install-smoke.ps1`） |
| 9 | Android `.so`（可选） | `file` / `readelf -h` / `nm -D` | 是 ELF .so、符号可见 | SKIP：L7d 未做 Android 目标，不能假装 |
| 10 | `lanc target add` + `lanc build --target` | 见 §0 | target 列表出现；产物机器类型正确（`.elf`） | **PASS（本机）**：aarch64 ELF `EM_AARCH64` |
| 11 | 离线安装可用 | 断网；`lanc target add --file <目录|.tar>`；重跑 | 成功；`doctor --target` 绿 | SKIP：本机无网络隔离环境；`--file` 单测已覆盖 |
| 12 | 不依赖系统 LLVM（全量）；slim 缺 LLVM 报错 | 全量包在无 LLVM 的 PATH 跑 `doctor`；slim 包同跑 | 全量绿；slim 给出可行动错误码 | PARTIAL：本机 `doctor` 的 D4 已真检 LLVM；**全量/slim 包**未打 |
| 13 | 安装包不含编辑器/UI 库/系统源码 | `tar -tf`/`Get-ChildItem` 审计包内容 | 无 `Man编辑器开发`/`Man语言ui库`/`Pure系统开发`/`.git` | **PASS（便携包）**：zip 只有 5 个文件，无编辑器/UI 库/系统源码（四产品边界见 D50） |
| 14 | SHA256SUMS/签名/SBOM/LICENSE | `Get-FileHash`/`sha256sum -c`；签名验证；SBOM 文件 | 校验通过；签名可验；SBOM/LICENSE 在包内 | **PARTIAL**：SHA256SUMS 与 zip hash 一致、manifest 每文件 sha256 有、`sbom.spdx.json`（SPDX-2.3）已进包、**LICENSE=MIT 已在包内**、SBOM 标 MIT；**签名按 D48 1.0 不做**（发布说明写明，不算签名） |
| 15 | 包体积预算 | `Get-Item`/`du -sh` | 全量 <800MB；slim <80MB；target 20–150MB | **PASS（便携包）**：752,898 bytes；全量/slim/target 包未打 |

## 2. 额外的 CI 矩阵（不是 §18.8 的 15 条）

| 项 | 要求 | 状态 |
|---|---|---|
| CI | Windows x64/arm64 + Linux x64/aarch64 的 build/test/install smoke | 🟡 文本已写（`.github/workflows/ci.yml`，Windows/Linux x64）；**未在 GitHub 实跑**，arm64 未加 |

## 3. 结论（不粉饰）

- **本机真正可执行的有 #10、#13、#15，以及 #2/#12/#14 的一部分**：
  - #10 交叉 target build：PASS；
  - #13 包内容审计：便携包 5 个文件（含 LICENSE），PASS；
  - #15 体积：便携包 752,898 B，PASS（slim/全量未打）；
  - #2 便携包 `doctor` 0 errors；安装器环境待 VM；
  - #12 `doctor` D4 真检 LLVM；全量/slim 包未打；
  - #14 SHA256SUMS 校验通过、SPDX SBOM 已进包、LICENSE=MIT 在包内；**签名按 D48 不做**。
- #5/#6/#7/#8 需要 Linux/容器/arm64；#1/#3/#4 需要 Windows VM/arm64；
  #9 需要 Android 目标；#11 需要网络隔离；#16（CI）文本已写但**未在 GitHub 实跑**，arm64 未加。
- **签名按 D48 1.0 不做**：manifest 的 sha256 只是"内容没变"，不是"谁做的"；
  LICENSE 已按用户裁决定为 MIT；发布说明必须写明"未签名"。
- 1.0 冻结前要把上表 **全部变绿**，或逐条写 waiver（写进发布说明）。
