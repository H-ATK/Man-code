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

## 5. 发布实跑（已验，2026-12-19 14:47–14:52）

- **首跑 run `50455598540`（`505805c`）**：`linux-full (ubuntu)` success（06:40:27→06:42:50Z）、**`windows-full (windows)` success**（06:40:23→06:43:09Z，2m46s）；dev-latest 出现新 Windows full `153,096,900 B`（digest `sha256:637d3533…`）。但 `SHA256SUMS` 仍只有 full 一行（114 B）→ 查明：**旧远端 `SHA256SUMS` 本来就只含 full 行**（114 B = full 行；portable/deb 从未列入），合并旧文件无法补出缺失行 → ⑤ 需二改。
- **二改 `60d8a7d`**：`windows-full` 上传步骤改为**从 dev-latest Windows 资产 digest 重建 `SHA256SUMS`**（`Invoke-RestMethod` 取 release assets 的 `digest`，跳过 `SHA256SUMS*`/linux；再 upsert 当前 full zip 的本地 sha256）。**run `50456358839`（`60d8a7d`）**：`linux-full` success（06:48:55→06:50:56Z）、`windows-full` success（06:48:52→06:51:36Z）。
- **验收（14:52 查询 dev-latest）**：
  - `SHA256SUMS` = **324 B，3 行**：`man-lang_0.1.0_amd64.deb`、`man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip`、`man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip`（均与资产 `digest` 一致）；
  - 新 Windows full：**153,096,901 B**，digest `sha256:7ff1e2fc…`，更新 06:51:31Z；Linux full：173,710,789 B，06:50:51Z；`SHA256SUMS-linux` 更新（106 B，含新 Linux full hash）；portable/deb 仍为 12-12/12-13 资产（未重建，digest 不变）；
  - `--version` commit 校验由两 job 的 sanity 步骤通过（`linux-full` 新增 `grep "commit $GITHUB_SHA"`；`windows-full` 干净 PATH 断言 `commit $GITHUB_SHA`）；
  - 注：Inno 安装器不在 dev-latest 资产中；若日后上传（带 digest），重建逻辑会自动纳入。
- **CI**：`505805c` CI `50455598605` **success**（3 job）；`60d8a7d` CI 推送后触发（见轮次报告）；`fc24aa5`（R15 收口）CI success → 迁移导致的 Windows CI 红已消；`9fd38e3`/`fcf432d`/`4e66088` 的 CI 红均发生在 R15 迁移兼容修复（`grammar_contract` 读 `设计文档/05`）之前，已由 R15 修复（见 283/284 轮报告）。

## 6. 待修清单更新

- “修复 AI 280 发现（发布/打包）”条：①→**已修（284）**（release run 双绿）；②→**更正**（`package.ps1 -Full` 已有；补 `-Commit`/PATH/合并）；③ Inno/deb slim（未变，交主线/后续）；④→**已修（284）**（Windows+Linux full 构建注入 `MAN_COMMIT`，两 job sanity 校验 commit）；⑤→**已修（284，二改）**（`SHA256SUMS` 由 dev-latest 资产 digest 重建：3 行 deb+full+portable；本地 `package.ps1` 合并更新；deb/Inno 行覆盖由重建逻辑保证）；⑥ full `--version`/manifest commit 一致（已修）。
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
