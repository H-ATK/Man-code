# 待修专项第 280 轮：§18.8 安装验收复核 + Windows full/slim 包干净环境实测 + 发布缺口发现（2026-12-19）

> 修复 AI 续期窗口（用户 2026-12-19：“继续。每轮结束后自动下一轮。先修能修的”；项目额度 130→160）。
> 轮次：第 280 轮 = 项目 **138/160**（续期窗口 8/30）。
> 待修来源：§3.2 “**§18.8 的 15 条**：已逐条可执行化（`docs/l7/acceptance-18.8.md`）；本机 #10/#13/#15 PASS、#2/#12/#14 PARTIAL，其余 SKIP（需要 VM/容器/arm64/安装器/网络隔离）” + 打包/验收/文档修复。
> **范围**：只做**验收复核与文档/证据**（`docs/l7/acceptance-18.8.md` 更新、本证据、待修清单+镜像）；**不改编译器/脚本/发布 workflow**（缺口写待修“交主线/后续”）。未碰主线 R13 WIP。

## 1. 本机实测（干净 PATH：`C:\Windows\System32;C:\Windows`；`MAN_LLVM`/`MAN_HOME` 未设）

### 1.1 Windows full zip（`dist\out\man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip`，149,038,027 B；manifest `commit=47dc7a0`，`kind=portable-zip-full`，`llvm_bundled=true`）
- 解压 449 文件 / 446,265,209 B：`bin/lanc.exe` + `lib/man/llvm/bin/*` + `lib/man/msvc/*` + LICENSE/manifest/mans.lock/mans.toml/README/sbom；
- `bin\lanc.exe --version` → `lanc 0.1.0 (commit unknown)` / `LLVM 23.1.7` / host x86_64-pc-windows-msvc；
- `doctor`：`D4 llvm-as 23.1.7（C:\tmp\man-full-280\lib\man\llvm\bin\llvm-as.exe）`、`D5 ld.lld`、`D6 clang` 全 `[ok]`（**走包内 LLVM**）+ `0 errors, 0 warnings`；
- `lanc new hello` → `--check` exit 0 → `lanc build` exit 0（`已构建 hello → …\target\hello.exe`）→ 运行 exit 0。

### 1.2 Slim portable zip（`…-portable.zip`，922,473 B；manifest `commit=9ccf705`，`kind=portable-zip`）
- 7 文件（`bin/lanc.exe` 2,384,384 B + 6 个元数据/文档）；`--version` 打印 `LLVM 未找到（doctor 的 D4 会说明怎么装）`；
- `doctor`：`D4 (E-DOCTOR-LLVM) 找不到 llvm-as`、`D5 (E-DOCTOR-LLD)`、`D6 (E-DOCTOR-CLANG)` 各 FAIL 且带建议；`3 errors, 0 warnings`；
- `--check` exit 0；`lanc build` → `错误：跑不了 clang：program not found` + `构建失败（编译驱动退出码 1）`（slim 下需系统 LLVM；D4 建议可行动）。

### 1.3 其他包（内容审计）
- **deb** `man-lang_0.1.0_amd64.deb` 857,242 B：`usr/bin/lanc`（ELF x86_64 2,069,448 B）+ 文档；control `Architecture: amd64`、**无 Depends**、说明 clang/ld.lld 为运行期依赖 → **slim 形态（无私有 LLVM）**；未在 Debian/Ubuntu 实跑 `dpkg -i`（本机无 Linux/WSL；Alpine 非 Debian，不冒充）；
- **Inno** `ManLang-Setup-0.1.0-x64.exe` 2,772,637 B：`inno.iss` 的 `Source:` = `dist\stage\*`（slim 便携包 6 文件，无 LLVM）→ **安装器是 slim，不是 full**（D53“对外默认 full 自包含”缺口）；
- 内容审计：full 449 / slim 7 / deb 11 条目，**均无** `Man编辑器开发`/`Man应用ui库`/`Pure系统开发`/`.git`；
- 校验：portable zip sha256 = `dist\out\SHA256SUMS` 记录值；full zip `8dfcfb91…`、deb `ce80dae4…` 与 dev-latest asset digest 一致但**不在 `SHA256SUMS`**；full/slim manifest 每文件 sha256；`sbom.spdx.json` SPDX-2.3/MIT；LICENSE（MIT）在包内。

## 2. 复核发现（发布/打包流程缺口；待修“交主线/后续”）

