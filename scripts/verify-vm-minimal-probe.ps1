# verify-vm-minimal-probe.ps1 - 本地 QEMU/Alpine 最小 VM 探针（read-only; 无下载; 无 cargo/构建; `-nic none`; TCG）
#
# 用途（verify-release task-12；Lead 2026-12-22 批准窗口）：
#   用**既有本地** Alpine 资产（%TEMP%\alpine-virt.iso + alpine-boot\boot\{vmlinuz-virt,initramfs-virt}）
#   启动一个 QEMU x86_64 VM（TCG，`-nic none` 无网络），经串口登录只读采集：
#     /etc/os-release、uname -a/-m、/proc/1/comm、id、PATH、常用工具是否存在（rustc/cargo/clang/gcc/git/...）、
#     /、/proc/cmdline、/sys/class/net（应仅 lo）。
#   证明：本机可跑 QEMU Linux VM 探针；干净启动的 Alpine 访客里**没有** Rust/clang/git 等宿主工具链。
#
# 明确口径（证据必须带）：
#   - **QEMU VM（Alpine live, TCG, no NIC）**；**≠** clean Windows VM / Fedora / RHEL / 干净 Linux **full 安装** /
#     真机 / 物理 UEFI / 板卡 / NPU / Linux full cargo 测试；**不是**离线安装验收（仅 VM `-nic none` 隔离探针）。
#   - 不下载任何镜像；不跑 cargo/check/构建/全量门；不碰 CI/核心；只清**本脚本启动的 QEMU PID**（不全局杀 qemu）。
#   - 需先持有 `ai-write.lock`（内容含 `parallel AI-2`）且无 cargo/check/其他 QEMU；否则拒绝运行。
#
# 用法（窗口内；约 1–3 分钟）：
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-vm-minimal-probe.ps1
#   -Json <path> -Log <path>（默认 docs/l9.5/verify-vm-minimal-probe-2026-12-22.json + %TEMP%\verify-vm-minimal-probe-2026-12-22.log）
param(
    [string]$Iso = "$env:TEMP\alpine-virt.iso",
    [string]$Boot = "$env:TEMP\alpine-boot\boot",
    [ValidateSet('tcg', 'whpx')][string]$Accel = 'tcg',
    [int]$SerialPort = 4639,
    [int]$BootTimeoutSec = 180,
    [string]$LockFile = 'C:\Users\20823\Desktop\Man本地文件\ai-write.lock',
    [string]$Log = "$env:TEMP\verify-vm-minimal-probe-2026-12-22.log",
    [string]$Json = 'docs\l9.5\verify-vm-minimal-probe-2026-12-22.json',
    [switch]$NoWrite
)

$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false) } catch { }
$OutputEncoding = New-Object System.Text.UTF8Encoding($false)
$root = Split-Path -Parent $PSScriptRoot
$qemu = 'C:\Program Files\qemu\qemu-system-x86_64.exe'
$qemuProc = $null
$tcp = $null
$stream = $null
$startedAt = Get-Date
$err = ''
$ownPid = $null
$ok = $false
$parsed = [ordered]@{}
$transcript = New-Object System.Text.StringBuilder

function Fail([string]$msg) { throw $msg }

# ---------- preconditions (no other cargo/check/qemu; lock ours) ----------
if (-not (Test-Path -LiteralPath $Iso)) { Fail "missing ISO: $Iso" }
foreach ($f in @("$Boot\vmlinuz-virt", "$Boot\initramfs-virt")) { if (-not (Test-Path -LiteralPath $f)) { Fail "missing boot file: $f" } }
if (-not (Test-Path -LiteralPath $qemu)) { Fail "missing qemu: $qemu" }
$otherQemu = @(Get-Process -Name 'qemu-system-x86_64' -ErrorAction SilentlyContinue)
if ($otherQemu.Count -gt 0) { Fail ("other QEMU running (will not kill them): " + (($otherQemu | ForEach-Object { $_.Id }) -join ',')) }
$cargo = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -eq 'cargo.exe' -or ($_.CommandLine -and $_.CommandLine -match 'check\.(cmd|ps1)') } | Where-Object { $_.ProcessId -ne $PID })
if ($cargo.Count -gt 0) { Fail ("cargo/check running (gate in progress; refuse): " + (($cargo | ForEach-Object { $_.Name + '#' + $_.ProcessId }) -join ',')) }
$lockOk = $false
if (Test-Path -LiteralPath $LockFile) {
    try { $lc = Get-Content -LiteralPath $LockFile -Raw -ErrorAction Stop } catch { $lc = '' }
    if ($lc -match 'parallel AI-2') { $lockOk = $true }
}
if (-not $lockOk) { Fail "ai-write.lock not held by 'parallel AI-2' (acquire lock first; required by lead window)" }

