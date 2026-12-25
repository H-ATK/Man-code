# GAP-35 残项矩阵与恢复后执行清单（D180 更新安装；task-63 / D206；2026-12-25）

> **状态**：**GAP-35 OPEN**；语言侧 Inno/tar/deb/rpm 已按 D180 实现并有本机/WSL fixture 证据（`1f793719` + 本轮干净树复验）；**clean VM、真实 full 包/候选、便携 zip、编辑器 Gate-E、独立复核/验收未完成**；**不写“已支持/已验收/已实现（对外）/1.0 安装通过”**；不发布/P0 不 waiver/L2。
> **依据**：`22` GAP-35（关闭条件）、`14` §3.9.10/§3.9.3/§3.9.4、`15` 安装验收、`19` D180、编辑器 `16` §3.3.5/`24` GE-02-7/C-13、`1f793719`、`verify-install-update-d180-2026-12-25*`、`verify-install-update-d180-recheck-2026-12-25*`、`verify-install-update-d180-clean-env-2026-12-25.md`。
> **状态图例**：`DONE-LOCAL`=代码/证据在本机/WSL fixture 通过（非 clean VM/非验收）；`PARTIAL`=部分路径/口径有边界；`BLOCKED`=环境/权限阻塞；`TODO`=未做；`OUT-OF-SCOPE`=本轮不做（需决策/另行派工）。

## 1. 语言侧已做（DONE-LOCAL；`1f793719` + 复验）

| # | 项 | 状态 | 证据/实现 | 残余（未覆盖） |
|---|---|---|---|---|
| L1 | Windows Inno：合法旧版（`install-manifest.json`）→静默旧卸载→校验清空→装新；失败/残留中止不覆盖；单 unins | DONE-LOCAL | 更新 smoke **105P/0F**（重跑 104P/0F，仅差 dist\out 守卫）；`update-helper.ps1`+`inno.iss` `PrepareToInstall` | clean Win VM、真实 full installer、旧卸载 exit0 但仍残留、180s 超时、legacy key、多旧安装、产品目录内用户文件、磁盘满/权限 |
| L2 | Windows B04 无 manifest 中断残余：清 stale Inno 簿记/[InstallDelete]→fresh；不当作旧版/不删用户文件 | DONE-LOCAL | interrupt smoke **31P/0F**；helper `Clear-IncompleteState` | clean VM；无 manifest 却在其它注册根（ABORT(3)）未注入测试；legacy 指向其它目录（ABORT(3)）未测 |
| L3 | Windows 旧 unins 损坏/不可用→中止不覆盖（不再“重装覆盖修复”） | DONE-LOCAL | 4a 0 字节、4b 非 Inno exe（`where.exe` exit2）→ exit≠0、ABORT(2)、A 完整、B 未装、用户文件保留 | clean VM；真实 full 包；残留超时 |
| L4 | Windows 跨根（registry 指向另一旧根）检测/卸载；PATH 仅新 bin；旧快捷方式/注册/卸载项清空；用户文件/外部工程保留 | DONE-LOCAL | 步骤 6（A@alt→B@target）；helper 日志 `valid old roots`/`old install cleared`；真实 `dist\out` 哈希守卫（提交运行） | clean VM/真实 full；`env`/缓存（当前 `cache_roots=[]`/无缓存实现，不适用）；用户目录外其他位置 |
| L5 | Windows 进程停止/单实例锁（`lanc`/未来 LSP） | **TODO/边界** | `inno.iss` `[UninstallRun]` 仅显式占位（“Nothing to stop: lanc is a CLI…future LSP daemon”）；无 `CloseApplications`/`AppMutex`/停进程/lock 实现 | D180/14 写“请求退出/停 lanc/LSP（单实例锁）”；语言侧当前仅 CLI、无 LSP；**运行中 lanc 场景未测**；编辑器 LSP 待 Gate-E；需决定/实现并测试（运行中旧 unins 失败→应中止） |
| L6 | Linux tar：默认更新/`--update`/`--force`→备份→旧 manifest 卸载→校验旧清空→装新；失败恢复旧；单 manifest；user 文件/配置保留；`--modify-path` 跨更新保留 | DONE-LOCAL | install-smoke **57P/0F**；upgrade-smoke **91P/0F**（默认/`--update`/`--force`、4b 旧卸载失败恢复、5/5c、profile 恰一次、用户 profile 内容保留） | clean Linux VM/真实发行版、真实 full tar、ENOSPC/硬断电、只读/root、多 profile 选择、`--update` 无旧安装错误（代码有、smoke 未加） |
| L7 | Linux tar 旧卸载失败/未清空→中止并从备份恢复旧、不装新 | DONE-LOCAL | 4b `chmod 500 lib/man`→`old install was not fully removed`/`previous install restored`/A 可运行/B 未装 | 真实 full tar/clean VM；权限/只读组合；旧卸载 exit 非 0 的注入 |
| L8 | Linux tar 无 manifest 半装仅 `--uninstall --force`/`--clean-partial`；损坏旧 manifest 拒绝且不动 | DONE-LOCAL | install-smoke 8、upgrade-smoke 4/7 | clean VM/真实 full tar；硬断电 |
| L9 | Linux tar 进程停止（运行中 `lanc`） | **TODO/边界** | 无停进程；旧卸载 `rm`（Linux 可 unlink 运行中文件）；未测运行中场景 | D180/14 “停 lanc/LSP”；需决定/测试；编辑器 LSP 待 Gate-E |
| L10 | deb/rpm：包管理器升级事务（old-only 移除/新装、无旧 manifest、单包、用户文件/配置保留、降级、purge/erase 零残留）；无 preinst 强删 | DONE-LOCAL | deb/rpm smoke **53P/0F**（dpkg fake root `--force-depends`；rpm `unshare -Ur` fake root `--nodeps --noscripts`）；`make-deb.py`/`make-rpm.py` 无 maintainer scripts | **真实 apt/dnf/发行版 clean VM**；依赖解析（fake root 用 `--force-depends`/`--nodeps` 绕过）；真实 full 包；包管理器事务期间瞬时旧/新并存未逐时刻观测；设计 14 “先移除旧包文件再装新包”需与包管理器语义对齐（见 C4） |
| L11 | 旧代码 F2P 对照（旧 Inno 24F/旧 tar 40F） | DONE-LOCAL | `old-code-contrast/`（Inno 81P/24F；tar 51P/40F）；本轮复验保留未重跑 | 独立 verify 可复跑；clean VM 上旧/新对照 |
| L12 | 证据完整性/干净提交树复验 | DONE-LOCAL | `1f793719` 47 文件/0 不一致/远端含；archive 重跑六套 ALL PASS；`evidence-integrity-audit.txt` | repair 自复验≠verify/independent 独立复核；重跑为 fixture/TEMP（非 clean VM）；旧代码 F2P 未在复验重跑 |