1. **Windows full 未进发布流程**：`.github/workflows/release.yml` 只构建/上传 Linux full（`linux-full (ubuntu)` → `dev-latest`）；dev-latest 的 Windows full 仍是 **2026-12-12**（manifest `47dc7a0`；`updated_at=2026-12-12`）；当前 HEAD 的 Windows full 包不存在；
2. **无 `dist/package-full.ps1`**：Windows full 包当时为 ad hoc 产出 → 不可复现构建（Linux 有 `dist/linux/package-full.sh`）；
3. **Inno/deb 为 slim（非 full）**：与 D53“对外默认 full 自包含”不一致（AGENTS 已列“`dist/package.ps1` 仍只打 slim”缺口；本轮补充：安装器/deb 也 slim，Windows full 单独 zip 且未进安装器/发布流程）；
4. **commit 追溯**：full zip manifest `commit=47dc7a0`，但 `bin\lanc.exe --version` 打印 `commit unknown`（构建未烘 `MAN_COMMIT`；Linux full 由 release.yml 传 `MAN_COMMIT=$GITHUB_SHA`）；slim manifest `9ccf705`；
5. **`SHA256SUMS` 只列 portable zip**（full/deb/Inno 未列；只有 release asset digest）。

**已更新**：`docs/l7/acceptance-18.8.md`（015 条逐条状态 + §0.1/§0.2 复核实测/产物+commit、§2 CI 矩阵、§3 结论与缺口；保留“全绿或逐条 waiver”的 1.0 冻结口径）。

## 3. §18.8 逐条结论（2026-12-19）

- **PASS**：#7（Linux arm64 runner：build+CLI；产物构建=§18.4b）、#8（QEMU+Alpine tar.zst/install.sh）、#10（交叉 target）、#13（包内容审计）；
- **PARTIAL**：#2/#12（full 干净 PATH 实测绿，但 full 是 12-12 旧构建、当前 HEAD full 不存在、Windows full 未进发布流程；slim 报错可行动；installer/deb slim）、#14（portable hash 有 SHA256SUMS；full/deb 只有 asset digest；SBOM/LICENSE 齐；签名 D48 不做）、#15（full 149MB<800MB、slim 0.92MB<80MB；target 包 §18.4b 未产）、#5（deb 已打、未在 Debian/Ubuntu 实跑）、#1/#3/#16（Inno 静默装/卸 ALL PASS；干净 VM 双击/免 UAC/升级未验；安装器 slim）；
- **SKIP**：#4（Windows arm64 无宿主）、#6（无 rpmbuild/Fedora 宿主）、#9（Android 未做）、#11（无网络隔离）。
- 未做/阻塞：WSL 未安装（`wsl.exe -l -v` 报未安装）；GitHub release 资产下载本机受限（curl 连接重置；173MB Linux full 无法在本机复测）；无 Docker；本机无 Debian/Ubuntu/rpm 宿主 → #5/#6 实跑、干净 Linux full 端到端仍缺。

## 4. 验证 / 提交 / 协作纪律

- 改动文件：`docs/l7/acceptance-18.8.md`、本证据、待修清单+镜像（**无代码/脚本/workflow 改动**）；未碰主线 R13 WIP（`l-borrow/src/move_check.rs`、`l-hir/src/resolve.rs`、docs 等）；
- 实跑均为本机命令（解压/`doctor`/`new`/`--check`/`build`/运行/hash/内容审计），无长驻进程；未并发跑全量 `scripts\check.cmd`（协作规则）；
- 提交/CI：见收口报告（`f947c0c` 之后新提交）；**Gate-L 未过、无发布**。

## 5. 仍待修（下一轮起，待修清单 §3.2）

- 发布/打包（交主线/后续）：Windows full 进 `release.yml` + `dist/package-full.ps1`；Inno/deb 默认 full（D53）或明确 waiver；full `--version` 带 commit；`SHA256SUMS` 覆盖 full/deb/Inno；
- §18.8 剩余：干净 Windows VM（#1/#3/#16）、Debian/Ubuntu `dpkg -i`（#5）、rpm（#6）、Windows arm64（#4）、网络隔离（#11）、Android（#9，可选）、target 包（§18.4b）、干净 Linux full 端到端；
- 主线（交主线）：`&dyn Trait` 字段/payload 解析；`Vec<&dyn Trait>` `.方法()` 误报 `E-DOUBLE-DROP`；§18.4b 交叉 target 包/arm64 宿主产物；
- DAP：CFI/多帧回溯、运行中 `pause`、跨平台/裸机、词法块结束隐藏；payload 不可表示（仅不可命名闭包 + 编译器缺口）；已知调试信息限制（第 273 轮行表回跳）；`jmp` 链/优化尾调不识别；
- 明确不做（观察用求值边界）：`*p.f()`/函数调用求值；
- `lanc test`：`String`/聚合断言设计门（OQ-22）；断言宏/参数化/跨文件 fixture（非 v1/设计门）；
- 性能 GAP-13、签名（D48 1.0 不做）；Vec/String/str 小缺口；
- 主线 GL-11a §6.2/GL-11b、P0 GAP-03/07/25。
