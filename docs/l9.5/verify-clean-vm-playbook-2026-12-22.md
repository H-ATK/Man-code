# 干净环境安装验收 Playbook（§18.8 尾项 + GL-10 S-4/S-5 + GL-11d；2026-12-22）

> 角色：并行 AI-2 `verify-release`（task-2）——把「干净 Windows VM / Fedora-RHEL 实机 / 干净 Linux VM / 离线 / 升级-降级-回滚 / 故障注入」做成**环境就绪后可直接照做**的验收清单。
> **状态：未执行。** 本机无干净 Windows VM、无 Fedora/RHEL 宿主、无干净 Linux VM、无 WSL 发行版/Docker、无网络隔离环境（见 `verify-release-readiness-2026-12-22.json` → `environment` / `environment_blockers`）。本文件**不写任何通过**；执行并回填证据后，才可由 Lead/修复 AI 更新 `docs/l7/acceptance-18.8.md`。
> **2026-12-22 18:1x VM 口径更新（Lead 决策）**：VM 可用于 clean OS / 安装 / 升级 / 回滚 / 离线 / Linux full，**但必须标 VM/虚拟，不冒充真机/物理 UEFI/板卡/NPU**。环境路线：GHA clean runners（`windows-latest`/`ubuntu-latest`/`ubuntu-24.04-arm` = GitHub-hosted Azure VM，脚本化）+ 本地 QEMU Linux（Alpine 最小探针已做，musl/portable 级；glibc VM 需 cloud image 同意）+ 本地 QEMU/Hyper-V Windows VM（需 ISO/许可或 Hyper-V/WSL 启用+重启）；详见 `verify-vm-env-plan-2026-12-22.md`。本 playbook 的 W1-W7/L1-Lx/离线/回滚步骤仍适用，**证据标签须写 VM/虚拟/环境来源**；真机/物理 UEFI/板卡/NPU/物理 air-gap 仍 `ENV_BLOCKED`（VM 不可替代）；GHA runner smoke 是 clean-runner VM 证据，不是物理机/交互 UAC；`rpm --root` 不是 Fedora dnf。
> 口径：**Gate-L 未过；无发布**；1.0 未完成。干净 VM 的 full 安装验收、Fedora/RHEL 实机、离线/回滚属于 §18.8 / GL-10 S-4 / GL-11d 的**未验项**；runner 上的 smoke 不能替代干净 VM，`rpm --root --nodeps --noscripts` 不能替代 Fedora `dnf`，QEMU 仿真不能替代真机。
> 关联：`docs/l7/acceptance-18.8.md`（§18.8 逐条表 + 开放项）；`docs/l9.5/gl-09-10-11d-verify-plan-2026-12-22.md`；`docs/l9.5/parallel-verify-requests-2026-12-22.md`（请求 F-02/F-03/F-04、环境 E-01..E-12）；`scripts/install-verify-artifacts.ps1`；`.github/workflows/release.yml`（dev-latest 构建/上传）；`dist/windows/inno-smoke.ps1`、`dist/windows/install-smoke.ps1`、`dist/linux/install-smoke.sh`（已有 D61/Inno runner smoke 参考）。

## 0. 先决条件（资产来源与完整性）

1. **选定候选 commit**（如 `<8sha>`）；从该 commit 触发的 CI/release（`release.yml`）**dev-latest** 取同一批资产：`ManLang-Setup-0.1.0-x64.exe`（full Inno）、`man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip`、`windows-portable.zip`、`man-lang_0.1.0_amd64.deb`、`man-lang-0.1.0-1.x86_64.rpm`、`linux-full.tar.gz`、`SHA256SUMS`、`SHA256SUMS-linux`；记录 **release run id + commit + 每个 asset 的 digest/大小 + 下载时间**。
   - **不要**用本机 `dist/out` 旧产物：本地 full/portable 与本地 `SHA256SUMS` 不一致、manifest commit 旧（`47dc7a0`/`9ccf705`）、旧 LICENSE/SBOM 为 MIT（见 `verify-install-artifacts-2026-12-22.json`）。