## 2. GAP-35 关闭关键路径（未做/阻塞）

| # | 项 | 状态 | 现状/证据 | 关闭所需 |
|---|---|---|---|---|
| G1 | 干净 Windows VM 更新演练（Inno） | **BLOCKED** | 无 Windows Sandbox；Hyper-V `Man-F04-Win11-BIOS` 存在但非提权 `Get-VM`/PSDirect/`Get-VMSnapshot` 拒绝；VM 端口 5985/5986/22/445/135 全闭；不发 UAC → ENV_BLOCKED（见 clean-env 记录） | 提权会话/用户执行；clean 快照；**含 D180 的真实 full installer A/B**；按 clean-env §3.1 跑更新/失败注入/卸载/零残留/用户文件；留原始证据 |
| G2 | 干净 Linux VM/真实发行版演练（tar/deb/rpm） | **BLOCKED** | 无 Linux VM 镜像/容器运行时；VBox/VMware/docker/podman 无；WSL 仅 Ubuntu（非 clean VM）；WSL 有 qemu+KVM 但无 Linux 镜像 | 用户提供 clean Linux VM 或批准 WSL qemu 云镜像；真实 full tar/deb/rpm A/B；按 clean-env §3.2 跑；真实 apt/dnf/rpm；证据 |
| G3 | 真实 full 包/候选构建与 D180 纳入 | **TODO/待决定** | `dist/out/ManLang-Setup-0.1.0-x64.exe` 仍 2026-12-22（D180 前）；full/portable zip 2026-12-22；C+4 冻结/DEFERRED；C+5=A；D180 不在任何候选/发布 | Lead/用户决定下一内部候选（B7 40/40 或 Gate-L 后）与 D180 纳入；重建 full stage/Inno/deb/rpm/tar；记录 hash；C+4/C+5 不动 |
| G4 | 便携 zip `install.ps1` D180（任务 62 明确范围外） | **TODO/OUT-OF-SCOPE** | 未改；最后 `b1d569b8`；仍 `-Force` 原地升级（旧 manifest 清理后覆盖）；旧 `install-upgrade-smoke.ps1` 仍测旧语义；portable zip 2026-12-22 未重打 | Lead/用户决定：实现 D180（先旧卸载→校验→装新/失败中止/单 unins/用户文件）+更新 smoke+F2P；或**显式延期并登记**；不得默认“已覆盖” |
| G5 | 编辑器更新（D180 统一；Gate-E） | **TODO** | 仅设计：`Man编辑器开发/设计文档/16` §3.3.5、`24` GE-02-7/C-13（`b4965c1`）；Gate-L 未过；Gate-E 实现未开始；编辑器安装/更新代码/证据无 | Gate-L→Gate-E；按 16/24 实现编辑器更新（先旧卸载→装新；config 保留/缓存兼容；失败中止；单实例/LSP 停进程）；clean Windows VM+Linux 容器验收；不绑定语言更新（各自更新+版本兼容检查） |
| G6 | 独立复核/验收（verify/independent） | **TODO** | task-62/63 均为 repair 自证据/自复验；verify/independent 未签 D180；15 验收 `[ ] 更新（D180/GAP-35）` 未勾；readiness/安装验收未含 D180 通过 | verify/independent 复核 `1f793719`+clean VM 证据+F2P+文档；不代签/不关闭；GAP-35 关闭前不宣称支持/验收 |
| G7 | GAP-35 关闭与状态同步 | **TODO（OPEN）** | 22 GAP-35 OPEN；14 §3.9.10/19 D180 当前状态行仍写“安装器代码尚未改造”（**已过时**，`1f793719` 已改语言侧）；15 checkbox 未勾（正确）；17/README/docs 索引/status 待同步 | 等 G1–G6 完成后：Lead/docs 同步 14/15/17/19/22/README/清单/AGENTS/HANDOFF/manifest/手册；记录 clean VM 证据、编辑器 Gate-E、verify/independent；才可评估 GAP-35 关闭；不发布 |