$build = 0
$runId = ''
try {
    $qver = (& $qemu --version 2>&1 | Select-Object -First 1)
    $assets = @()
    foreach ($f in @($Iso, "$Boot\vmlinuz-virt", "$Boot\initramfs-virt")) {
        $fi = Get-Item -LiteralPath $f
        $h = (Get-FileHash -LiteralPath $f -Algorithm SHA256).Hash.ToLower()
        $assets += [ordered]@{ path = $fi.FullName; bytes = $fi.Length; sha256 = $h }
    }
    $argsArr = @(
        '-accel', $Accel, '-m', '1024', '-smp', '1',
        '-kernel', "$Boot\vmlinuz-virt", '-initrd', "$Boot\initramfs-virt",
        '-append', 'console=ttyS0', '-cdrom', $Iso,
        '-display', 'none', '-nic', 'none',
        '-serial', "tcp:127.0.0.1:$SerialPort,server=on,wait=off",
        '-monitor', 'none', '-no-reboot'
    )
    $qerrPath = "$env:TEMP\verify-vm-minimal-probe-$Accel-qemu.err"
    $qemuProc = Start-Process -FilePath $qemu -ArgumentList $argsArr -WindowStyle Hidden -PassThru -RedirectStandardError $qerrPath
    $ownPid = $qemuProc.Id
    Start-Sleep -Seconds 3

    $tcp = New-Object System.Net.Sockets.TcpClient
    $connected = $false
    $earlyExit = $false
    for ($i = 0; $i -lt 40; $i++) {
        if ($qemuProc.HasExited) { $earlyExit = $true; break }
        try { $tcp.Connect('127.0.0.1', $SerialPort); $connected = $true; break } catch { Start-Sleep -Milliseconds 500 }
    }
    if (-not $connected) {
        $qerr = ''
        try { $qerr = ((Get-Content -LiteralPath $qerrPath -Raw -ErrorAction SilentlyContinue) -replace '\s+', ' ').Trim() } catch { }
        $ec = if ($qemuProc.HasExited) { "$($qemuProc.ExitCode)" } else { 'running' }
        Fail ("serial tcp connect failed (accel=$Accel; qemuExited=$earlyExit; exitCode=$ec; qemuStderr=$qerr)")
    }
    $stream = $tcp.GetStream()
    $buf = New-Object byte[] 8192

    function Send-Line([string]$line) {
        $b = [Text.Encoding]::ASCII.GetBytes("$line`r")
        $stream.Write($b, 0, $b.Length); $stream.Flush()
    }
    function Wait-Line([string]$pattern, [int]$sec) {
        $sb = New-Object System.Text.StringBuilder
        $deadline = [DateTime]::UtcNow.AddSeconds($sec)
        while ([DateTime]::UtcNow -lt $deadline) {
            if ($stream.DataAvailable) {
                $n = $stream.Read($buf, 0, $buf.Length)
                if ($n -gt 0) { [void]$sb.Append([Text.Encoding]::UTF8.GetString($buf, 0, $n)) }
            } else { Start-Sleep -Milliseconds 100 }
            $text = $sb.ToString()
            if ($text -match $pattern) { return $text }
        }
        return $sb.ToString()
    }
    function Cmd([string]$line, [string]$marker, [int]$sec = 45) {
        Send-Line $line
        $out = Wait-Line "(?m)^\s*$marker\s*$" $sec
        [void]$transcript.Append("`n### $line`n").Append($out)
        return $out
    }

    $loginOut = Wait-Line 'login:' $BootTimeoutSec
    if ($loginOut -notmatch 'login:') {
        $sh = (($loginOut -replace '\s+', ' ').Trim())
        Fail ("no login prompt within ${BootTimeoutSec}s (accel=$Accel; serial_bytes=$($loginOut.Length); serial_head=$($sh.Substring(0, [Math]::Min(140, $sh.Length))))")
    }
    Send-Line 'root'
    [void](Wait-Line '(?m)^[^\r\n]*#\s*$' 30)
    [void](Cmd 'cat /etc/os-release; echo OS_OK' 'OS_OK')
    [void](Cmd 'uname -a; echo UNAME_OK' 'UNAME_OK')
    [void](Cmd 'cat /proc/1/comm; id; echo PROC_OK' 'PROC_OK')
    [void](Cmd 'echo PATH=$PATH; echo PATH_OK' 'PATH_OK')
    [void](Cmd 'for t in rustc cargo clang gcc g++ make git python3 curl wget ld.lld llvm-as; do if command -v $t >/dev/null 2>&1; then echo TOOL_PRESENT:$t; else echo TOOL_MISSING:$t; fi; done; echo TOOLS_OK' 'TOOLS_OK' 60)
    [void](Cmd 'ls /; echo LS_OK' 'LS_OK')
    [void](Cmd 'cat /proc/cmdline; echo CMDLINE_OK' 'CMDLINE_OK')
    [void](Cmd 'ls /sys/class/net; echo NET_OK' 'NET_OK')
    [void](Cmd 'echo PROBE_DONE' 'PROBE_DONE')

    # ---------- parse (per-section; drop command echo + markers/prompts; strip ANSI) ----------
    $t = $transcript.ToString()
    $clean = $t -replace "`e\[[0-9;?]*[A-Za-z]", ''
    $secs = [ordered]@{}
    foreach ($p in ($clean -split '(?m)^### ')) {
        if (-not $p.Trim()) { continue }
        $pl = $p -split "`r?`n"
        $key = $pl[0].Trim()
        $secs[$key] = @($pl | Select-Object -Skip 1)
    }
    $markers = @('OS_OK', 'UNAME_OK', 'PROC_OK', 'PATH_OK', 'TOOLS_OK', 'LS_OK', 'CMDLINE_OK', 'NET_OK', 'PROBE_DONE')
    function SecLines([string]$prefix) {
        $k = @($secs.Keys | Where-Object { $_ -like "$prefix*" } | Select-Object -First 1)
        if ($k.Count -eq 0) { return @() }
        $out = @()
        foreach ($l in @($secs[$k[0]])) {
            $l2 = ($l -replace "`e\[[0-9;?]*[A-Za-z]", '').Trim()
            if ($l2 -eq '') { continue }
            if ($l2 -match '^localhost:.*[#$]\s*$') { continue }
            if ($markers -contains $l2) { continue }
            if ($l2 -match '^echo PROBE_DONE$') { continue }
            $out += $l2
        }
        return $out
    }
    $osLines = @(SecLines 'cat /etc/os-release' | Where-Object { $_ -match '^[A-Z_]+=' })
    $osMap = [ordered]@{}
    foreach ($l in $osLines) { if ($l -match '^([A-Z_]+)=(.*)$') { $osMap[$Matches[1]] = $Matches[2].Trim('"') } }
    $unameLine = @(SecLines 'uname -a' | Where-Object { $_ -match 'Linux ' } | Select-Object -First 1)
    $procLines = @(SecLines 'cat /proc/1/comm')
    $pid1 = @($procLines | Where-Object { $_ -match '^[a-zA-Z0-9._-]+$' } | Select-Object -First 1)
    $idLine = @($procLines | Where-Object { $_ -match 'uid=' } | Select-Object -First 1)
    $pathLine = @(SecLines 'echo PATH=' | Where-Object { $_ -match '^PATH=' } | Select-Object -First 1)
    $toolsRaw = (SecLines 'for t in rustc') -join "`n"
    $present = @([regex]::Matches($toolsRaw, 'TOOL_PRESENT:([a-zA-Z0-9._+-]+)') | ForEach-Object { $_.Groups[1].Value } | Sort-Object -Unique)
    $missing = @([regex]::Matches($toolsRaw, 'TOOL_MISSING:([a-zA-Z0-9._+-]+)') | ForEach-Object { $_.Groups[1].Value } | Sort-Object -Unique)
    $lsLines = @(SecLines 'ls /' | Where-Object { $_ -notmatch '^ls /' })
    $cmdlineLines = @(SecLines 'cat /proc/cmdline' | Where-Object { $_ -notmatch '^cat /proc/cmdline' })
    $netLines = @(SecLines 'ls /sys/class/net' | Where-Object { $_ -notmatch '^ls /sys/class/net' })
    $rootEntries = @()
    foreach ($l in $lsLines) { foreach ($w in ($l -split '\s+')) { if ($w -and $w -notmatch '^ls$' -and $w -notmatch '^/$' -and $w -ne '') { $rootEntries += $w } } }

    $parsed = [ordered]@{
        os_release = $osMap
        uname = ($unameLine -join '')
        pid1_comm = ($pid1 -join '')
        id = ($idLine -join '')
        path = (($pathLine -join '') -replace '^PATH=', '')
        tools_present = $present
        tools_missing = $missing
        net_interfaces = @($netLines | ForEach-Object { $_ -split '\s+' } | Where-Object { $_ -and $_ -match '^[a-zA-Z0-9_.-]+$' } | Sort-Object -Unique)
        cmdline = (($cmdlineLines | Where-Object { $_ -match '=' }) -join ' ')
        root_entries = @($rootEntries | Select-Object -Unique | Select-Object -First 20)
        probe_done = ($clean -match '(?m)^\s*PROBE_DONE\s*$')
        boot_ok = ($clean -match 'login:|localhost:~#')
    }
    $ok = $true
}
catch {
    $err = $_.Exception.Message
}
finally {
    try { if ($stream) { $b = [Text.Encoding]::ASCII.GetBytes("poweroff`r"); $stream.Write($b, 0, $b.Length); $stream.Flush() } } catch { }
    Start-Sleep -Seconds 2
    if ($qemuProc -and -not $qemuProc.HasExited) {
        try { Stop-Process -Id $qemuProc.Id -Force -ErrorAction SilentlyContinue } catch { }
        try { $qemuProc.WaitForExit(5000) | Out-Null } catch { }
    }
    try { if ($tcp) { $tcp.Close() } } catch { }
    try { [IO.File]::WriteAllText($Log, $transcript.ToString(), (New-Object Text.UTF8Encoding($false))) } catch { }
}