2. **先跑资产审计**（在下载机/VM 都行；只读）：
   ```powershell
   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\install-verify-artifacts.ps1 `
     -ArtifactsDir C:\tmp\dev-latest-assets -ExpectCommit <8sha> -Json C:\tmp\assets-audit.json
   ```
   期望 `verdict: OK`（`SHA256SUMS`/`SHA256SUMS-linux` 逐行匹配、zip manifest commit==`<8sha>`、SBOM/License 与 `LicenseRef-MITNC-1.0` 一致、禁用内容 0）。**不 OK 就不进 VM**。
   - **当前已知阻塞**：F-01（SBOM/License 仍 MIT）、F-03（需候选 commit 重建资产）未修前，该审计不会 OK → 先完成 requests F-01/F-03。
3. **环境清单**（执行前登记）：OS 版本/build、是否管理员、是否安装 Rust/LLVM/VS/GCC（应为无）、`PATH`、`MAN_LLVM`/`MAN_HOME`（应未设）、网络状态（在线/离线）、VM 快照点、宿主/CI run id。
4. 建议每个环境先做快照；所有命令保留原始输出（含 exit code），写入证据文件（建议路径 `docs/l9.5/release-cleanvm-evidence-<date>.md`，由 Lead 定归属；本线不代为填写）。

## 1. 证据记录模板（每项一行/一段）

```text
[项] W1 干净 Windows VM 双击安装（§18.8 #1/#16）
[环境] Windows 11 23H2 build 22631.x；用户 test（非管理员：whoami /groups 无 S-1-5-32-544）；无 rustc/cargo/clang/link；PATH=...；MAN_LLVM/MAN_HOME 未设；VM 快照 snap-01
[资产] release run <id> @ <commit>；ManLang-Setup-0.1.0-x64.exe 大小/digest；SHA256SUMS 行；下载时间
[命令+输出] （原样摘录关键行 + exit code）
[结论] PASS / FAIL / BLOCKED（原因）
[证据] 日志/截图路径（不入库大文件；引用摘要与路径）
```

判定规则：**未真正执行 = 未验（不得写 PASS）**；失败记 FAIL + 现象 + 是否 P0 损失（数据损坏/静默错值/无法启动/无法回滚）；环境不满足记 BLOCKED（写明缺什么）。

## 2. 干净 Windows x64 VM（§18.8 #1/#2/#3/#16；GL-10 S-4；GL-11D-08）

环境要求：Win10 22H2 或 Win11 23H2+（各做一次更好）；普通非管理员用户；**无** Rust/LLVM/VS/Git；快照；可获取 dev-latest 资产（或预置）。
> 说明：`inno.iss` 为 per-user 安装（`PrivilegesRequired=lowest`，`DefaultDirName={localappdata}\Programs\Man`）；具体卸载器/参数以 `dist/windows/inno-smoke.ps1` 为准。

### W1 双击 / 免管理员 / 完整载荷（§18.8 #1、#16）
- 双击 `ManLang-Setup-0.1.0-x64.exe`（或静默 `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /LOG=<log>`）。
- 检查：**无 UAC 提权弹窗**；安装到 `%LOCALAPPDATA%\Programs\Man`；安装含 `bin\lanc.exe` + `lib\man\llvm\bin\*`（full 私有 LLVM）+ `lib\man\msvc\*`（CRT/SDK）+ `LICENSE`/`manifest.json`/`sbom.spdx.json`；无 `Man编辑器开发`/`Man应用ui库`/`Pure系统`/`.git`。
- 记录：安装耗时、文件数/体积、开始菜单项、`HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\{AppId}` 卸载项、PATH 条目（隔离或真实 PATH 快照）。

### W2 干净 PATH / 干净 env 下 doctor + hello + LSP（§18.8 #2）
在新 shell（或把 PATH 设为 `C:\Windows\System32;C:\Windows`，清 `MAN_LLVM`/`MAN_HOME`）：
```powershell
$lanc = "$env:LOCALAPPDATA\Programs\Man\bin\lanc.exe"
& $lanc --version          # 期望：lanc 0.1.0 (commit <8sha>) + LLVM 23.1.7
& $lanc doctor             # 期望：0 errors, 0 warnings（D4/D5/D6 落到包内 LLVM/CRT；D16 包校验）
New-Item -ItemType Directory -Force "$env:TEMP\man-accept" | Out-Null; Set-Location "$env:TEMP\man-accept"
& $lanc new hello; Set-Location hello
& $lanc --check src\main.man
& $lanc build; .\target\hello.exe; "hello exit=$LASTEXITCODE"
```
- LSP：启动 `lanc lsp` 并发送 `initialize`（JSON-RPC），记录 `serverInfo` 与响应；随后退出（按 `cli`/`lsp` 既有协议/测试方式）。
- 期望：`--version` 含候选 commit 与 LLVM 23.1.7；`doctor` 0 errors/0 warnings；`hello` exit 0；LSP 返回 `serverInfo`。

### W3 卸载零残留 / PATH 恢复 / 可重装（§18.8 #3）
- 运行卸载器（`%LOCALAPPDATA%\Programs\Man\unins000.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART` 或开始菜单卸载）；检查：安装根目录消失（含 `lib\man`）、开始菜单项消失、卸载注册项消失、PATH 条目恢复（与安装前快照逐项一致）、`lanc` 不可用；重装后再 `doctor` 绿。
- 记录：卸载前后 `PATH`/注册表快照、残留检查命令与输出。

### W4 升级（§18.8 #3/#16；当前无 Inno 升级 smoke → 手工；F-02 补脚本后自动化）
- 先装 **旧候选 build**（如上一 commit 的 full Inno）→ 验证 `--version`/`doctor` → 再装 **新候选 build** 覆盖 → 验证版本/commit 更新、旧载荷无残留（旧 manifest 之外文件被清理）、`doctor` 0/0、hello、卸载零残留。
- 记录：旧/新 commit、安装顺序、旧文件清理、卸载残留。

### W5 降级 / 回滚（GL-10 S-4/S-5；当前无脚本 → 手工；判定需 Lead 定义）
- 定义（建议，待 Lead/发布线确认）：**回滚 = 重装上一候选 build（旧安装器覆盖新安装器）并验证回到旧 commit/行为**；**降级 = 在保留用户数据的前提下覆盖安装旧版本**。
- 步骤：新候选已装 → 运行旧候选 Inno 覆盖（或卸载后装旧版）→ 验证 `--version` 回到旧 commit、`doctor` 0/0、hello、用户数据（如 `%USERPROFILE%` 下示例项目/配置）未损坏；再升回新候选；卸载零残留。
- 记录：旧/新 commit、数据是否保留、是否出现"无法启动/数据损坏/无法回滚"（P0 则阻断）。

### W6 full zip 便携直跑（§18.8 #12/#15；无安装器）
- 解压 `man-lang-*-full.zip` 到空目录；干净 PATH/env；`bin\lanc.exe --version`（LLVM 23.1.7+commit）→ `doctor` 0/0 → `new/check/build/run`；检查包内无编辑器/UI/Pure/.git；`manifest.json` kind=`portable-zip-full`、`llvm_bundled=true`、`crt`=bundled、`commit`=<sha>。

### W7 离线（§18.8 #11）
- 断开 VM 网络（或防火墙隔离）后重复 W2/W6：`--version/doctor/new/check/build/run` 应可用；`lanc target add --file <目录|.tar>` 后 `doctor --target` 绿；观察无隐藏外连/自动更新/遥测行为（记录网络抓包或隔离环境观测）；离线安装（预置资产）可用。
- 记录：隔离方式、离线命令结果、是否有网络请求/自动更新提示。

## 3. Fedora / RHEL 实机（§18.8 #6；GL-11D-08）

环境：Fedora latest 或 RHEL 9/10 minimal（真实 dnf/rpm/SELinux；**不是** Ubuntu runner）；记录 `/etc/os-release`、SELinux 状态、是否管理员。

```bash
# 资产校验（SHA256SUMS-linux 含 rpm/deb/tar；SHA256SUMS 含 Windows 资产）
sha256sum -c SHA256SUMS-linux
# 安装（真实 dnf 依赖解析；rpm Requires: glibc）
sudo dnf install -y ./man-lang-0.1.0-1.x86_64.rpm
# 干净 env（无 MAN_LLVM/MAN_HOME；非 login shell）
env -i HOME="$HOME" PATH=/usr/bin:/bin /usr/bin/lanc --version   # 期望 LLVM 23.1.7 + commit <sha>
env -i HOME="$HOME" PATH=/usr/bin:/bin /usr/bin/lanc doctor      # 期望 0 errors, 0 warnings
cd "$(mktemp -d)" && env -i HOME="$HOME" PATH=/usr/bin:/bin /usr/bin/lanc new hello \
  && cd hello && env -i HOME="$HOME" PATH=/usr/bin:/bin /usr/bin/lanc --check src/main.man \
  && env -i HOME="$HOME" PATH=/usr/bin:/bin /usr/bin/lanc build \
  && ./target/hello; echo "hello exit=$?"
