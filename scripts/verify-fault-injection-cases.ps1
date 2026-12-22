# verify-fault-injection-cases.ps1 - 故障注入/升级-回滚-离线用例目录 + 覆盖度审计（只读；不执行任何破坏性操作）
#
# 用途（并行 AI-2 verify-release / task-3 二期）：
#   把"升级/降级/回滚/断电/离线/包损坏/权限/安装失败"等 P0 损失/发布稳定性场景做成**结构化用例目录**
#   （release-fault-injection-2026-12-22.md 的机器可读版本），并**只读**审计当前仓库已有覆盖：
#   - 哪些用例有只读审计/测试/现有 smoke 覆盖（automated/partial/manual_playbook/none）；
#   - 哪些必须补脚本（F-02）或在隔离环境执行（E-13）；
#   - 当前**全部用例未执行**（本脚本不运行安装器/不破坏任何文件/不联网/不跑 cargo）；
#   - `-Execute` 仅占位并拒绝。
#
# 重要：本脚本只生成目录与覆盖度；不会、也不能证明任何用例通过。破坏性用例只能在隔离 VM/快照中由
#       修复/发布线按 Lead 批准窗口执行（见 release-fault-injection-2026-12-22.md §6）。
#
# 用法：
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-fault-injection-cases.ps1
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-fault-injection-cases.ps1 -NoWrite
#
# 写入范围：docs\l9.5\verify-*。

param(
    [string]$Json = "docs\l9.5\verify-fault-injection-cases-2026-12-22.json",
    [switch]$NoWrite,
    [switch]$Execute
)

$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false) } catch { }
$OutputEncoding = New-Object System.Text.UTF8Encoding($false)

if ($Execute) {
    Write-Host 'ERROR: -Execute is intentionally NOT implemented. This script only catalogs cases; it never runs installers, corrupts files, or removes anything.'
    Write-Host '       Destructive cases run only in an isolated VM/snapshot per Lead-approved window (E-13) - see docs/l9.5/release-fault-injection-2026-12-22.md.'
    exit 2
}

