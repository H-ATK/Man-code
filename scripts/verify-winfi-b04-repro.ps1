# verify-winfi-b04-repro.ps1 -- targeted B04 reproduction (verify-only; 2026-12-24)
# Question: after an INTERRUPTED C3 install leaves a partial uninstaller (unins000.exe present),
# does REINSTALL repair the uninstaller? Why did uninstall exit=1 leave all files (v2 raw)?
# Run on the Win11 test VM (non-admin or PS Direct; clean baseline required). Does NOT write 29/29,
# does NOT close F-02/F-03, does NOT publish. Only cleans Man product leftovers on this test VM.
param(
  [string]$FixturesDir = 'C:\Users\man\Desktop\WinFI-R2V2',
  [string]$OutDir = '',
  [int]$LateKillExtraMs = 100,
  [int]$EarlyKillMs = 500,
  [int]$UninstallWaitSec = 90,
  [int]$PollUninsSec = 20
)
$ErrorActionPreference = 'Continue'
if ([string]::IsNullOrWhiteSpace($OutDir)) { $OutDir = Join-Path $FixturesDir 'b04-repro' }
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$logPath = Join-Path $OutDir 'b04-repro.log'
try { Start-Transcript -Path $logPath -Force | Out-Null } catch {}
function Log([string]$s) { Write-Host ("[{0}] {1}" -f (Get-Date -Format 'HH:mm:ss'), $s) }
$C3 = Join-Path $FixturesDir 'ManLang-Setup-C3-0.1.0-x64.exe'
function Get-Prefix { Join-Path $env:LOCALAPPDATA 'Programs\Man' }
function Get-ManReg {
  $out = @()
  foreach ($root in @('HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall', 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall')) {
    try { Get-ChildItem $root -ErrorAction SilentlyContinue | ForEach-Object { $p = Get-ItemProperty $_.PSPath -ErrorAction SilentlyContinue; if ($p.DisplayName -and ($p.DisplayName -match 'Man Language')) { $out += [ordered]@{ key = $_.PSChildName; display = $p.DisplayName; version = $p.DisplayVersion } } } } catch {}
  }
  return $out
}
function Get-StartMenuMan {
  $out = @()
  foreach ($b in @((Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs'), (Join-Path $env:ProgramData 'Microsoft\Windows\Start Menu\Programs'))) {
    if (Test-Path $b) { Get-ChildItem $b -Recurse -ErrorAction SilentlyContinue | Where-Object { $_.Name -match 'Man Language' } | ForEach-Object { $out += $_.FullName } }
  }
  return $out
}
function Get-PathMan { $v = [Environment]::GetEnvironmentVariable('Path', 'User'); if ([string]::IsNullOrEmpty($v)) { return @() }; return @($v -split ';' | Where-Object { $_ -match 'Programs\\Man\\bin' }) }
function Get-Residual { $P = Get-Prefix; return [ordered]@{ prefix = (Test-Path $P); unins = (Test-Path (Join-Path $P 'unins000.exe')); uninsDat = (Test-Path (Join-Path $P 'unins000.dat')); pathMan = @(Get-PathMan); menu = @(Get-StartMenuMan); reg = @(Get-ManReg) } }
function Get-UninsInfo {
  $P = Get-Prefix; $o = [ordered]@{ exe = $null; dat = $null }
  foreach ($n in @('unins000.exe', 'unins000.dat')) {
    $p = Join-Path $P $n
    if (Test-Path $p) { $o[$n.Replace('unins000.', '')] = @{ exists = $true; bytes = (Get-Item $p).Length; sha256 = (Get-FileHash $p -Algorithm SHA256).Hash.ToLower() } } else { $o[$n.Replace('unins000.', '')] = @{ exists = $false } }
  }
  return $o
}
function Invoke-Cmd([string]$exe, [string[]]$a, [int]$timeoutSec = 60) {
  try {
    $psi = New-Object System.Diagnostics.ProcessStartInfo; $psi.FileName = $exe; $psi.Arguments = ($a | ForEach-Object { if ($_ -match '\s') { '"' + $_ + '"' } else { $_ } }) -join ' '; $psi.UseShellExecute = $false; $psi.RedirectStandardOutput = $true; $psi.RedirectStandardError = $true; $psi.CreateNoWindow = $true
    $p = [System.Diagnostics.Process]::Start($psi); $so = $p.StandardOutput.ReadToEndAsync(); $se = $p.StandardError.ReadToEndAsync(); if (-not $p.WaitForExit($timeoutSec * 1000)) { try { $p.Kill() } catch {}; return [ordered]@{ exit = -999; out = ''; err = 'TIMEOUT' } }; return [ordered]@{ exit = $p.ExitCode; out = $so.Result; err = $se.Result }
  } catch { return [ordered]@{ exit = -998; out = ''; err = [string]$_.Exception.Message } }
}
function Invoke-Silent([string]$exe, [int]$timeoutSec = 240) {
  try { $p = Start-Process -FilePath $exe -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-') -PassThru; if (-not $p.WaitForExit($timeoutSec * 1000)) { try { Stop-Process -Id $p.Id -Force } catch {}; return [ordered]@{ exit = -999; err = 'TIMEOUT' } }; return [ordered]@{ exit = $p.ExitCode; err = '' } } catch { return [ordered]@{ exit = -998; err = [string]$_.Exception.Message } }
}
function Snap {
  $P = Get-Prefix; $M = Join-Path $P 'install-manifest.json'; $L = Join-Path $P 'bin\lanc.exe'
  $s = [ordered]@{ prefix = (Test-Path $P); lanc = (Test-Path $L); manifest = (Test-Path $M); manifestVersion = $null; unins = (Get-UninsInfo); version = $null; doctor = $null; residual = (Get-Residual) }
  if (Test-Path $M) { try { $s.manifestVersion = (Get-Content $M -Raw | ConvertFrom-Json).version } catch {} }
  if (Test-Path $L) {
    $v = Invoke-Cmd $L @('--version') 30; $s.version = @{ exit = $v.exit; out = ($v.out.Trim() -replace '\r?\n', ' | ') }
    $d = Invoke-Cmd $L @('doctor') 60; $s.doctor = @{ exit = $d.exit; fails = @(($d.out -split '\r?\n' | Where-Object { $_ -match '\[FAIL\]' }) | ForEach-Object { ($_ -replace '\s+', ' ').Trim() }) }
  }
  return $s
}
function Kill-Setup {
  $killed = @()
  Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -match 'ManLang-Setup-C3|^is-|^_iu' } | ForEach-Object { $killed += ($_.ProcessName + ':' + $_.Id); try { Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue } catch {} }
  return $killed
}
function Run-Uninstall([string]$tag) {
  $P = Get-Prefix; $u = Join-Path $P 'unins000.exe'; $log = Join-Path $OutDir ('unins-' + $tag + '.log')
  if (-not (Test-Path $u)) { return [ordered]@{ ran = $false; residual = (Get-Residual) } }
  $exit = -998
  try { $p = Start-Process -FilePath $u -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', ('/LOG=' + $log)) -PassThru; $ok = $p.WaitForExit(180000); $exit = $(if ($ok) { $p.ExitCode } else { -999 }) } catch { return [ordered]@{ ran = $true; exit = -998; err = [string]$_.Exception.Message; residual = (Get-Residual) } }
  $t = 0
  while ($t -lt $UninstallWaitSec) { $r = Get-Residual; if (-not ($r.prefix -or $r.unins -or ($r.pathMan.Count -gt 0) -or ($r.menu.Count -gt 0) -or ($r.reg.Count -gt 0))) { break }; Start-Sleep -Seconds 1; $t++ }
  $tail = @(); if (Test-Path $log) { $tail = @(Get-Content $log -Encoding UTF8 -ErrorAction SilentlyContinue | Select-Object -Last 25) }
  return [ordered]@{ ran = $true; exit = $exit; waited_s = $t; residual = (Get-Residual); log = $log; log_exists = (Test-Path $log); log_tail = $tail }
}
function Remove-ManLeftovers {
  $P = Get-Prefix
  if (Test-Path $P) { $bk = Join-Path (Split-Path -Parent $P) ('Man-b04-leftover-' + (Get-Date -Format 'HHmmss')); try { Move-Item $P $bk -Force; Log ('cleanup: moved prefix to ' + $bk) } catch { Log ('cleanup: move failed: ' + $_.Exception.Message) } }
  foreach ($root in @('HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall')) {
    try { Get-ChildItem $root -ErrorAction SilentlyContinue | ForEach-Object { $p = Get-ItemProperty $_.PSPath -ErrorAction SilentlyContinue; if ($p.DisplayName -and ($p.DisplayName -match 'Man Language')) { Remove-Item $_.PSPath -Recurse -Force -ErrorAction SilentlyContinue; Log ('cleanup: removed reg ' + $_.PSChildName) } } } catch {}
  }
  $menu = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Man Language'
  if (Test-Path $menu) { try { Remove-Item $menu -Recurse -Force -ErrorAction SilentlyContinue; Log 'cleanup: removed Start Menu folder' } catch {} }
  $v = [Environment]::GetEnvironmentVariable('Path', 'User'); if ($v) { $nv = (@($v -split ';' | Where-Object { $_ -notmatch 'Programs\\Man\\bin' }) -join ';'); [Environment]::SetEnvironmentVariable('Path', $nv, 'User'); Log 'cleanup: filtered PATH' }
  return (Get-Residual)
}
$res = [ordered]@{ schema = 'man-winfi-b04-repro/1'; generated_at = (Get-Date).ToString('o'); env = [ordered]@{ whoami = (& whoami 2>$null | Out-String).Trim(); admin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator); host = $env:COMPUTERNAME }; fixtures = @{ C3 = @{ sha256 = (Get-FileHash $C3 -Algorithm SHA256).Hash.ToLower(); bytes = (Get-Item $C3).Length } }; steps = [ordered]@{}; notes = @() }
try {
  $base = Get-Residual; Log ('baseline: ' + ($base | ConvertTo-Json -Compress -Depth 5))
  if ($base.prefix -or $base.unins -or ($base.pathMan.Count -gt 0) -or ($base.menu.Count -gt 0) -or ($base.reg.Count -gt 0)) { throw 'B04 repro requires a CLEAN baseline (prefix/menu/reg/path must be empty); clean first and re-run.' }
  # --- reference: fresh install uninstaller hashes + uninstall ---
  Log 'reference: fresh install C3 -> unins hashes -> uninstall(/LOG)'
  $res.steps['fresh_install'] = @{ run = (Invoke-Silent $C3); snap = (Snap) }
  $res.steps['fresh_uninstall'] = Run-Uninstall 'fresh'
  # --- late kill: wait until unins000.exe exists, then kill ---
  Log 'late-kill: install C3, wait unins000.exe, extra wait, kill setup'
  $p = Start-Process -FilePath $C3 -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-') -PassThru
  $deadline = (Get-Date).AddSeconds($PollUninsSec); $saw = $false
  while ((Get-Date) -lt $deadline) { if (Test-Path (Join-Path (Get-Prefix) 'unins000.exe')) { $saw = $true; break }; Start-Sleep -Milliseconds 100 }
  Start-Sleep -Milliseconds $LateKillExtraMs
  $killed = Kill-Setup; Start-Sleep -Seconds 2
  $res.steps['late_kill_interrupted'] = @{ sawUninsBeforeKill = $saw; killed = $killed; setupStillAlive = ($null -ne (Get-Process -Id $p.Id -ErrorAction SilentlyContinue)); snap = (Snap) }
  Log 'late-kill: reinstall C3'
  $res.steps['late_kill_reinstall'] = @{ run = (Invoke-Silent $C3); snap = (Snap) }
  $res.steps['late_kill_uninstall_1'] = Run-Uninstall 'late-1'
  if ($res.steps['late_kill_uninstall_1'].residual.prefix -or $res.steps['late_kill_uninstall_1'].residual.unins) {
    Log 'late-kill: uninstall failed -> second reinstall then uninstall'
    $res.steps['late_kill_reinstall_2'] = @{ run = (Invoke-Silent $C3); snap = (Snap) }
    $res.steps['late_kill_uninstall_2'] = Run-Uninstall 'late-2'
  }
  $res.steps['cleanup_after_late'] = @{ residual = (Remove-ManLeftovers) }
  # --- early kill: kill before unins000.exe appears (contrast) ---
  Log 'early-kill: install C3, kill after fixed delay (may be before unins000.exe)'
  $p2 = Start-Process -FilePath $C3 -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-') -PassThru
  Start-Sleep -Milliseconds $EarlyKillMs
  $killed2 = Kill-Setup; Start-Sleep -Seconds 2
  $res.steps['early_kill_interrupted'] = @{ killed = $killed2; setupStillAlive = ($null -ne (Get-Process -Id $p2.Id -ErrorAction SilentlyContinue)); snap = (Snap) }
  $res.steps['early_kill_reinstall'] = @{ run = (Invoke-Silent $C3); snap = (Snap) }
  $res.steps['early_kill_uninstall'] = Run-Uninstall 'early'
  $res.steps['final_cleanup'] = @{ residual = (Remove-ManLeftovers) }
  $res.final = Get-Residual
} catch { $res.error = [string]$_.Exception.Message; Log ('ERROR: ' + $res.error); try { $res.final = Get-Residual } catch {} }
($res | ConvertTo-Json -Depth 14) | Set-Content -Path (Join-Path $OutDir 'winfi-b04-repro-result.json') -Encoding UTF8
Log ('WROTE ' + (Join-Path $OutDir 'winfi-b04-repro-result.json'))
try { Stop-Transcript | Out-Null } catch {}