# 卸载/残留
sudo dnf remove -y man-lang
test ! -e /usr/bin/lanc && test ! -d /usr/lib/man-lang && test ! -d /usr/share/man-lang && echo RESIDUE_NONE
```
- 升级/降级/回滚（需旧/新两个 rpm；当前无脚本 → 手工；F-02 补）：旧 rpm 安装 → 新 rpm `dnf install`（或 `rpm -U`）→ 验证新 commit；`dnf install --oldpackage ./旧.rpm` / `rpm -U --oldpackage` 回滚 → 验证旧 commit；`dnf remove` 零残留。
- 记录：`rpm -q man-lang`、`rpm -q --requires`、`rpm -qpl`（或 `dnf repoquery`）、SELinux 告警、残留检查。
- 边界：ubuntu runner 的 `rpm --root --nodeps --noscripts` 只验 payload/安装数据库，**不能**替代 Fedora dnf/真实依赖/SELinux。

## 4. 干净 Linux VM（§18.8 #5/#8/#16；GL-11D-08）

环境：Debian 12 / Ubuntu 24.04 minimal（无 Rust/LLVM/GCC；非容器）；记录 `/etc/os-release`、用户/是否 root。

```bash
# 4A tar + install.sh --prefix（非 root 装/卸；§18.8 #8）
sha256sum -c SHA256SUMS-linux
tar -xzf linux-full.tar.gz -C "$HOME/man-full"
cd "$HOME/man-full" && sh install.sh --prefix "$HOME/.local"
"$HOME/.local/bin/lanc" --version; "$HOME/.local/bin/lanc" doctor
# 验证 doctor 0/0、new/check/build/run hello
sh install.sh --prefix "$HOME/.local" --uninstall
test ! -e "$HOME/.local/bin/lanc" && echo UNINSTALL_OK