$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    function Read-Text([string]$rel) {
        $p = Join-Path $root $rel
        if (-not (Test-Path -LiteralPath $p)) { return $null }
        try { return (Get-Content -LiteralPath $p -Raw -Encoding UTF8) } catch { return $null }
    }
    function Has-File([string]$rel) { return (Test-Path -LiteralPath (Join-Path $root $rel)) }
    function Git-Out([string[]]$gitArgs) { try { return ((& git -C $root @gitArgs 2>$null) | Out-String).Trim() } catch { return '' } }
    function Short8([string]$s) { if (-not $s) { return '' }; $s = $s.Trim(); if ($s.Length -le 8) { return $s }; return $s.Substring(0, 8) }
    function Any-Match([string]$text, [string]$pattern) { return [bool]($text -and $text -match $pattern) }

    $headFull = Git-Out @('rev-parse', 'HEAD')
    $headShort = Short8 $headFull
    $headDate = Git-Out @('log', '-1', '--format=%cs')
    $statusLines = @()
    try { $statusLines = @(& git -C $root status --porcelain 2>$null) } catch { }
    $dirtyFiles = @($statusLines | Where-Object { $_ -and $_.Trim().Length -gt 0 } | ForEach-Object { $_.Trim() })
    $lockPresent = Test-Path -LiteralPath 'C:\Users\20823\Desktop\Man本地文件\ai-write.lock'
    $gateRunning = $false
    try {
        $gateRunning = @(Get-CimInstance Win32_Process -ErrorAction SilentlyContinue | Where-Object { $_.Name -eq 'cargo.exe' -or ($_.CommandLine -and $_.CommandLine -match 'check\.(cmd|ps1)') }).Count -gt 0
    } catch { }

    # ---- read-only coverage scan (existing scripts/workflows/docs) ----
    $innoSmoke = Read-Text 'dist\windows\inno-smoke.ps1'
    $winInstallSmoke = Read-Text 'dist\windows\install-smoke.ps1'
    $linInstallSmoke = Read-Text 'dist\linux\install-smoke.sh'
    $innoIss = Read-Text 'dist\windows\inno.iss'
    $releaseYml = Read-Text '.github\workflows\release.yml'
    $ciYml = Read-Text '.github\workflows\ci.yml'
    $playbook = Read-Text 'docs\l9.5\verify-clean-vm-playbook-2026-12-22.md'
    $auditScript = Read-Text 'scripts\install-verify-artifacts.ps1'
    $coverageSources = [ordered]@{
        install_verify_artifacts_script = Has-File 'scripts\install-verify-artifacts.ps1'
        clean_vm_playbook                = Has-File 'docs\l9.5\verify-clean-vm-playbook-2026-12-22.md'
        inno_smoke                       = Has-File 'dist\windows\inno-smoke.ps1'
        d61_windows_install_smoke        = Has-File 'dist\windows\install-smoke.ps1'
        d61_linux_install_smoke          = Has-File 'dist\linux\install-smoke.sh'
        inno_script                      = Has-File 'dist\windows\inno.iss'
        release_workflow                 = Has-File '.github\workflows\release.yml'
        ci_workflow                      = Has-File '.github\workflows\ci.yml'
        conformance_tests                = Has-File 'crates\lanc\tests\conformance.rs'
        miscompile_probes                = Has-File 'crates\lanc\tests\miscompile_probes.rs'
        linux_install_smoke_qemu         = Has-File 'scripts\linux-install-smoke.ps1'
        linux_smoke_qemu                 = Has-File 'scripts\linux-smoke.ps1'
        flags = [ordered]@{
            inno_upgrade        = Any-Match $innoSmoke '(?i)upgrade'
            inno_rollback       = Any-Match $innoSmoke '(?i)rollback|downgrade'
            inno_offline        = Any-Match $innoSmoke '(?i)offline'
            inno_privileges_lowest = Any-Match $innoIss 'PrivilegesRequired=lowest'
            d61_win_upgrade     = Any-Match $winInstallSmoke '(?i)upgrade'
            d61_lin_upgrade     = Any-Match $linInstallSmoke '(?i)upgrade'
            d61_rollback        = (Any-Match $winInstallSmoke '(?i)rollback|downgrade') -or (Any-Match $linInstallSmoke '(?i)rollback|downgrade')
            d61_offline         = (Any-Match $winInstallSmoke '(?i)offline') -or (Any-Match $linInstallSmoke '(?i)offline')
            release_upgrade     = Any-Match $releaseYml '(?i)upgrade'
            release_rollback    = Any-Match $releaseYml '(?i)rollback|downgrade'
            release_offline     = Any-Match $releaseYml '(?i)offline'
            release_fedora      = Any-Match $releaseYml '(?i)fedora|rhel|\bdnf\b'
            release_clean_vm    = Any-Match $releaseYml '(?i)hyper-v|virtualbox|vmrun|VBoxManage|clean[-_ ]?vm'
            release_arm64       = Any-Match $releaseYml '(?i)arm64'
            ci_upgrade          = Any-Match $ciYml '(?i)upgrade'
            ci_rollback         = Any-Match $ciYml '(?i)rollback|downgrade'
            ci_offline          = Any-Match $ciYml '(?i)offline'
            ci_fedora           = Any-Match $ciYml '(?i)fedora|rhel|\bdnf\b'
            ci_clean_vm         = Any-Match $ciYml '(?i)hyper-v|virtualbox|vmrun|VBoxManage|clean[-_ ]?vm'
            ci_windows_arm64    = Any-Match $ciYml '(?i)windows[^\r\n]{0,40}arm64|arm64[^\r\n]{0,40}windows'
            playbook_fault_section = Any-Match $playbook 'P0 损失 / 故障注入'
        }
    }

    # coverage helpers (no execution)
    $cAudit = if ($coverageSources.install_verify_artifacts_script) { 'READONLY_AUDIT_AVAILABLE (scripts/install-verify-artifacts.ps1; 未在本用例执行)' } else { 'NONE' }
    $cPlaybook = 'MANUAL_PLAYBOOK_ONLY (docs/l9.5/verify-clean-vm-playbook-2026-12-22.md; 未执行)'
    $cUpgrade = 'PARTIAL_D61_SMOKE_ONLY (install-smoke -Force/--force; 非 Inno/非 Fedora/非 clean VM)'
    $cTest = 'PARTIAL_TEST_SUITE (conformance/miscompile 等；非安装级故障注入)'
    $cNone = 'NONE (脚本/自动覆盖缺失；需 F-02/E-13)'

    $cases = @()
    function Add-Case([string]$id, [string]$group, [string]$title, [string]$injection, [string]$expected, [string]$evidenceToCapture, [bool]$destructive, [string]$coverage, [string]$mapped, [string]$env, [string]$owner, [string]$currentNote) {
        $script:cases += [ordered]@{
            id                = $id
            group             = $group
            title             = $title
            injection         = $injection
            expected          = $expected
            evidence_to_capture = $evidenceToCapture
            destructive       = $destructive
            coverage          = $coverage
            mapped_requirements = $mapped
            environment       = $env
            owner             = $owner
            execution_status  = 'NOT_EXECUTED'
            current_note      = $currentNote
        }
    }

    # ---- A. 制品完整性/供应链（只读审计 + 发布前检查；不破坏） ----
    Add-Case 'FI-A01' 'A. 制品完整性/供应链' '制品字节被篡改（zip/deb/rpm 改 1 字节）' '复制候选资产并改 1 字节（隔离目录）' 'SHA256SUMS 校验失败；安装/解包前拒绝；不得静默安装' '篡改前后 sha256、校验输出、是否拒绝' $false $cAudit 'GL-10 S-4；§18.8 #14；REL-02' '隔离目录（E-13）；非破坏' '修复/发布线（F-02/F-05）；本线可复核' 'install-verify-artifacts 可检测 sums mismatch；未在故障用例中执行'
    Add-Case 'FI-A02' 'A. 制品完整性/供应链' '制品截断/损坏（zip/deb/rpm 半包）' '截断资产/破坏压缩结构' '解包/安装失败并有明确错误；SHA 校验失败；不留下半装状态' '错误输出、退出码、残留检查' $false $cAudit 'GL-10 S-4/S-5；§18.8' '隔离目录（E-13）' '修复/发布线（F-02）' '无专门用例；审计可发现 hash 不符'
    Add-Case 'FI-A03' 'A. 制品完整性/供应链' 'SHA256SUMS 本身错误/与资产不符' '改 sums 行或换旧 sums' '校验失败；install-verify-artifacts -Strict 非 0；拒绝进入安装' 'sums 行、实际 hash、工具输出' $false $cAudit 'GL-10 S-4；REL-02' '隔离目录' '修复/发布线；本线可复核' '首期已实测本地 dist/out 与 sums 不一致（DEFECT）→ 检测有效'
    Add-Case 'FI-A04' 'A. 制品完整性/供应链' '旧 commit 资产冒充候选（manifest.commit 不符）' '用旧 zip/安装器冒充候选 C；或 manifest commit 与 C 不符' 'commit-mismatch 报错；不得作为 clean-VM/发布证据' 'manifest commit、候选 C、审计输出' $false $cAudit 'GL-10 S-4；GL-11D-06；REL-06' '隔离目录' '发布线/Lead' '首期实测旧 zip commit=47dc7a0/9ccf705 → 审计报 commit-mismatch；当前资产未重建（F-03）'
    Add-Case 'FI-A05' 'A. 制品完整性/供应链' 'SBOM/许可元数据与 LICENSE 不一致（如 MIT vs MITNC）' '检查包内 sbom.spdx.json/LICENSE/rpm License 字段' '审计报 sbom-license-mismatch / license-mismatch；发布前必须修复（F-01）' 'SBOM/许可字段、仓库 LICENSE、审计输出' $false $cAudit 'GL-10 S-4；COMMON-01；D92' '仓库/产物（只读）' '修复/发布线（F-01）；本线复核' '当前**已知 DEFECT**（SBOM/make-rpm/旧 stage 仍 MIT）；审计已能检出（自检证据）'
    Add-Case 'FI-A06' 'A. 制品完整性/供应链' '禁用内容入包（.git/编辑器/UI库/Pure/系统源码）' '审计包条目/目录' 'forbidden entries=0；不得含编辑器/UI/Pure/.git' '条目清单、命中检查' $false $cAudit '§18.8 #13；COMMON-01' '只读' '发布线；本线复核' '首期旧 full/portable zip 禁用内容=0；候选资产需重审计'
    Add-Case 'FI-A07' 'A. 制品完整性/供应链' '用未审计/旧资产做 clean-VM 验收' '跳过资产审计直接装旧 dist/out' '流程拒绝：先 install-verify-artifacts -Strict 通过再进 VM；记录 commit/run/digest' '检查流程记录/审计 JSON' $false $cPlaybook 'GL-10 S-4；§18.8；GL-11D-06' '流程；clean VM（E-01..E-03）' '修复/发布线 + Lead' 'playbook §0 已规定；尚未在真实 clean VM 执行'

    # ---- B. 安装/卸载/升级/降级/回滚 ----
    Add-Case 'FI-B01' 'B. 安装/卸载/升级/降级/回滚' '干净 Windows VM 双击 Inno 安装（免管理员/免 UAC）' '干净 VM 双击 ManLang-Setup-*.exe（或静默）' '无 UAC 提权；装到 %LOCALAPPDATA%\\Programs\\Man；full 载荷；`--version` 含 commit+LLVM 23.1.7；doctor 0/0；hello' '安装日志、路径/文件数、doctor/hello 输出、卸载项' $true $cPlaybook '§18.8 #1/#2/#16；GL-10 S-4' 'clean Windows VM（E-01）' '修复/发布线（F-04）' '未执行；inno.iss PrivilegesRequired=lowest（能力在）；inno-smoke 是 runner 非 clean VM'
    Add-Case 'FI-B02' 'B. 安装/卸载/升级/降级/回滚' 'Inno 升级（旧候选→新候选）' '先装旧 build 再运行新安装器' '版本/commit 更新；旧载荷清理；doctor/hello 正常；卸载零残留' '旧/新 commit、保留文件、卸载残留' $true $cUpgrade '§18.8 #3/#16；GL-10 S-4' 'clean Windows VM（E-01）；旧/新资产' '修复/发布线（F-02）' 'Inno 无 upgrade smoke（inno-smoke 无 upgrade）；D61 install-smoke 仅覆盖 -Force 升级'
    Add-Case 'FI-B03' 'B. 安装/卸载/升级/降级/回滚' 'Inno 降级/回滚（新候选→旧候选）' '新 build 已装后运行旧安装器覆盖（或卸载后装旧版）' '版本回到旧 commit；doctor/hello 正常；用户数据保留；可再升回' '旧/新 commit、数据、卸载残留' $true $cNone '§18.8 #3；GL-10 S-4/S-5' 'clean Windows VM（E-01）' '修复/发布线（F-02）' '无任何 rollback/downgrade 脚本；playbook W5 仅手工步骤'
    Add-Case 'FI-B04' 'B. 安装/卸载/升级/降级/回滚' '安装/升级中断（强杀/断电/VM 快照恢复）' '安装中强杀进程或恢复快照模拟断电' '重装/卸载可恢复；不出现无法启动/混合版本/数据损坏；明确失败提示' '中断点、恢复步骤、版本/文件/数据核验' $true $cNone 'GL-10 S-5；§18.8 #3' '隔离 VM 快照（E-13）' '修复/发布线（F-02）' '无中断/断电用例；playbook §6 仅场景草案'
    Add-Case 'FI-B05' 'B. 安装/卸载/升级/降级/回滚' '卸载零残留 / PATH 恢复 / 可重装' '安装后卸载；核对目录/PATH/开始菜单/卸载项；重装' '安装根/开始菜单/卸载项/PATH 恢复；`lanc` 不可用；重装 doctor 绿' '前后 PATH/注册表快照、残留检查、重装输出' $true 'PARTIAL_SCRIPT (inno-smoke / D61 install-smoke 已有 install/uninstall/零残留断言；clean VM 未验)' '§18.8 #3/#16；GL-10 S-4' 'clean Windows VM（E-01）' '修复/发布线（F-04）' 'runner 上 inno-smoke -Full 通过（历史证据）；干净 VM 未验'
    Add-Case 'FI-B06' 'B. 安装/卸载/升级/降级/回滚' 'Linux deb/rpm/tar 安装/卸载/升级/回滚' 'clean Linux VM / Fedora 上 dpkg/dnf/install.sh；升级/降级' '干净 env doctor 0/0、hello；卸载零残留；升级/降级/回滚正常' 'os-release、安装/卸载日志、残留检查' $true 'PARTIAL_SCRIPT (release.yml runner deb/rpm + Alpine D61/linux-install-smoke；clean VM/Fedora/回滚未验)' '§18.8 #5/#6/#8；GL-10 S-4' 'clean Linux VM（E-03）/ Fedora（E-02）' '修复/发布线（F-02/F-04）' 'runner/Ubuntu/Alpine 已验部分；独立 VM/Fedora/回滚未验'
    Add-Case 'FI-B07' 'B. 安装/卸载/升级/降级/回滚' 'Fedora/RHEL 真实 dnf 安装/升级/卸载/SELinux' 'Fedora/RHEL 实机 `dnf install ./rpm`、升级、`dnf remove`' '真实依赖解析/SELinux 下安装成功；doctor/hello；卸载零残留' 'dnf 日志、SELinux 告警、残留检查' $true $cNone '§18.8 #6；GL-11D-08' 'Fedora/RHEL VM（E-02）' '修复/发布线（F-04）' '仅 ubuntu runner `rpm --root --nodeps --noscripts`（不等价）'
    Add-Case 'FI-B08' 'B. 安装/卸载/升级/降级/回滚' '权限/只读目录/磁盘不足/安装失败' '非管理员/只读目标目录/小磁盘/被占用文件' '明确失败原因；不留半装/损坏；可重试/回滚；不静默失败' '错误输出、退出码、残留状态' $true $cNone 'GL-10 S-5；§18.8 #1' '隔离 VM（E-13）' '修复/发布线（F-02）' '无权限/磁盘不足/失败用例；inno 为 per-user 安装（低权限路径）但未故障注入'
    Add-Case 'FI-B09' 'B. 安装/卸载/升级/降级/回滚' '卸载器缺失/损坏/重复卸载' '删除/破坏 unins000.exe；连续卸载两次' '卸载器缺失有替代清理说明/工具；重复卸载 no-op（不报错/不误删）；残留可清' '卸载输出、残留检查、用户数据' $true 'PARTIAL_SCRIPT (D61 linux-install-smoke 二次卸载 no-op；Inno/D61 Win 未覆盖损坏卸载器)' 'GL-10 S-4/S-5；§18.8 #3' '隔离 VM（E-13）' '修复/发布线（F-02）' 'D61 二次卸载 no-op 有断言（Alpine）；损坏卸载器无'
    Add-Case 'FI-B10' 'B. 安装/卸载/升级/降级/回滚' '升级/回滚/卸载不损坏用户工程与数据' '在用户目录放工程/文件后升级/回滚/卸载' '用户工程/文件保留；仅删除安装清单内文件；install-manifest 可审计' '操作前后目录/hash 对比' $true $cPlaybook 'GL-10 S-5；§18.8 #3；D61' 'clean VM（E-01..E-03）' '修复/发布线（F-04）' 'D61 install-smoke 有 private.txt 保留断言（Alpine）；clean VM/升级回滚未验'

    # ---- C. 离线 / 网络 / 自更新 ----
    Add-Case 'FI-C01' 'C. 离线/网络/自更新' '离线安装与离线运行（断网）' '断网/隔离后安装+`--version/doctor/new/check/build/run`' '离线全部可用；无隐藏外连；`target add --file` 可用；不强制联网' '隔离方式、命令结果、抓包/日志' $true $cPlaybook '§18.8 #11；GL-10 S-4' '离线 VM/隔离网络（E-06）' '修复/发布线（F-02/F-04）' '未执行；playbook §5 有步骤；CI/release 无 offline 步骤'
    Add-Case 'FI-C02' 'C. 离线/网络/自更新' '运行中断网/无网启动（doctor/hello/LSP）' '启动/编译/调试时断网' '不因无网失败；无自动更新/遥测等待；错误可行动' '命令输出/超时/网络请求记录' $true $cPlaybook 'GL-10 S-4；§18.8 #11' '离线 VM（E-06）' '修复/发布线（F-04）' '未执行；grep 未见 telemetry/auto-update 代码（非运行态证明）'
    Add-Case 'FI-C03' 'C. 离线/网络/自更新' '无强制自动更新/遥测（运行态观察）' '抓包/隔离环境运行安装器与 lanc；观察外连/更新提示' '无强制自动更新/遥测/账号；更新为显式动作（若存在）' '网络日志、提示/配置检查' $true $cNone 'GL-10 S-4；COMMON-01-2' '离线 VM（E-06）；抓包' '修复/发布线（F-02）' 'grep 未见 telemetry/auto-update 代码命中；无运行态观察证据'
    Add-Case 'FI-C04' 'C. 离线/网络/自更新' '缺私有 LLVM/CRT（slim/截断包）或依赖缺失' 'slim zip/删掉 lib\\man\\llvm；在无系统 LLVM 环境运行' '明确可行动错误（doctor D4/D5/D6 + E-DOCTOR-*）；不静默错值；`--check` 仍可用' 'doctor/构建输出/错误码' $false 'PARTIAL (历史 slim 包证据：doctor 3 errors + 可行动建议；新候选未复验)' '§18.8 #12；D53' 'clean VM / 无 LLVM 环境' '修复/发布线（F-04）' '历史 slim 证据在 acceptance-18.8；full 缺 LLVM 场景未在 clean VM 复验'

    # ---- D. 回滚/恢复/数据 ----
    Add-Case 'FI-D01' 'D. 回滚/恢复/数据' '回滚失败（旧资产缺失/损坏/不兼容）' '新 build 已装，回滚所需旧资产缺失/损坏，尝试回滚' '明确失败；保持可启动；不静默留下混合版本；给出恢复路径' '回滚输出、版本/文件核验、可启动性' $true $cNone 'GL-10 S-5（无法回滚=P0）；S-4' '隔离 VM（E-13）' '修复/发布线（F-02）' '无回滚脚本/无失败演练'
    Add-Case 'FI-D02' 'D. 回滚/恢复/数据' '回滚后用户数据/工程完整' '带用户工程与配置执行升级→回滚→卸载' '数据/工程逐字节保留；配置可迁移/恢复' '前后 hash/目录对比' $true $cNone 'GL-10 S-5；§18.8 #3' '隔离 VM（E-13）' '修复/发布线（F-02）' '无回滚数据保持用例'
    Add-Case 'FI-D03' 'D. 回滚/恢复/数据' 'install-manifest 损坏/与文件不一致' '破坏 install-manifest.json 或删除其中记录的文件' '卸载仍能安全处理（不误删用户文件；明确告警/恢复）' 'manifest 内容、卸载输出、残留' $true $cNone 'D61；GL-10 S-5' '隔离 VM（E-13）' '修复/发布线（F-02）' 'D61 正常 manifest 校验有；损坏/不一致未测'
    Add-Case 'FI-D04' 'D. 回滚/恢复/数据' 'PATH/环境变量/开始菜单残留（升级/回滚后）' '升级/回滚/卸载后核对注册表/开始菜单/开始菜单快捷方式与环境' '无重复 PATH 条目；快捷方式/卸载项一致；恢复安装前状态' '前后快照对比' $true 'PARTIAL_SCRIPT (D61 install-snapshot/inno-smoke 正常路径；升级/回滚后未测)' '§18.8 #3；GL-10 S-4' 'clean VM（E-01）' '修复/发布线（F-02/F-04）' '正常安装/卸载有快照断言；升级/回滚后未验'

    # ---- E. 运行时 P0 损失 / 语义 ----
    Add-Case 'FI-E01' 'E. 运行时 P0 损失/语义' '静默错值回归（-O 级 / Man↔C 差分 / 错编译）' '在候选 commit 跑 conformance/差分/探针；抽样对比 O 级与 Man↔C' '所有 O 级语义一致；Man↔C 逐位一致；无静默错值；失败即阻断' 'conformance-report/差分结果/失败样本' $false $cTest 'GL-10 S-3；GAP-25；GL-09 G9-h' '候选 commit（证据重生成窗口）' '主线（M-01）；本线审计' 'conformance 等证据存在但生成于旧 commit（4dd21e9）；候选重生成未做'
    Add-Case 'FI-E02' 'E. 运行时 P0 损失/语义' '数据损坏/内存安全回归（越界/溢出/未初始化/use-after-move/double-free）' '候选 commit 安全负例/回归/探针；fuzz H1/H2 样本' '安全负例编译拒绝或有定义失败；无静默 UB/错值；回归全绿' '负例结果、H1/H2 夜间日志、回归清单' $false 'PARTIAL_TEST_SUITE (负例/回归/H1/H2 已有；H2 仅单批 30 例；候选未重跑)' 'GL-10 S-3/S-5；GL-09 G9-a/h' '候选 commit + 夜间窗口' '主线（M-01/M-05）' '测试套件存在；候选 commit 未重跑；无安装级数据损坏注入'
    Add-Case 'FI-E03' 'E. 运行时 P0 损失/语义' '无法启动（full 包缺 DLL/CRT/LLVM/入口损坏）' '干净 PATH/clean VM 运行 full 包；破坏/缺失私有 LLVM/CRT' 'full 自包含可启动；缺件给可行动错误；不得静默错值/崩溃' 'clean VM 输出/依赖检查' $false 'PARTIAL (release.yml 干净 PATH sanity 有；clean VM/缺件破坏未测)' '§18.8 #2/#12；GL-10 S-5' 'clean Windows VM（E-01）' '修复/发布线（F-04）' 'runner 干净 PATH sanity 历史通过；clean VM 未验'
    Add-Case 'FI-E04' 'E. 运行时 P0 损失/语义' '回滚后无法启动（版本回退后环境/数据不兼容）' '升级产生新状态后回滚旧版启动' '旧版可启动；数据可用或明确迁移/拒绝；不损坏' '回滚后 --version/doctor/hello/工程加载' $true $cNone 'GL-10 S-5（无法回滚=P0）' '隔离 VM（E-13）' '修复/发布线（F-02）' '无回滚后启动用例'

    # ---- summaries ----
    $destructive = @($cases | Where-Object { $_.destructive })
    $readonly = @($cases | Where-Object { -not $_.destructive })
    $byGroup = [ordered]@{}
    foreach ($c in $cases) {
        $g = $c.group
        if (-not $byGroup.Contains($g)) { $byGroup[$g] = 0 }
        $byGroup[$g] = $byGroup[$g] + 1
    }
    $covCounts = [ordered]@{}
    foreach ($c in $cases) {
        $k = ($c.coverage -split ' ')[0]
        if (-not $covCounts.Contains($k)) { $covCounts[$k] = 0 }
        $covCounts[$k] = $covCounts[$k] + 1
    }
    $p0Loss = @(
        [ordered]@{ loss = '数据损坏'; definition = '数据损坏/丢失（安装、升级、回滚、卸载）'; cases = @('FI-B10', 'FI-D02', 'FI-E02'); coverage = '无安装级数据损坏注入；D61 有 private.txt 保留断言（Alpine）；clean VM/回滚未验' },
        [ordered]@{ loss = '静默错值'; definition = '编译器静默错值/语义不一致'; cases = @('FI-E01', 'FI-E02', 'FI-A04'); coverage = 'conformance/差分/探针存在但过期；候选重生成未做；安装级无静默错值注入' },
        [ordered]@{ loss = '无法启动'; definition = '安装/升级/回滚后无法启动'; cases = @('FI-E03', 'FI-B01', 'FI-B04', 'FI-D01', 'FI-E04'); coverage = 'runner 干净 PATH sanity 历史通过；clean VM/升级/回滚/中断未验' },
        [ordered]@{ loss = '无法回滚'; definition = '升级后无法回滚/回滚失败'; cases = @('FI-B03', 'FI-D01', 'FI-E04'); coverage = '无 rollback/downgrade 脚本与演练（NONE）' }
    )

    $doc = [ordered]@{
        schema          = 'man-fault-injection-catalog/v1'
        generated_at    = (Get-Date).ToString('yyyy-MM-ddTHH:mm:ssK')
        tool            = 'scripts/verify-fault-injection-cases.ps1'
        basis           = '只读：用例目录 + 现有脚本/CI/文档关键词扫描；不运行安装器/不篡改文件/不联网/不跑 cargo；全部用例 execution_status=NOT_EXECUTED'
        status          = 'DRAFT_CASES_NOT_EXECUTED'
        head            = $headFull
        head_short      = $headShort
        head_date       = $headDate
        window          = [ordered]@{ lock_present = $lockPresent; gate_running = $gateRunning; dirty_count = $dirtyFiles.Count; dirty_files = $dirtyFiles; note = '生成时窗口；本脚本只读，不抢锁/不运行破坏性操作' }
        coverage_sources = $coverageSources
        summary         = [ordered]@{ total = $cases.Count; destructive = $destructive.Count; read_only = $readonly.Count; by_group = $byGroup; coverage_buckets = $covCounts; executed = 0; not_executed = $cases.Count }
        p0_loss_map     = $p0Loss
        cases           = $cases
        execution_plan  = @(
            [ordered]@{ step = 1; action = '定稿用例/预期（Lead/修复/发布线评审本草案；P0 判定口径采用 GL-10 S-5：数据损坏/静默错值/无法启动/无法回滚=阻断且不得 waiver）'; owner = 'Lead + 修复/发布线' },
            [ordered]@{ step = 2; action = '补脚本（F-02）：inno 升级/降级/回滚、D61 升级/降级/回滚、离线、损坏/截断/权限/磁盘不足/中断/卸载器损坏/数据保持；只读审计脚本复用 install-verify-artifacts.ps1'; owner = '修复/发布线' },
            [ordered]@{ step = 3; action = '准备隔离环境（E-13）：VM 快照/恢复、旧/新候选资产、离线网络、断电/强杀能力；不污染主开发机/仓库'; owner = 'Lead/用户 + 修复/发布线' },
            [ordered]@{ step = 4; action = '按 Lead 批准窗口执行破坏性用例（仅隔离 VM/快照）；每例记录环境/资产/命令/输出/结论；失败如实归档'; owner = '修复/发布线（本线可复核/审计）' },
            [ordered]@{ step = 5; action = '非破坏性只读用例（A 组）可先执行：install-verify-artifacts 对候选资产集 + 篡改副本；不需 VM'; owner = '本线/修复；候选资产就绪后' },
            [ordered]@{ step = 6; action = '回填 release-checklist（GL-10 S-4/S-5、§18.8）与 acceptance-18.8；未跑不写通过；P0 暴露即阻断发布'; owner = 'Lead + 修复/发布线' }
        )
        environment_needs = @(
            'E-13 故障注入/破坏性演练环境：隔离 VM（Win10/11、Fedora/RHEL、clean Linux）+ 快照/恢复 + 断电/强杀 + 旧/新候选资产 + 离线网络',
            'E-01 干净 Windows VM（Inno 双击/升级/回滚/卸载）；E-02 Fedora/RHEL VM；E-03 干净 Linux VM；E-06 离线隔离',
            '旧/新两个候选 build 的安装资产（升级/降级/回滚所需）；F-03 候选 commit 资产重建 + F-05 provenance',
            'Lead 批准的破坏性执行窗口（非主线门；锁规则；不与全量门并发）'
        )
        requests = [ordered]@{
            f = @('F-02 升级/降级/回滚/离线/故障注入 smoke 脚本', 'F-01 SBOM/许可元数据', 'F-03 候选资产重建', 'F-04 clean VM/Fedora 实跑回填', 'F-05 release provenance', 'F-06 候选资产审计步骤')
            m = @('M-01 候选 commit 证据重生成（FI-E01/E02 依赖）')
            l = @('L-10 批准破坏性故障注入执行窗口/隔离环境与 P0 判定口径')
            e = @('E-13 故障注入/破坏性演练环境', 'E-01/E-02/E-03/E-06 干净环境与离线')
        }
        related = [ordered]@{ doc = 'docs/l9.5/release-fault-injection-2026-12-22.md'; checklist = 'docs/l9.5/release-checklist-2026-12-22.md'; playbook = 'docs/l9.5/verify-clean-vm-playbook-2026-12-22.md'; requests = 'docs/l9.5/parallel-verify-requests-p2-2026-12-22.md' }
    }

    if (-not $NoWrite) {
        $outPath = if ([System.IO.Path]::IsPathRooted($Json)) { $Json } else { Join-Path $root $Json }
        New-Item -ItemType Directory -Force -Path (Split-Path -Parent $outPath) | Out-Null
        [IO.File]::WriteAllText($outPath, ($doc | ConvertTo-Json -Depth 12), (New-Object System.Text.UTF8Encoding($false)))
        Write-Host "json: $outPath"
    }

    Write-Host ("FAULT INJECTION CATALOG (read-only; NOT executed; no destructive commands) head={0} dirty={1}" -f $headShort, $dirtyFiles.Count)
    Write-Host ("cases={0} destructive={1} read_only={2} executed=0" -f $cases.Count, $destructive.Count, $readonly.Count)
    Write-Host ("coverage buckets: {0}" -f (($covCounts.Keys | ForEach-Object { "$_=$($covCounts[$_])" }) -join ' '))
    Write-Host ("groups: {0}" -f (($byGroup.Keys | ForEach-Object { "$_=$($byGroup[$_])" }) -join ' | '))
    exit 0
} finally {
    Pop-Location
}
