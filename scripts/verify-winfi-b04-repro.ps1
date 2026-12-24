# verify-winfi-b04-repro.ps1 v2 -- B04 targeted repro (verify-only; 2026-12-24; P19c-corrected)
# P19c: interrupted install leaves stale unins000.exe; reinstall creates unins001.exe + registry UninstallString->unins001
# (dual uninstallers). Scripts must test REAL user paths (registry UninstallString / Start Menu shortcut), not hardcoded unins000.
# This v2: enumerates unins*.exe/.dat (size/SHA); records registry UninstallString + Start Menu shortcut target;
# runs stale unins000 control; runs registry-unins target; runs Start Menu shortcut path; records residual/unins* leftovers.
# Does NOT write 29/29; does NOT close B04/F-02/F-03; does NOT publish; only cleans Man product leftovers on this test VM.
param(
  [string]$FixturesDir = 'C:\Users\man\Desktop\WinFI-R2V2',
  [string]$OutDir = '',
  [int]$LateKillExtraMs = 100,
  [int]$UninstallWaitSec = 90,
  [int]$StaleWaitSec = 15,
  [int]$PollUninsSec = 20
)
$ErrorActionPreference = 'Continue'
if ([string]::IsNullOrWhiteSpace($OutDir)) { $OutDir = Join-Path $FixturesDir 'b04-repro' }
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$logPath = Join-Path $OutDir 'b04-repro-v2.log'
try { Start-Transcript -Path $logPath -Force | Out-Null } catch {}
function Log([string]$s) { Write-Host ("[{0}] {1}" -f (Get-Date -Format 'HH:mm:ss'), $s) }
$C3 = Join-Path $FixturesDir 'ManLang-Setup-C3-0.1.0-x64.exe'
function Get-Prefix { Join-Path $env:LOCALAPPDATA 'Programs\Man' }
function Get-ManRegAll {
  $out = @()
  foreach ($root in @('HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall', 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall')) {
    try { Get-ChildItem $root -ErrorAction SilentlyContinue | ForEach-Object { $p = Get-ItemProperty $_.PSPath -ErrorAction SilentlyContinue; if ($p.DisplayName -and ($p.DisplayName -match 'Man Language')) { $out += [ordered]@{ key = $_.PSChildName; display = $p.DisplayName; version = $p.DisplayVersion; uninstallString = $p.UninstallString } } } } catch {}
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
function Get-UninsFiles {
  $P = Get-Prefix; $out = @()
  if (Test-Path $P) {
    Get-ChildItem $P -Filter 'unins*' -File -ErrorAction SilentlyContinue | Sort-Object Name | ForEach-Object { $out += [ordered]@{ name = $_.Name; bytes = $_.Length; sha256 = (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower() } }
  }
  return $out
}
function Get-Residual { $P = Get-Prefix; return [ordered]@{ prefix = (Test-Path $P); uninsFiles = @(Get-UninsFiles); pathMan = @(Get-PathMan); menu = @(Get-StartMenuMan); reg = @(Get-ManRegAll) } }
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
  $s = [ordered]@{ prefix = (Test-Path $P); lanc = (Test-Path $L); manifest = (Test-Path $M); manifestVersion = $null; uninsFiles = @(Get-UninsFiles); version = $null; doctor = $null; residual = (Get-Residual) }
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
function Get-RegTarget([string]$us) {
  if ([string]::IsNullOrWhiteSpace($us)) { return $null }
  $m = [regex]::Match($us, '^\s*"([^"]+)"'); if ($m.Success) { return $m.Groups[1].Value }
  return (($us -split '\s+')[0]).Trim()
}
function Run-Uninstaller([string]$exe, [string]$tag, [int]$waitSec) {
  $log = Join-Path $OutDir ('unins-' + $tag + '.log')
  if ([string]::IsNullOrWhiteSpace($exe) -or -not (Test-Path $exe)) { return [ordered]@{ ran = $false; exe = $exe; residual = (Get-Residual) } }
  $exit = -998
  try { $p = Start-Process -FilePath $exe -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', ('/LOG=' + $log)) -PassThru; $ok = $p.WaitForExit(180000); $exit = $(if ($ok) { $p.ExitCode } else { -999 }) } catch { return [ordered]@{ ran = $true; exe = $exe; exit = -998; err = [string]$_.Exception.Message; residual = (Get-Residual) } }
  $t = 0
  while ($t -lt $waitSec) {
    $r = Get-Residual
    if (-not ($r.prefix -or ($r.uninsFiles.Count -gt 0) -or ($r.pathMan.Count -gt 0) -or ($r.menu.Count -gt 0) -or ($r.reg.Count -gt 0))) { break }
    Start-Sleep -Seconds 1; $t++
  }
  $tail = @(); if (Test-Path $log) { $tail = @(Get-Content $log -Encoding UTF8 -ErrorAction SilentlyContinue | Select-Object -Last 20) }
  Log ("uninstall[$tag]: exe=$exe exit=$exit waited=${t}s prefix=$(Get-Prefix | Test-Path) uninsFiles=$((Get-UninsFiles | ForEach-Object { $_.name }) -join ',')")
  return [ordered]@{ ran = $true; exe = $exe; exit = $exit; waited_s = $t; residual = (Get-Residual); log = $log; log_exists = (Test-Path $log); log_tail = $tail }
}
function Run-RegistryUninstall([string]$tag, [int]$waitSec) {
  $regs = @(Get-ManRegAll); $r = $regs | Select-Object -First 1
  if (-not $r) { return [ordered]@{ ran = $false; note = 'no Man Language uninstall registry entry' } }
  $target = Get-RegTarget $r.uninstallString
  $res = Run-Uninstaller $target $tag $waitSec
  $res['registry'] = $r; $res['parsedTarget'] = $target
  return $res
}
function Get-ShortcutInfo([string]$lnk) {
  try { $sh = New-Object -ComObject WScript.Shell; $sc = $sh.CreateShortcut($lnk); return [ordered]@{ path = $lnk; target = $sc.TargetPath; arguments = $sc.Arguments; workingDir = $sc.WorkingDirectory } } catch { return [ordered]@{ path = $lnk; error = [string]$_.Exception.Message } }
}
function Run-StartMenuUninstall([string]$tag, [int]$waitSec) {
  $menu = @(Get-StartMenuMan); $lnk = $menu | Where-Object { $_ -match 'Uninstall Man Language\.lnk$' -or $_ -match 'Uninstall.*\.lnk$' } | Select-Object -First 1
  if (-not $lnk) { return [ordered]@{ ran = $false; note = 'no Uninstall shortcut found'; menu = $menu } }
  $info = Get-ShortcutInfo $lnk
  $exit = -998; $method = 'shortcut'
  try { $p = Start-Process -FilePath $lnk -PassThru; if ($p) { $ok = $p.WaitForExit(180000); $exit = $(if ($ok) { $p.ExitCode } else { -999 }) } } catch { $method = 'fallback-target'; if ($info.target -and (Test-Path $info.target)) { try { $p = Start-Process -FilePath $info.target -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', ('/LOG=' + (Join-Path $OutDir ('unins-' + $tag + '.log')))) -PassThru; $ok = $p.WaitForExit(180000); $exit = $(if ($ok) { $p.ExitCode } else { -999 }) } catch { $exit = -998 } } else { return [ordered]@{ ran = $false; shortcut = $info; error = [string]$_.Exception.Message } } }
  $t = 0
  while ($t -lt $waitSec) { $r = Get-Residual; if (-not ($r.prefix -or ($r.uninsFiles.Count -gt 0) -or ($r.pathMan.Count -gt 0) -or ($r.menu.Count -gt 0) -or ($r.reg.Count -gt 0))) { break }; Start-Sleep -Seconds 1; $t++ }
  Log ("uninstall[$tag]: method=$method shortcut=$lnk exit=$exit waited=${t}s uninsFiles=$((Get-UninsFiles | ForEach-Object { $_.name }) -join ',')")
  return [ordered]@{ ran = $true; method = $method; shortcut = $info; exit = $exit; waited_s = $t; residual = (Get-Residual) }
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
function Invoke-InterruptReinstall([string]$tag) {
  Log ("[$tag] install C3 -> wait unins*.exe -> extra wait -> kill")
  $p = Start-Process -FilePath $C3 -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-') -PassThru
  $deadline = (Get-Date).AddSeconds($PollUninsSec); $saw = $false
  while ((Get-Date) -lt $deadline) { if ((@(Get-UninsFiles) | Where-Object { $_.name -match '\.exe$' }).Count -gt 0) { $saw = $true; break }; Start-Sleep -Milliseconds 100 }
  Start-Sleep -Milliseconds $LateKillExtraMs
  $killed = Kill-Setup; Start-Sleep -Seconds 2
  $interrupted = @{ sawUninsBeforeKill = $saw; killed = $killed; setupStillAlive = ($null -ne (Get-Process -Id $p.Id -ErrorAction SilentlyContinue)); snap = (Snap) }
  Log ("[$tag] reinstall C3")
  $reinstall = @{ run = (Invoke-Silent $C3); snap = (Snap); registry = @(Get-ManRegAll); menu = @(Get-StartMenuMan) }
  return @{ interrupted = $interrupted; reinstall = $reinstall }
}
$res = [ordered]@{
  schema = 'man-winfi-b04-repro/v2'; generated_at = (Get-Date).ToString('o'); p19c_correction = 'B04: interrupted install leaves stale unins000; reinstall creates unins001 + registry UninstallString->unins001; old scripts hardcoded unins000 (stale path); real user paths (registry unins001 / Start Menu shortcut) untested; this v2 tests both + stale control + enumerates unins*'
  env = [ordered]@{ whoami = (& whoami 2>$null | Out-String).Trim(); admin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator); host = $env:COMPUTERNAME }
  fixtures = @{ C3 = @{ sha256 = (Get-FileHash $C3 -Algorithm SHA256).Hash.ToLower(); bytes = (Get-Item $C3).Length } }
  steps = [ordered]@{}; notes = @(
    'D01_clean in v2 was NOT fresh: Clean-Baseline ran stale unins000 (exit1) then moved prefix; D01 fresh install+uninstall then exit0/clean',
    'P19c: real user path = registry UninstallString (unins001 after reinstall) or Start Menu Uninstall shortcut; stale unins000 path is NOT a real user path',
    'B04 remains PARTIAL + FI-FIND-05 candidate P2 (P1 if real path fails or residual unins* after real uninstall); IR-41 [P2] candidate registered by P19c; P0 not applicable',
    'Old repro (hardcoded unins000) only reproduces stale path; kept as control'
  )
}
try {
  $base = Get-Residual; Log ('baseline: ' + ($base | ConvertTo-Json -Compress -Depth 6))
  if ($base.prefix -or ($base.uninsFiles.Count -gt 0) -or ($base.pathMan.Count -gt 0) -or ($base.menu.Count -gt 0) -or ($base.reg.Count -gt 0)) { throw 'B04 repro v2 requires a CLEAN baseline (prefix/menu/reg/path/unins* empty). Clean first (old repro cleanup / manual) and re-run.' }
  # --- reference: fresh install -> registry uninstall -> clean ---
  Log 'reference: fresh install C3; enumerate unins*; registry UninstallString; uninstall via registry target'
  $res.steps['fresh_install'] = @{ run = (Invoke-Silent $C3); snap = (Snap); registry = @(Get-ManRegAll); menu = @(Get-StartMenuMan) }
  $res.steps['fresh_uninstall_registry'] = Run-RegistryUninstall 'fresh' $UninstallWaitSec
  # --- Scenario A: interrupt -> reinstall -> stale unins000 control -> real registry path ---
  Log 'Scenario A: interrupt -> reinstall -> stale unins000 control -> real registry path'
  $A = Invoke-InterruptReinstall 'A'
  $res.steps['A_interrupted'] = $A.interrupted; $res.steps['A_reinstall'] = $A.reinstall
  $stale = Join-Path (Get-Prefix) 'unins000.exe'
  $res.steps['A_stale_unins000_control'] = Run-Uninstaller $stale 'A-stale' $StaleWaitSec
  $res.steps['A_registry_real_path'] = Run-RegistryUninstall 'A-registry' $UninstallWaitSec
  $res.steps['A_leftovers_after_registry'] = @{ residual = (Get-Residual) }
  $res.steps['A_cleanup'] = @{ residual = (Remove-ManLeftovers) }
  # --- Scenario B: interrupt -> reinstall -> Start Menu Uninstall shortcut (real user path) ---
  Log 'Scenario B: interrupt -> reinstall -> Start Menu Uninstall shortcut'
  $B = Invoke-InterruptReinstall 'B'
  $res.steps['B_interrupted'] = $B.interrupted; $res.steps['B_reinstall'] = $B.reinstall
  $res.steps['B_startmenu_real_path'] = Run-StartMenuUninstall 'B-startmenu' $UninstallWaitSec
  $res.steps['B_leftovers_after_startmenu'] = @{ residual = (Get-Residual) }
  $res.steps['B_cleanup'] = @{ residual = (Remove-ManLeftovers) }
  $res.final = Get-Residual
} catch { $res.error = [string]$_.Exception.Message; Log ('ERROR: ' + $res.error); try { $res.final = Get-Residual } catch {} }
($res | ConvertTo-Json -Depth 16) | Set-Content -Path (Join-Path $OutDir 'winfi-b04-repro-result.json') -Encoding UTF8
Log ('WROTE ' + (Join-Path $OutDir 'winfi-b04-repro-result.json'))
try { Stop-Transcript | Out-Null } catch {}