## 3. 边界/口径/文档残项（不能省略的事实）

| # | 项 | 状态 | 说明/动作 |
|---|---|---|---|
| C1 | D180 语义与设计差异：deb/rpm 非字面“先运行旧卸载器” | 已记录 | 包管理器升级事务；最终态无旧-only/无旧 manifest/单包；设计 14/22 需明确“包管理器事务 vs Inno/tar 字面”；不得写 deb/rpm 字面旧卸载器 |
| C2 | 合法旧版 unins 损坏→中止（不再覆盖修复）；B04 仅无 manifest 残余自动恢复 | 已记录 | 与旧 B04“重装覆盖损坏 unins 修复”语义不同；需在 14/19/22/docs 口径/用户说明中明确；旧安装需手工清理后重试 |
| C3 | 停进程/单实例锁（Windows/Linux；LSP 未来） | **TODO/边界** | 语言侧仅 CLI：Inno 占位、tar 无停进程；编辑器 LSP 待 Gate-E；Design 14/22 要求“停 lanc/LSP”；需实现/测试或明确 1.0 范围；运行中更新行为未验 |
| C4 | 缓存策略/旧缓存残留检查 | **边界/N/A（当前）** | 语言安装 manifest `cache_roots` 当前为空、无 Man 缓存实现；Inno/tar 不写缓存；保留用户工程/配置已测；GAP-35 关闭条件含“旧缓存残留检查”→ 若 1.0 引入缓存须定义+测试；文档说明当前无缓存 |
| C5 | 环境变量/注册表/快捷方式/PATH 校验 | DONE-LOCAL | Inno helper 校验 AppId 注册、PATH、开始菜单/桌面快捷方式、文件/unins/manifest；env 当前为空（无额外环境变量）；Linux profile 标记；real clean VM 待验 |
| C6 | 多版本并排/并存 | DONE-LOCAL（fixture） | Inno 单 AppId 旧版先卸；tar 单 prefix/manifest；deb/rpm 单包；未发现并存；多旧安装/自定义目录并存 Inno 未穷举；默认不支持并排（14） |
| C7 | 用户文件/配置保留 | DONE-LOCAL（fixture） | Inno 根用户文件+外部工程；tar `my-notes`/外部工程/用户 profile 内容/`--modify-path`；deb/rpm 工程/`~/.config/man`/`/etc/man`；产品目录内用户文件 Inno 保守中止（未测）；clean VM/真实包待验 |
| C8 | 设计/状态文档同步 | **PARTIAL/过时** | `14 §3.9.10`/`19 D180` 当前状态行“2026-12-24 尚未改造”过时；`15` `[ ] 更新` 正确未勾；`22` GAP-35 OPEN 正确；需 Lead/docs 更新为“语言侧代码已改+本机/WSL 证据；clean VM/真机/编辑器/便携 zip 未完成；GAP-35 OPEN”；本任务不改 14/19/22（范围） |
| C9 | 真实 `dist/out`/C+4/C+5 | 已核 | `dist/out` 旧构建未被触碰/重打；C+4 冻结 `candidate-c4-7539ff37`；C+5=A；D180 不在任何候选；不发布 |
| C10 | WSL/fake-root 与 clean VM 区分 | 已记录 | WSL Ubuntu 仅用户态；`unshare -Ur` rpm fake-root、dpkg `--root` fake-root、TEMP fixtures **均不算 clean VM**；GAP-35 关闭必须有 clean VM/真实发行版证据 |
| C11 | 证据命名/`.gitignore` | 已记录 | `*.log` 被忽略→证据以 `.log.txt` 提交；`summary.json`/`interrupt-recovery.json`/`icon-evidence.json` 原样；本轮证据在 `verify-install-update-d180-recheck-2026-12-25/` 与 `clean-env/` |
| C12 | 语言/编辑器版本兼容检查 | **TODO（Gate-E）** | D180 说编辑器/语言各自更新、不自动捆绑；兼容检查按各自设计；编辑器侧未实现；语言侧 manifest version 记录但无跨版本兼容检查需求；Gate-E 评估 |

