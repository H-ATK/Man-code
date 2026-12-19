# 待修专项第 284 轮：Windows full 进入发布流程 + 构建注入 commit + SHA256SUMS 合并（2026-12-19）

> 修复 AI 续期窗口（用户 2026-12-19：“继续。每轮结束后自动下一轮。先修能修的”；项目额度 130→160）。
> 轮次：第 284 轮 = 项目 **142/160**（续期窗口 12/30）。
> 来源：第 280 轮“修复 AI 280 发现（发布/打包；交主线/后续）”① Windows full 未进 `release.yml`、② 记“无 package-full 脚本”、④ full `--version` commit unknown、⑤ `SHA256SUMS` 未覆盖 full/deb/Inno。
> **范围**：`dist/package.ps1`、`.github/workflows/release.yml`、本证据、待修清单；不改编译器/语言/测试。

## 1. 核对/更正 280 轮的两处表述

- **② 更正**：Windows full **已有**可复现入口 = `dist/package.ps1 -Full -LlvmBin <LLVM bin>`（原脚本 164–258 行已打包私有 LLVM 6 工具 + MSVC/UCRT/SDK libs + `clang_rt.builtins`；不需要单独的 `package-full.ps1`）。280 轮“无 package-full.ps1 → 不可复现”不准确；真正缺的是 release 流程未调用它。
- **④ 根因**：`crates/lanc/src/cli.rs` 的 `COMMIT = option_env!("MAN_COMMIT")`（未设置 → `commit unknown`）；`package.ps1` 只把 commit 写进 manifest、构建时未设 `MAN_COMMIT`。`release.yml` 的 Linux full 也一样：`cargo build --release -p lanc` 未带 `MAN_COMMIT`（仅 `package-full.sh` 传了 manifest 用值）。

## 2. 修改（`dist/package.ps1`）

1. **`-Commit <hash>` 参数**（默认 `git rev-parse --short HEAD`）→ manifest `commit` 与构建注入统一。
2. **构建时注入 `MAN_COMMIT=$commit`**（restore 原值）；`--version`/`env --json` 显示真实 commit（不再 `unknown`）。
3. **`-LlvmBin` 注入进程 `PATH`**（脚本开头）：`Get-LlvmVersion`/`llvm-objdump` CRT 检查/`-Full` 在无系统 LLVM 的 CI runner 上也能工作。
4. **`SHA256SUMS` 改为合并更新**：读已有行 → upsert 当前 zip → 按文件名排序写回（此前每次覆盖，full 与 portable 互相顶掉，只剩最后一行）。
5. 去掉文件内唯一非 ASCII 注释（`dist/package.ps1` 头注要求 ASCII-only；Windows PowerShell 5.1 读无 BOM UTF-8 会乱码）。

## 3. 修改（`.github/workflows/release.yml`）

- **新增 `windows-full (windows)` job**：
  1. 下载 LLVM 23.1.7 Windows tar.xz（与 `ci.yml` 同源/同校验思路；`curl -fL --retry 3`）→ 定位 `bin`（`clang.exe`+`llvm-as.exe`）；
  2. `./dist/package.ps1 -Full -LlvmBin $env:LLVM_BIN -OutDir dist/out -Commit $env:GITHUB_SHA`（构建 release 静态 CRT + 私有 LLVM + MSVC/UCRT/SDK + SBOM/manifest）；
  3. **干净 PATH sanity**（`PATH=C:\Windows\System32;C:\Windows`，`MAN_LLVM`/`MAN_HOME` 清除）：manifest `kind=portable-zip-full`/`llvm=23.1.7`/`commit=$GITHUB_SHA`/`crt` 以 `bundled` 开头/`llvm_bundled=true`；`--version` 含 `LLVM 23.1.7` + `commit $GITHUB_SHA`；`doctor` exit 0 且 `0 errors, 0 warnings`；`lanc new hello` + `lanc build` + 运行 `target\hello.exe` exit 0；
  4. 上传 `*-full.zip` 到 dev-latest；**合并** dev-latest 现有 `SHA256SUMS`（保留 portable/deb/Inno 行、补 full 行）后上传。
- **`linux-full` 修复**：`cargo build --release -p lanc` 注入 `MAN_COMMIT=${{ github.sha }}`；sanity 增加 `grep "commit $GITHUB_SHA"`（此前 Linux full `--version` 同样 `commit unknown`）。
- 头部注释更新（284）。

## 4. 本地实测（干净快照 `C:\tmp\man-origin-282` @ `ddd33e7`；`-Commit ddd33e7` 显式；仓库工作树/主线门未干扰）

