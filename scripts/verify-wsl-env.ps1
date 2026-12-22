# verify-wsl-env.ps1 - WSL Ubuntu 只读环境复扫（task-14 P5/P6；不跑 cargo/构建/安装/下载；不改仓库）
#
# 运行：wsl -d Ubuntu -u root -e sh /mnt/c/.../scripts/verify-wsl-env.sh（只读：os-release/uname/工具存在与版本/仓库挂载/git HEAD）
#      + Windows 侧 wsl --version / -l -v / --status；解析 KEY=VALUE → JSON（docs/l9.5/verify-wsl-env-2026-12-22.json）。
# 注意：WSL 是轻量 VM（共享内核），**不是 clean OS**；不替代真机/物理 UEFI/板卡/NPU；本脚本不跑 cargo/测试/安装/网络下载。
param(
    [string]$Distro = 'Ubuntu',
    [string]$User = 'root',
    [string]$RepoWsl = '/mnt/c/Users/20823/Desktop/Man语言开发',
    [int]$TimeoutSec = 90,
    [string]$Json = 'docs\l9.5\verify-wsl-env-2026-12-22.json',
    [switch]$NoWrite
)
$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false) } catch { }
$OutputEncoding = New-Object System.Text.UTF8Encoding($false)
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    function Run-WithTimeout([scriptblock]$sb, [int]$sec) {
        $job = Start-Job -ScriptBlock $sb
        $done = Wait-Job $job -Timeout $sec
        if ($done) { $out = Receive-Job $job; $state = "$($job.State)"; $code = $job.ChildJobs[0].JobStateInfo.State } else { Stop-Job $job -ErrorAction SilentlyContinue; $out = ''; $state = 'Timeout' }
        Remove-Job $job -Force -ErrorAction SilentlyContinue
        return [ordered]@{ out = (($out | Out-String) -replace "`0", ''); state = $state }
    }
    $wslVer = Run-WithTimeout { & wsl.exe --version 2>&1 } 30
    $wslList = Run-WithTimeout { & wsl.exe -l -v 2>&1 } 30
    $wslStatus = Run-WithTimeout { & wsl.exe --status 2>&1 } 30
    $probeScript = Join-Path $root 'scripts\verify-wsl-env.sh'
    $probe = [ordered]@{ out = ''; state = 'not-run' }
    # 经 stdin 传脚本（避免 wsl.exe argv 对中文路径编码失真）；脚本在 WSL 内用 glob 定位仓库
    $job = Start-Job -ScriptBlock { param($d, $u, $p) $s = Get-Content -LiteralPath $p -Raw -Encoding UTF8; ($s.Replace([char]13, '')) | & wsl.exe -d $d -u $u -e sh 2>&1 } -ArgumentList $Distro, $User, $probeScript
    $done = Wait-Job $job -Timeout $TimeoutSec
    if ($done) { $probe.out = (($(Receive-Job $job) | Out-String) -replace "`0", ''); $probe.state = 'Completed' } else { Stop-Job $job -ErrorAction SilentlyContinue; $probe.state = 'Timeout' }
    Remove-Job $job -Force -ErrorAction SilentlyContinue
    $kv = [ordered]@{}
    foreach ($line in ($probe.out -split "`r?`n")) {
        $l = $line.Trim()
        if ($l -match '^(TOOL_PRESENT|TOOL_MISSING|TOOL_VERSION|CARGO_BIN_DIR):(.+)$') {
            $kind = $Matches[1]; $rest = $Matches[2]
            if ($kind -eq 'TOOL_PRESENT' -or $kind -eq 'TOOL_MISSING') {
                if ($rest -match '^([^=]+)=(.*)$') { $t = $Matches[1]; $v = $Matches[2]; if ($kind -eq 'TOOL_PRESENT') { $kv["tool_$t"] = "present: $v" } else { $kv["tool_$t"] = 'MISSING' } }
                else { $kv["tool_$rest"] = if ($kind -eq 'TOOL_PRESENT') { 'present' } else { 'MISSING' } }
            } elseif ($kind -eq 'TOOL_VERSION') {
                if ($rest -match '^([^=]+)=(.*)$') { $kv["version_$($Matches[1])"] = $Matches[2] }
            } else { $kv["cargo_bin_dir_$($rest -replace '[^a-zA-Z0-9]', '_')"] = 'yes' }
        }
        elseif ($l -match '^([A-Z_]+)=(.+)$') { $kv[$Matches[1]] = $Matches[2] }
    }
    $toolsPresent = @($kv.Keys | Where-Object { $_ -like 'tool_*' -and $kv[$_] -ne 'MISSING' } | ForEach-Object { $_ -replace '^tool_', '' })
    $toolsMissing = @($kv.Keys | Where-Object { $_ -like 'tool_*' -and $kv[$_] -eq 'MISSING' } | ForEach-Object { $_ -replace '^tool_', '' })
    $doc = [ordered]@{
        schema = 'man-wsl-env/v1'
        generated_at = (Get-Date).ToString('yyyy-MM-ddTHH:mm:ssK')
        tool = 'scripts/verify-wsl-env.ps1 + scripts/verify-wsl-env.sh'
        boundary = '只读环境复扫；不跑 cargo/测试/构建/安装/网络下载；不改仓库；WSL=轻量 VM（共享内核）非 clean OS；不替代真机/物理 UEFI/板卡/NPU；VM≠真机；不写通过'
        windows_side = [ordered]@{ wsl_version = $wslVer.out.Trim(); wsl_list = $wslList.out.Trim(); wsl_status = $wslStatus.out.Trim() }
        probe = [ordered]@{ distro = $Distro; user = $User; state = $probe.state; repo_wsl = $RepoWsl; raw = $probe.out.Trim() }
        facts = $kv
        summary = [ordered]@{ probe_done = ($probe.out -match 'WSL_ENV_PROBE_DONE'); repo_mounted = ($kv['REPO_MOUNT'] -eq 'yes'); repo_git_head = $kv['REPO_GIT_HEAD']; os = $kv['OS_PRETTY']; kernel = $kv['KERNEL']; tools_present = $toolsPresent; tools_missing = $toolsMissing; toolchain_ready = (($toolsPresent -contains 'rustc') -and ($toolsPresent -contains 'cargo') -and ($toolsPresent -contains 'clang') -and ($toolsPresent -contains 'ld.lld') -and ($toolsPresent -contains 'qemu-system-x86_64')) }
        limits = @('WSL 是轻量 VM（共享内核），不是 clean OS；不替代真机/物理 UEFI/板卡/NPU；不替代 GHA clean runner 记录。', '本扫描不运行 cargo/测试/构建/安装/下载；仅只读命令。', '工具链安装进行中时 tools_* 可能为当前瞬时状态；以最新一次复扫为准。')
        related = @('docs/l9.5/verify-wsl-env-2026-12-22.md', 'docs/l9.5/verify-vm-env-audit-2026-12-22-wsl.json', 'docs/l9.5/verify-vm-env-plan-2026-12-22.md', 'docs/l9.5/parallel-verify-requests-p5-2026-12-22.md')
    }
    if (-not $NoWrite) {
        $jp = if ([IO.Path]::IsPathRooted($Json)) { $Json } else { Join-Path $root $Json }
        [IO.File]::WriteAllText($jp, ($doc | ConvertTo-Json -Depth 10), (New-Object System.Text.UTF8Encoding($false)))
        Write-Host "json: $jp"
    }
    Write-Host ("WSL ENV: state={0} probe_done={1} repo_mount={2} head={3} os=[{4}]" -f $probe.state, ($probe.out -match 'WSL_ENV_PROBE_DONE'), ($kv['REPO_MOUNT']), $kv['REPO_GIT_HEAD'], $kv['OS_PRETTY'])
    Write-Host ("tools_present=[{0}]" -f ($toolsPresent -join ','))
    Write-Host ("tools_missing=[{0}]" -f ($toolsMissing -join ','))
    foreach ($t in @('rustc', 'cargo', 'clang', 'ld.lld', 'llvm-as', 'qemu-system-x86_64')) { if ($kv["version_$t"]) { Write-Host ("  {0}: {1}" -f $t, $kv["version_$t"]) } }
    exit 0
} finally { Pop-Location }