## 4. 恢复后可执行清单（按依赖顺序；需用户/Lead 窗口与授权）

> **D0 决策（先做）**：① 是否/何时把 D180 纳入下一内部候选并重建真实 full 包（D178：C+4 冻结/C+5=A；等 B7 40/40 或 Gate-L；C+4/C+5/C+3/C+2 不动）；② 便携 zip `install.ps1`：实现 D180 或显式登记延期；③ 编辑器 Gate-E 排期/停进程/版本兼容口径；④ clean-env 授权：提权 Hyper-V 会话/用户执行，或提供 clean Linux VM，或批准 WSL qemu+KVM 云镜像（新环境，需下载）；⑤ docs 14/19 过时状态行同步（Lead/docs）。
> **硬约束**：不抢锁/不打断主线上门；不重打 C+4/C+5/C+3/C+2；不发布/P0 不 waiver/L2；不把 WSL/fake-root 当 clean VM；不写“已支持/已验收”。

### P1 Windows clean VM（G1）
1. 提权会话/用户执行：确认/恢复 `Man-F04-Win11-BIOS` clean 快照；清理 Man 残留；`New-PSSession -VMName` 可用（凭据沿用 `C:\ManVM` 现有约定，不写入仓库）；记录 `Get-VM`/快照/OS build。
2. 构建含 D180 的**真实 full** Inno A/B（或同候选两版；需 D0①）；复制到 VM；按 `clean-env` §3.1：装 A→建用户文件/外部工程→更新 B→断言 helper 日志/单 unins/旧-only 清除/注册/PATH/快捷方式/PATH 一次/用户文件；失败注入（0B/非 Inno unins；旧卸载残留；运行中 lanc）；B04 中断恢复；卸载零残留；失败中止保留 A。
3. 证据：setup/helper logs、PS transcript、文件/注册/PATH/快捷方式前后快照、VM 信息、快照名；`docs/l9.5/verify-install-update-d180-cleanvm-<date>/`；断言清单复用 `inno-upgrade-smoke.ps1`/interrupt smoke 的检查项（真实包而非 fixture）。