命令：`powershell -File dist/package.ps1 -Full -LlvmBin C:\Users\20823\llvm\bin -Commit ddd33e7`（release 构建 17.74s；`D53 self-check` static CRT 通过；bundled LLVM 6 files/280.6 MB；MSVC/UCRT/SDK 436 files/142.5 MB；SBOM 447 files）→ `dist/out/man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip` **149,624,882 B**，sha256 `87eb8e2f…`；manifest：`kind=portable-zip-full`、`llvm=23.1.7`、`commit=ddd33e7`、`crt=bundled (lib/man/msvc/lib/x64: msvc+ucrt+um+clang)`、448 files。

随后 `-SkipBuild` 打 portable（`f7346564…`）：**`SHA256SUMS` 两行都在**（full + portable，按名排序）→ 合并修复生效。

**干净 PATH 实测**（解压 `C:\tmp\man-full-284`；`PATH=C:\Windows\System32;C:\Windows`；无 `MAN_LLVM`/`MAN_HOME`）：
- `lanc --version` → `lanc 0.1.0 (commit ddd33e7)` / `LLVM 23.1.7` / `host x86_64-pc-windows-msvc`（**commit 不再 unknown**）；
- `lanc env --json` → `"commit": "ddd33e7"`、`"llvm": "23.1.7"`；
- `doctor` → D4/D5/D6 全指向包内 `lib\man\llvm\bin`；D16 便携包完整（448 文件）；**0 errors, 0 warnings**；
- `lanc new hello` → `--check` → `build` → 运行 `hello.exe` **exit 0**。

## 5. 待发布验证（推送后回填）

- 推送含 `dist/**` + `release.yml` 的提交 → 触发 `release`：`linux-full`（含 commit 校验）+ `windows-full` 两 job；`ci` 同时触发。
- 验收点：release run 两 job 绿；dev-latest 出现新的 `man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip`（≈150MB，含当前 commit）、`SHA256SUMS` 含 full 行且保留 portable/deb 行、`SHA256SUMS-linux` 更新；`-full.tar.gz` 更新。**若 Windows job 在 runner 上失败，如实记录失败 step 并修复-前进（不声称已交付）。**

## 6. 待修清单更新

- “修复 AI 280 发现（发布/打包）”条：①→**已修（284）**；②→**更正**（`package.ps1 -Full` 已有；补 `-Commit`/PATH/合并）；③ Inno/deb slim（未变，交主线/后续）；④→**已修（284）**（Windows+Linux full 构建注入 `MAN_COMMIT`）；⑤→**已修（284）**（合并 SHA256SUMS + release Windows job 合并上传；本地 deb/Inno 行依赖 publish-artifacts 既有流程）；⑥ full `--version`/manifest commit 一致（已修）。
- 轮次：第 284 轮 = 项目 **142/160**（续期窗口 12/30）；待修专项 ㉓；最近更新 21。

## 7. 验证 / 提交 / 协作纪律

- 改动文件：`dist/package.ps1`、`.github/workflows/release.yml`、本证据、`规划清单/Man语言-待修清单.md`；
- 本地验证用快照（不占仓库 `target`；主线 R15 门运行中/收口中）；未碰主线 R15 WIP/收口文件与 Lead 迁移；只 `git add` 自己文件；写待修前抢锁；
- 无长驻进程/孤儿；**Gate-L 未过、无发布**（dev-latest 为开发期滚动预发布）。

## 8. 仍待修（下一轮起，待修清单 §3.2）

- 发布/打包遗留：Inno/deb 默认 full（D53）或 waiver；deb/Inno 行进 `SHA256SUMS`（自动）；`--version`/manifest commit 在本地 ad hoc 构建也可选（`-Commit` 已有）；release 资产保留策略；
- §18.8 剩余：干净 Windows VM、Debian/Ubuntu `dpkg -i`、rpm、Windows arm64、网络隔离、Android（可选）、target 包 §18.4b、干净 Linux full 端到端（QEMU+Alpine tar.zst/install.sh 已 PASS；release 资产本机下载受限）；
- DAP：CFI/多帧、pause、跨平台/裸机、词法块隐藏、move 状态不显示（观察用边界）、已知调试信息限制、`jmp` 链；
- `lanc test` 设计门（`String`/聚合断言 OQ-22；断言宏/参数化/跨文件 fixture）；
- Vec/String/str 小缺口（`vec_iter`/`vec_concat`、`str_split`/`str_replace`、`i64 as char`）；
- 性能 GAP-13、签名（D48 1.0 不做）、UEFI；
- 主线 GL-11a §6.2/GL-11b、P0 GAP-03（R15 第二刀已交；后续）/07/25、§18.4b。
