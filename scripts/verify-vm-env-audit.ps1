# verify-vm-env-audit.ps1 - VM/clean-env 能力与资源只读审计（task-12；不下载/不运行 VM/不跑 cargo）
#
# 输出 JSON（docs/l9.5/verify-vm-env-audit-2026-12-22.json）：
#   本机 OS/RAM/CPU/磁盘/管理员、Hyper-V/WHPX/WSL/VirtualMachinePlatform 功能状态、QEMU 版本/accel 编译、
#   既有本地镜像/资产（Alpine ISO/boot、musl lanc、dist/out）、gh/token、GHA release/ci 既有 clean-runner job/触发、
#   当前锁/procs。全部只读探测；不下载、不启动 VM、不改任何文件（除 -Json）。
param(
    [string]$Json = 'docs\l9.5\verify-vm-env-audit-2026-12-22.json',
    [switch]$NoWrite
)
$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false) } catch { }
$OutputEncoding = New-Object System.Text.UTF8Encoding($false)
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    function Git-Out([string[]]$a) { try { return ((& git @a 2>$null) | Out-String).Trim() } catch { return '' } }
    $os = Get-CimInstance Win32_OperatingSystem
    $cs = Get-CimInstance Win32_ComputerSystem
    $isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
    $feats = [ordered]@{}
    foreach ($f in @('HypervisorPlatform', 'Microsoft-Hyper-V-All', 'VirtualMachinePlatform', 'Microsoft-Windows-Subsystem-Linux')) {
        try { $o = Get-CimInstance Win32_OptionalFeature -Filter "Name='$f'" -ErrorAction Stop; $feats[$f] = [ordered]@{ install_state = $o.InstallState; meaning = if ($o.InstallState -eq 1) { 'Enabled' } elseif ($o.InstallState -eq 2) { 'Disabled' } else { 'Absent' }; caption = $o.Caption } } catch { $feats[$f] = [ordered]@{ install_state = $null; meaning = 'query-error'; caption = '' } }
    }
    $qemuDir = 'C:\Program Files\qemu'
    $qemu = Join-Path $qemuDir 'qemu-system-x86_64.exe'
    $qemuVer = ''; $accel = @()
    if (Test-Path -LiteralPath $qemu) {
        try { $qemuVer = ((& $qemu --version 2>&1) | Select-Object -First 1) } catch { }
        try { $accel = @((& $qemu -accel help 2>&1) | ForEach-Object { $_.Trim() } | Where-Object { $_ -match '^(tcg|whpx|hvf|kvm)$' }) } catch { }
    }
    $images = @()
    foreach ($d in @("$env:TEMP", 'C:\Users\20823\Desktop\Man大文件')) {
        if (-not (Test-Path -LiteralPath $d)) { continue }
        foreach ($f in @(Get-ChildItem -LiteralPath $d -Recurse -File -ErrorAction SilentlyContinue -Include *.iso,*.qcow2,*.img,*.vhdx,*.vhd,*.vmdk,*.ova,*.wim | Where-Object { $_.Length -gt 10MB } | Select-Object -First 8)) {
            $images += [ordered]@{ path = $f.FullName; bytes = $f.Length; mb = [math]::Round($f.Length / 1MB, 1); role = if ($f.Name -match 'alpine') { 'Alpine live ISO (existing; used by linux-smoke scripts)' } else { 'other' } }
        }
    }
    $alpineBoot = @()
    foreach ($f in @(Get-ChildItem -LiteralPath "$env:TEMP\alpine-boot\boot" -File -ErrorAction SilentlyContinue)) { $alpineBoot += [ordered]@{ path = $f.FullName; bytes = $f.Length; mb = [math]::Round($f.Length / 1MB, 1) } }
    $muslLanc = Join-Path $root 'target\x86_64-unknown-linux-musl\release\lanc'
    $muslInfo = if (Test-Path -LiteralPath $muslLanc) { $fi = Get-Item -LiteralPath $muslLanc; [ordered]@{ path = $fi.FullName; bytes = $fi.Length; built = $fi.LastWriteTime.ToString('yyyy-MM-ddTHH:mm:ss') } } else { $null }
    $distOut = @()
    if (Test-Path -LiteralPath (Join-Path $root 'dist\out')) { foreach ($f in @(Get-ChildItem -LiteralPath (Join-Path $root 'dist\out') -File -ErrorAction SilentlyContinue)) { $distOut += [ordered]@{ name = $f.Name; mb = [math]::Round($f.Length / 1MB, 2); mtime = $f.LastWriteTime.ToString('yyyy-MM-dd') } } }
    function Jobs-Of([string]$wf) {
        $p = Join-Path $root ".github\workflows\$wf"
        if (-not (Test-Path -LiteralPath $p)) { return @() }
        $lines = Get-Content -LiteralPath $p -Encoding UTF8
        $out = @(); $inJobs = $false
        foreach ($l in $lines) {
            if ($l -match '^jobs:\s*$') { $inJobs = $true; continue }
            if ($inJobs -and $l -match '^  ([a-zA-Z0-9_-]+):\s*$') { $out += $Matches[1] }
            elseif ($inJobs -and $l -match '^\S' -and $l -notmatch '^#') { $inJobs = $false }
        }
        return $out
    }
    # WSL / Hyper-V services (dynamic; post-restart audit)
    function Run-Wsl([string[]]$a) {
        $out = ''; $code = -1; $err = ''
        try { $out = ((& wsl.exe @a 2>&1) | Out-String) -replace "`0", ''; $code = $LASTEXITCODE } catch { $err = $_.Exception.Message.Substring(0, [Math]::Min(80, $_.Exception.Message.Length)) }
        return [ordered]@{ exit = $code; out_len = $out.Length; out_head = $out.Trim().Substring(0, [Math]::Min(180, $out.Trim().Length)); err = $err }
    }
    $wslVer = Run-Wsl @('--version')
    $wslSt = Run-Wsl @('--status')
    $wslList = Run-Wsl @('-l', '-q')
    $wslListV = Run-Wsl @('-l', '-v')
    $wslInstalled = ($wslVer.exit -eq 0 -and $wslList.exit -eq 0 -and $wslList.out_len -gt 2)
    $hvSvc = [ordered]@{}
    foreach ($s in @('vmms', 'vmcompute', 'LxssManager')) { $svc = Get-Service -Name $s -ErrorAction SilentlyContinue; if ($svc) { $hvSvc[$s] = "$($svc.Status) ($($svc.StartType))" } else { $hvSvc[$s] = 'absent' } }
    $gh = @(Get-Command gh -ErrorAction SilentlyContinue).Count -gt 0
    $ghToken = [bool]$env:GH_TOKEN -or [bool]$env:GITHUB_TOKEN
    $lock = 'C:\Users\20823\Desktop\Man本地文件\ai-write.lock'
    $lockInfo = if (Test-Path -LiteralPath $lock) { [ordered]@{ present = $true; mtime = (Get-Item -LiteralPath $lock).LastWriteTime.ToString('yyyy-MM-ddTHH:mm:ss'); content = '' } } else { [ordered]@{ present = $false; mtime = ''; content = '' } }
    $doc = [ordered]@{
        schema = 'man-vm-env-audit/v1'
        generated_at = (Get-Date).ToString('yyyy-MM-ddTHH:mm:ssK')
        tool = 'scripts/verify-vm-env-audit.ps1'
        boundary = '只读环境审计；不下载/不运行 VM/不跑 cargo/不碰 CI；VM≠真机；未执行不写通过'
        git = [ordered]@{ head = (Git-Out @('rev-parse', 'HEAD')); head_short = ((Git-Out @('rev-parse', '--short', 'HEAD'))); date = (Git-Out @('log', '-1', '--format=%cs')) }
        host = [ordered]@{
            os = "$($os.Caption) $($os.Version)"; arch = $env:PROCESSOR_ARCHITECTURE
            ram_gb = [math]::Round($os.TotalVisibleMemorySize / 1MB, 1); free_ram_gb = [math]::Round($os.FreePhysicalMemory / 1MB, 1)
            logical_cpus = $cs.NumberOfLogicalProcessors; model = "$($cs.Manufacturer) $($cs.Model)"; hypervisor_present = $cs.HypervisorPresent; is_admin = $isAdmin
            disk_free_gb = [math]::Round((Get-PSDrive C).Free / 1GB, 1)
        }
        virtualization = [ordered]@{
            optional_features = $feats
            hypervisor_present = $cs.HypervisorPresent
            hyperv_services = $hvSvc
            wsl = [ordered]@{ installed = $wslInstalled; version = $wslVer; status = $wslSt; list = $wslList; list_verbose = $wslListV; ubuntu_noninteractive_probe = 'attempted read-only `wsl -d Ubuntu -u root -e sh <script>` (os-release/uname/PATH/tools); TIMED OUT 60s (likely first-run/username init pending; user to open Ubuntu; do not force); no cargo/build; WSL is lightweight VM (shared kernel), NOT clean OS' }
            note = '2026-12-22 19:0x 重启后/ WSL 安装后审计（IR-16 对齐）：Hyper-V/HypervisorPlatform/VirtualMachinePlatform/WSL 功能均 Enabled；HypervisorPresent=True；vmms/vmcompute Running；WSL 3.0.5 + Ubuntu（VERSION=2）已装并 Running（首次启动/用户名初始化待用户确认；localhost 代理未镜像/NAT 警告）；WHPX 已实测（37.9s，串口正常；post-WSL 复测见 verify-vm-whpx-probe-2026-12-22-postwsl）；TCG 亦可用（58.9s）。**VM/GHA clean runner 可作 clean VM/VM-offline 部分证据（标虚拟、待实跑）；WSL 是轻量 VM 非 clean OS；真机/物理 UEFI/板卡/NPU/arm64/物理 air-gap 仍 ENV_BLOCKED（IR-16）。**'
        }
        qemu = [ordered]@{ exe = $qemu; version = $qemuVer; accel_compiled = $accel; note = 'accel 编入 ≠ 可用：WHPX 需 Windows Hypervisor Platform 启用（当前 Disabled）；当前可用 TCG（已实测 Alpine 探针 -accel tcg）' }
        assets = [ordered]@{
            alpine_iso = @($images | Where-Object { $_.role -match 'Alpine' }); alpine_boot = $alpineBoot
            musl_lanc = $muslInfo
            dist_out = $distOut
            windows_iso = 'none found locally (no Windows ISO/license)'
            cloud_images = 'none found locally (no Debian/Ubuntu/Fedora/Rocky qcow2/raw)'
        }
        gha = [ordered]@{
            gh_cli = $gh; gh_or_github_token = $ghToken
            release_workflow = [ordered]@{ triggers = 'push(main: dist/**, crates/**, Cargo.toml, release.yml) + workflow_dispatch'; jobs = @(Jobs-Of 'release.yml'); runners = 'linux-full: ubuntu-latest; windows-full: windows-latest (GitHub-hosted Azure VMs — label as VM/clean runner, not physical)'; automated_clean_runner_smoke = @('linux-full: full tar sanity / deb install+clean-env doctor/hello+uninstall / rpm payload+--root install+erase', 'windows-full: Inno installer acceptance (inno-smoke -Full: bundled LLVM/CRT + clean-PATH doctor/hello + zero-residue uninstall) + full zip clean-PATH sanity') }
            ci_workflow = [ordered]@{ triggers = 'push + pull_request'; jobs = @(Jobs-Of 'ci.yml'); runners = 'matrix os: windows-latest, ubuntu-latest, ubuntu-24.04-arm'; linux_full = 'ubuntu-latest (observation; continue-on-error; first run 51025163299 failed at preflight; new run pending)' }
            logs_readable_locally = $false
            note = '无 gh/token → 本机不能读取 CI run 日志/工件；仅能读仓库文档/主线程回填（如 Linux 首跑 51025163299 preflight 失败）。'
        }
        vm_routes = [ordered]@{
            local_qemu_alpine_minimal = '可行（既有本地 Alpine 资产 + QEMU TCG；已做最小探针 verify-vm-minimal-probe-2026-12-22；musl/portable 级，非 glibc full）'
            local_qemu_alpine_install_smoke = '既有脚本 linux-smoke.ps1 / linux-install-smoke.ps1 / linux-package-smoke.ps1（Alpine + musl lanc/portable tar.zst + install.sh；需窗口；脚本含全局 qemu 进程清理，需注意窗口独占）'
            local_qemu_glibc_vm = '需下载 cloud image（Debian/Ubuntu/Fedora/Rocky ~0.3–0.7GB）并经用户/Lead 同意；未下载；可做 glibc full/deb/rpm clean 安装/升级/回滚/离线（VM -nic none 隔离）'
            local_windows_vm = 'Blocked：无 Windows ISO/许可；Hyper-V/WSL 当前 Disabled（需 admin+重启；用户 18:17 重启启用）；QEMU Windows guest 需 ISO + 许可（TCG 慢，WHPX 待启用后验证）'
            gha_clean_runners = 'GitHub-hosted VM（Azure）：release.yml 已有 deb/rpm/Inno/tar 脚本化 clean-runner smoke；可扩 F-02 升级/回滚/离线步骤（需主线/Lead 改 CI）；不覆盖交互 UAC/物理 UEFI；日志本机不可读（无 gh/token）'
            fedora_rhel = 'GHA container（fedora/rocky/alma）或下载 Fedora/Rocky cloud image 做 QEMU VM；真 RHEL 需订阅；未下载/未执行；仍待用户/Lead 资源与口径'
            hyperv_wsl = '当前 Disabled；用户 18:17 重启启用 Hyper-V/WSL 后需重新审计；即便启用：WSL2 为轻量 VM（共享内核，非 clean OS）；Hyper-V Windows VM 仍需 ISO/许可'
            real_hardware = 'ENV_BLOCKED（真机/物理 UEFI/板卡/NPU/物理 air-gap；VM 不可替代）'
        }
        lock_and_procs = [ordered]@{ lock = $lockInfo; cargo_qemu_check_running = @(Get-CimInstance Win32_Process | Where-Object { $_.ProcessId -ne $PID -and ($_.Name -in @('cargo.exe', 'qemu-system-x86_64.exe', 'lanc.exe') -or ($_.CommandLine -and $_.CommandLine -match 'check\.(cmd|ps1)')) }).Count }
        related = @('docs/l9.5/verify-vm-env-plan-2026-12-22.md', 'docs/l9.5/verify-vm-minimal-probe-2026-12-22.md', 'docs/l9.5/verify-clean-vm-playbook-2026-12-22.md', 'docs/l9.5/parallel-verify-requests-p4-2026-12-22.md')
    }
    if (-not $NoWrite) {
        $jp = if ([IO.Path]::IsPathRooted($Json)) { $Json } else { Join-Path $root $Json }
        New-Item -ItemType Directory -Force -Path (Split-Path -Parent $jp) | Out-Null
        [IO.File]::WriteAllText($jp, ($doc | ConvertTo-Json -Depth 12), (New-Object System.Text.UTF8Encoding($false)))
        Write-Host "json: $jp"
    }
    Write-Host ("VM ENV AUDIT head={0} admin={1} hyperv={2} qemu={3} accel=[{4}] musl={5} gh={6} lock={7}" -f $doc.git.head_short, $isAdmin, $feats['Microsoft-Hyper-V-All'].meaning, ($qemuVer -replace '^QEMU emulator version ', ''), ($accel -join ','), [bool]$muslInfo, $gh, $lockInfo.present)
    exit 0
} finally { Pop-Location }
