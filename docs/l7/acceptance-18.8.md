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
```

## 1. 15 条逐条表

| # | 验收 | 可执行命令 / 检查 | 期望 | 本机状态 |
|---:|---|---|---|---|
| 1 | Windows 双击 EXE 免管理员 | `ISCC dist\windows\inno.iss` → 干净 VM 双击 `Setup-*.exe` | 不弹 UAC；装到 `%LOCALAPPDATA%\Man` | SKIP：本机没装 Inno Setup，且需要干净 VM |
| 2 | Windows doctor/hello/LSP | `lanc doctor`；`lanc new hello`；`cd hello; lanc run`；LSP 发 `initialize` | `0 errors`；hello 运行；回 `serverInfo` | PARTIAL：本机 doctor/new/run/LSP 都跑过；**装完后的环境**待 VM |
| 3 | Windows 卸载干净/PATH 恢复/可升级 | 安装 → 卸载 → `lanc --version`；重装 → `lanc doctor` | 卸载后命令不可用；PATH 恢复；重装绿 | SKIP：需安装器 + VM |
| 4 | Windows arm64 | arm64 runner 跑 `doctor`/`hello` | 全绿 | SKIP：无 arm64 机器/runner |
| 5 | Debian/Ubuntu `dpkg -i` | `dpkg -i man_*.deb`；`lanc doctor` | 0 errors | SKIP：无 Linux 容器/宿主，deb 未打 |
| 6 | Fedora/RHEL `rpm -i` | `rpm -i man-*.rpm`；`lanc doctor` | 0 errors | SKIP：无 Linux 容器/宿主，rpm 未打 |
| 7 | Linux aarch64 | aarch64 Linux runner | 全绿 | SKIP：无 arm64 runner |
| 8 | `tar.zst` + `install.sh --prefix` 无 root | `tar -tf`；`sh install.sh --prefix $HOME/.local`；卸载 | 非 root 可装；卸载干净 | SKIP：本机无 `sh`/`zstd`；`dist/package.sh` 未在 Linux 验证 |
| 9 | Android `.so`（可选） | `file` / `readelf -h` / `nm -D` | 是 ELF .so、符号可见 | SKIP：L7d 未做 Android 目标，不能假装 |
| 10 | `lanc target add` + `lanc build --target` | 见 §0 | target 列表出现；产物机器类型正确（`.elf`） | **PASS（本机）**：aarch64 ELF `EM_AARCH64` |
| 11 | 离线安装可用 | 断网；`lanc target add --file <目录|.tar>`；重跑 | 成功；`doctor --target` 绿 | SKIP：本机无网络隔离环境；`--file` 单测已覆盖 |
| 12 | 不依赖系统 LLVM（全量）；slim 缺 LLVM 报错 | 全量包在无 LLVM 的 PATH 跑 `doctor`；slim 包同跑 | 全量绿；slim 给出可行动错误码 | PARTIAL：本机 `doctor` 的 D4 已真检 LLVM；**全量/slim 包**未打 |
| 13 | 安装包不含编辑器/系统源码 | `tar -tf`/`Get-ChildItem` 审计包内容 | 无 `Man编辑器开发`/`Pure系统开发`/`.git` | SKIP：需先打便携包（`dist/package.ps1`）再审计 |
| 14 | SHA256SUMS/签名/SBOM/LICENSE | `Get-FileHash`/`sha256sum -c`；签名验证；SBOM 文件 | 校验通过；签名可验；SBOM/LICENSE 在包内 | ⬜：`manifest.json` 每文件 sha256 已有；**签名/SBOM 未做** |
| 15 | 包体积预算 | `Get-Item`/`du -sh` | 全量 <800MB；slim <80MB；target 20–150MB | SKIP：需先打全量/slim 包 |

## 2. 额外的 CI 矩阵（不是 §18.8 的 15 条）

| 项 | 要求 | 状态 |
|---|---|---|
| CI | Windows x64/arm64 + Linux x64/aarch64 的 build/test/install smoke | ⬜ 仓库无 `.github/` |

## 3. 结论（不粉饰）

- **本机真正可执行的只有 #10、#12 的一部分**；#2 在"仓库内"可跑，但"装完后的环境"仍要 VM。
- #5/#6/#7/#8 需要 Linux/容器/arm64；#1/#3/#4 需要 Windows VM/arm64；
  #9 需要 Android 目标；#11 需要网络隔离；#13–#15 需要先打全量/便携/slim 包。
- **签名/SBOM 完全未做**（#14）：manifest 的 sha256 只是"内容没变"，不是"谁做的"。
- 1.0 冻结前要把上表 **全部变绿**，或逐条写 waiver（写进发布说明）。