$endedAt = Get-Date
$stillOtherQemu = @(Get-Process -Name 'qemu-system-x86_64' -ErrorAction SilentlyContinue | Where-Object { $_.Id -ne $ownPid })
$qerrHead = ''
try { $qerrHead = ((Get-Content -LiteralPath "$env:TEMP\verify-vm-minimal-probe-$Accel-qemu.err" -Raw -ErrorAction SilentlyContinue) -replace '\s+', ' ').Trim() } catch { }
if ($qerrHead.Length -gt 400) { $qerrHead = $qerrHead.Substring(0, 400) }
$doc = [ordered]@{
    schema = 'man-vm-minimal-probe/v1'
    generated_at = (Get-Date).ToString('yyyy-MM-ddTHH:mm:ssK')
    operator = '并行 AI-2 verify-release (task-12/task-14)'
    approval = "Lead 2026-12-22 批准 QEMU Alpine 探针窗口（约 2–3 分钟；仅现有本地资产；不下载；-nic none；-accel $Accel；不跑 cargo/构建/全量门；WSL 更新 PID 不碰）"
    window = [ordered]@{ started_at = $startedAt.ToString('yyyy-MM-ddTHH:mm:ssK'); ended_at = $endedAt.ToString('yyyy-MM-ddTHH:mm:ssK'); duration_sec = [math]::Round(($endedAt - $startedAt).TotalSeconds, 1); lock_held_by = 'parallel AI-2 verify-release'; lock_file = $LockFile }
    environment = [ordered]@{
        host_os = 'Windows 11 Pro 10.0.26300 (x64)'
        host_hypervisor_features = 'post-restart (18:50): Hyper-V/HypervisorPlatform/VirtualMachinePlatform/WSL Enabled; HypervisorPresent=True; vmms Running; QEMU accel compiled: tcg, whpx'
        qemu_exe = $qemu; qemu_version = "$qver"
        accel = $Accel; nic = 'none'; memory_mb = 1024; smp = 1; qemu_stderr_file = $qerrPath
        guest = 'Alpine live (kernel+initrd from local alpine-boot; CDROM alpine-virt.iso)'
        assets = $assets
        serial = "tcp:127.0.0.1:$SerialPort"
    }
    result = [ordered]@{ success = $ok; error = $err; transcript_log = $Log; own_qemu_pid = $ownPid; still_other_qemu_after = @($stillOtherQemu | ForEach-Object { $_.Id }); killed_only_own_pid = $true; qemu_exit_code = $(if ($qemuProc -and $qemuProc.HasExited) { $qemuProc.ExitCode } else { '' }); qemu_stderr_head = $qerrHead; downloads = 'none'; cargo_or_build_run = $false; ci_or_core_touched = $false }
    parsed = $parsed
    labels = @(
        "QEMU VM (x86_64, $Accel, -nic none) — Alpine live minimal probe",
        'NOT clean Windows VM', 'NOT Fedora/RHEL', 'NOT a clean Linux full install test',
        'NOT Linux full cargo test / GAP-25 evidence', 'NOT real hardware / physical UEFI / board / NPU',
        'NOT physical air-gap (only VM -nic none isolation)', 'NOT an install/upgrade/rollback test',
        'NOT WSL / NOT a clean full OS VM (Alpine live, musl)'
    )
    not_verified = @(
        'clean Linux full/glibc package install/doctor/hello (Alpine is musl; glibc full tar/deb/rpm not runnable here)',
        'deb/rpm install/upgrade/rollback/offline; Fedora/RHEL',
        'clean Windows VM (needs ISO/license or Hyper-V/WSL enable+reboot; GHA windows-latest VM is alternative)',
        'real hardware / physical UEFI / boards / NPU / physical air-gap'
    )
    next = @('需 F-03 重建 + F-02 余项后，在 GHA clean runners / 本地 QEMU glibc VM（需镜像同意）做 clean 安装/升级/回滚/离线；本探针只证明本地 QEMU/Alpine 最小 VM 可跑 + 干净访客无宿主工具链。')
    boundary = "未下载镜像；未跑 cargo/check/构建/全量门；未改 CI/核心；仅清本脚本启动的 QEMU PID；未宣称 Gate-L/Linux full/1.0/发布/真机；VM≠真机；accel=$Accel；≠ WSL/clean full OS。"
}
if (-not $NoWrite) {
    $jp = if ([IO.Path]::IsPathRooted($Json)) { $Json } else { Join-Path $root $Json }
    New-Item -ItemType Directory -Force -Path (Split-Path -Parent $jp) | Out-Null
    [IO.File]::WriteAllText($jp, ($doc | ConvertTo-Json -Depth 12), (New-Object Text.UTF8Encoding($false)))
    Write-Host "json: $jp"
}
Write-Host ("VM PROBE ok={0} err={1} pid={2} duration={3}s log={4}" -f $ok, $err, $ownPid, $doc.window.duration_sec, $Log)
if ($parsed.Count -gt 0) {
    Write-Host ("os={0} kernel={1}" -f ($parsed.os_release.PRETTY_NAME), $parsed.uname)
    Write-Host ("tools_present=[{0}] tools_missing=[{1}] net=[{2}]" -f ($parsed.tools_present -join ','), ($parsed.tools_missing -join ','), ($parsed.net_interfaces -join ','))
}
if ($ok) { exit 0 } else { exit 1 }