### P2 Linux clean VM/真实发行版（G2）
1. 用户提供 clean Linux VM（Ubuntu 24.04/Debian 12/Fedora 41+ 等）或批准 WSL qemu+KVM 云镜像（下载+cloud-init seed；注意资源/窗口）；
2. 构建含 D180 的真实 full tar/deb/rpm A/B（或同候选两版；D0①）；按 `clean-env` §3.2：tar（默认/`--update`/`--force`、`--modify-path`、旧卸载失败注入、半装、卸载零残留）；deb（`apt`/`dpkg` 升级、降级、purge、依赖、residue=0）；rpm（`dnf`/`rpm` 升级、降级、erase、依赖、residue=0）；用户工程/配置保留；运行中进程；证据：`dpkg.log`/`rpm -qa/-ql`、安装/卸载日志、文件/PATH/profile 快照、`uname`/`os-release`；`docs/l9.5/verify-install-update-d180-cleanvm-<date>/`。

### P3 真实 full 包/候选（G3）
- 按 D0① 决策：从含 D180 的候选构建 full stage → `package-full`/`make-deb.py`/`make-rpm.py`/Inno；记录 SHA256/SBOM/版本；**C+4/C+5/C+3/C+2 不动**；不发布；内部包仅本地；在 P1/P2 使用真实包；归档证据（大文件按 D54 放 `Man大文件`，不入库 git）。

### P4 便携 zip / 编辑器（G4/G5）
- 便携 zip：实现 D180（`dist/windows/install.ps1` 先旧卸载→校验→装新/失败中止/单 unins/用户文件；更新 `install-upgrade-smoke.ps1`+F2P；若延期则 Lead 显式登记 GAP-35 残项）。
- 编辑器：Gate-L→Gate-E；按 `Man编辑器开发/16 §3.3.5`、`24 GE-02-7/C-13` 实现/测试（干净 Win VM + Linux 容器；更新先卸后装；config 保留/缓存兼容；旧卸载失败中止；单实例/LSP 停进程；无旧文件/注册/关联残留；用户工程保留）；独立于语言更新（不自动捆绑）+版本兼容检查。

### P5 残项收口（C1–C4/C12）
- 停进程/单实例：Inno/tar/编辑器 LSP 的实现/测试或明确范围（运行中旧卸载失败→中止）；deb/rpm 包管理器语义与 14/22 对齐（“最终态无旧-only/无旧并存”；字面顺序不承诺，除非包管理器可证）；缓存策略（当前无缓存→文档说明；引入时定义+测试）；版本兼容检查（Gate-E）；旧安装 unins 损坏语义写入用户说明/14/19/22。

### P6 文档/独立复核/GAP-35 关闭（G6/G7）
- Lead/docs 同步：14 §3.9.10、19 D180 当前状态（改“语言侧已改+本机/WSL 证据；clean VM/真实包/编辑器/便携 zip 未完成；GAP-35 OPEN”）、15 `[ ] 更新`（保持未勾至 clean VM/验收）、17、22 GAP-35、README/docs 索引/手册、AGENTS/HANDOFF/manifest；**不把本地证据写成 clean VM/已验收**。
- verify/independent 独立复核（clean VM 证据、F2P、证据审计、口径）；独立通过后才评估 GAP-35 关闭；关闭后仍不发布（发布仅用户决定；1.0 全清单）。
- 最终门槛：`15` 安装/更新项、`22` GAP-35 关闭条件、编辑器 GE-02-7/C-13、verify/independent、clean VM 窗口证据、候选/文档同步均满足；否则保持 OPEN，不写“更新已支持/1.0 安装验收通过”。

## 5. 本轮未做/不改

- 未改任何代码/脚本（仅新增 docs/证据）；未重建/重打 `dist/out`、C+4/C+5/C+3/C+2/候选/归档；未碰 R23 WIP/主线 WIP/共享 docs；未抢锁/未跑 cargo/check 门；未启停 VM/未改 `C:\ManVM`；未发 UAC；未发布；P0 不 waiver；L2；GAP-35 OPEN。
- **审计后主分支更新（18:14 提交前核）**：R23 已提交 `2f5aae87`（IR-67 候选；R23 报告/门/CI/回填待；D180 文件未改；`1f793719` 仍唯一 D180 提交；本复验审计快照 `b05cb096` 为 R23 提交前）。
- 证据：`docs/l9.5/verify-install-update-d180-recheck-2026-12-25/`、`docs/l9.5/verify-install-update-d180-recheck-2026-12-25.md`、`docs/l9.5/verify-install-update-d180-clean-env-2026-12-25.md`、本文件 + `gap-35-residual-matrix-2026-12-25.json`。