# 4B full deb（§18.8 #5）
sudo dpkg -i man-lang_0.1.0_amd64.deb
env -i HOME="$HOME" PATH=/usr/bin:/bin /usr/bin/lanc --version
env -i HOME="$HOME" PATH=/usr/bin:/bin /usr/bin/lanc doctor
# hello（同上）；sudo dpkg -r man-lang；残留检查 /usr/bin/lanc、/usr/lib/man-lang、/usr/share/man-lang
```
- 升级/降级/回滚（旧/新两版 deb/tar；手工；F-02 后自动化）：装旧 → 装新 → 验证新 commit；降级/回滚装回旧 → 验证旧 commit + 用户数据未损；卸载零残留。
- 离线：断网后重复 4A/4B 的 `--version/doctor/new/check/build/run`；`target add --file`。
- 记录：`lsb_release -a`/`/etc/os-release`、安装/卸载 exit code、残留检查、离线结果。

## 5. 离线 / 网络隔离（§18.8 #11；GL-10 S-4）

- 隔离方式（任选并记录）：VM 网卡断开、宿主防火墙阻断、`ip link set <if> down`、或专用无网段。
- 验证：`--version`/`doctor`/`new`/`check`/`build`/`run` 全部离线可用；`doctor --target` 与 `target add --file` 离线可用；**无**自动更新/遥测/强制联网（记录是否有外连尝试/提示；结合代码审计：本次 grep 未见 telemetry/auto-update 代码，但仍需运行态观察）。
- 记录：隔离方式、命令结果、抓包/日志（若有外连）。

## 6. P0 损失 / 故障注入演练（GL-10 S-5；当前无脚本 → 建议 F-02 落地后执行）

目标：验证「数据损坏 / 静默错值 / 无法启动 / 无法回滚」会被**拒绝或可恢复**，不静默发生。建议场景（判定待 Lead/发布线定稿）：

| 场景 | 操作 | 期望（建议） | 记录 |
|---|---|---|---|
| 制品损坏 | 复制资产并改 1 字节 / 截断 zip/deb/rpm | `SHA256SUMS` 校验失败；安装/解包前拒绝；`install-verify-artifacts.ps1 -Strict` 非 0 | 失败信息、是否拒绝 |
| commit 不符 | 用旧 commit 资产冒充候选 / manifest.commit 不符 | 资产审计报 `commit-mismatch`；验收脚本/流程拒绝；不得静默用旧版 | 是否拦截 |
| 安装中断 | 安装中强杀/断电（VM 快照恢复） | 重装/卸载可恢复；无残留半装导致无法启动；用户数据不损 | 恢复步骤/结果 |
| 回滚失败 | 装新后回滚旧中断/旧包缺失 | 能识别失败并回到可启动状态（或明确错误）；不静默留下混合版本 | 状态/版本核验 |
| 离线启动失败 | 断网 + 缺私 LLVM/CRT 的 slim 形态 | 明确可行动错误码/提示（如 doctor D4/D5/D6 + `E-DOCTOR-*`）；不静默错值 | 错误信息 |
| 数据损坏 | 用户示例/配置 + 升级/回滚/卸载 | 用户文件保留（不误删）；卸载只删安装清单内文件；`install-manifest.json` 记录可审计 | 前后对比 |

> 现状：无故障注入用例；`inno-smoke`/`install-smoke`/`linux-install-smoke` 只覆盖正常装/卸（及 D61 `-Force` 升级清理）。本线在 requests F-02 提请发布线补脚本；本表可作为用例输入。

## 7. 结果回填与关闭映射

| 验收项 | 对应 §18.8 | 补齐后回填位置 | 备注 |
|---|---|---|---|
| W1/W2/W3/W4/W5/W6 | #1/#2/#3/#12/#15/#16 | `docs/l7/acceptance-18.8.md` §1 表 + §3/§0.x 复核段 | 需记录 commit/run/环境；干净 VM 结论才可把 PARTIAL 改 PASS |
| F（Fedora/RHEL） | #6 | 同上 | 真实 dnf/rpm/SELinux |
| L（干净 Linux） | #5/#8/#16 | 同上 | 独立 VM，非 runner |
| O（离线） | #11 | 同上 | 网络隔离 |
| 故障注入/回滚 | GL-10 S-4/S-5；§18.8 #3 相关 | 同上 + 发布检查表（REL-07） | P0 损失不得 waiver |
| 真机（E-07/E-08） | GL-11D-01/02 | `docs/l9.5/` 专用证据（由执行方/Lead 定） | 不属本 playbook 的 VM 项；QEMU ≠ 真机 |

**关闭判定**：`docs/l7/acceptance-18.8.md`、`status/manifest.json`、`规划清单/Man三环Gate清单.md` 为共享/主线程文档，**本线不写**；本线提供事实与审计（`verify-release-readiness.ps1` 可重跑核对）；由 Lead 统一集成/更新。**当前这些项全部保持未验/PARTIAL/SKIP，不得提前写通过。**

## 8. 当前阻塞与下一步

- **阻塞**：E-01 干净 Windows VM、E-02 Fedora/RHEL、E-03 干净 Linux VM、E-06 离线环境未提供；F-01（SBOM/License）/F-03（候选 commit 资产）未修 → 资产审计不会 OK；F-02 回滚/离线/升级 smoke 脚本未补；F-04 回填待实跑。
- **本线下一步（待 Lead 派单）**：① 候选 commit 资产审计/证据重生成清单；② 发布前检查表 + 故障注入用例草案；③ 环境就绪后按本 playbook 执行并回填（或转交修复 AI/发布线执行、本线复核）；④ 独立评审计划。
- **本机可做的部分证明（非替代）**：QEMU + Alpine 可跑既有 `scripts\linux-smoke.ps1` / `scripts\linux-install-smoke.ps1`（Linux 宿主 quick smoke / D61 安装往返）；但它们是 QEMU 仿真/Alpine，不是干净 VM、不是 Fedora/RHEL、不是 Linux 全量、不是真机；本轮未运行（B4-R1 收口后/B4-R2 前只读窗口，未跑 QEMU/构建）。
