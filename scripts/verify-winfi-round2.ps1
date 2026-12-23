# verify-winfi-round2.ps1 -- WinFi round2 automated evidence collection (verify-only; 2026-12-24)
# Runs on a Windows 11 test VM as a NON-admin user. Scenarios: B01 collect, B02/B03 version fixtures,
# B04 interrupted install, D01 rollback-failure (corrupt/missing old asset), E03 entry/LLVM/lld/CRT injection.
# Does NOT write 29/29, does NOT close F-02/F-03, does NOT publish. Fixtures are verify-only (not C+3 archive).
param(
  [string]$FixturesDir = 'C:\Users\man\Desktop\WinFI-R2',
  [string]$OutJson = '',
  [switch]$CollectB01,
  [int]$KillDelayMs = 1200
)
$ErrorActionPreference = 'Continue'
if ([string]::IsNullOrWhiteSpace($OutJson)) { $OutJson = Join-Path $FixturesDir 'winfi-round2-result.json' }
$logPath = Join-Path (Split-Path -Parent $OutJson) 'winfi-round2.log'
try { Start-Transcript -Path $logPath -Force | Out-Null } catch {}
function Log([string]$s) { Write-Host ("[{0}] {1}" -f (Get-Date -Format 'HH:mm:ss'), $s) }
$fx = @{
  C3 = Join-Path $FixturesDir 'ManLang-Setup-C3-0.1.0-x64.exe'
  V11 = Join-Path $FixturesDir 'ManLang-Setup-0.1.1-x64.exe'
  C2 = Join-Path $FixturesDir 'ManLang-Setup-C2-0.1.0-x64.exe'
  C2C = Join-Path $FixturesDir 'ManLang-Setup-C2-CORRUPT-0.1.0-x64.exe'
  Full = Join-Path $FixturesDir 'man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip'
}
function Get-Prefix { Join-Path $env:LOCALAPPDATA 'Programs\Man' }
function Get-ManReg {
  $out = @()
  foreach ($root in @('HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall', 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall')) {
    try {
      Get-ChildItem $root -ErrorAction SilentlyContinue | ForEach-Object {
        $p = Get-ItemProperty $_.PSPath -ErrorAction SilentlyContinue
        if ($p.DisplayName -and ($p.DisplayName -match 'Man Language')) {
          $out += [ordered]@{ key = $_.PSChildName; display = $p.DisplayName; version = $p.DisplayVersion; uninstall = $p.UninstallString }
        }
      }
    } catch {}
  }
  return $out
}
function Get-StartMenuMan {
  $bases = @((Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs'), (Join-Path $env:ProgramData 'Microsoft\Windows\Start Menu\Programs'))
  $out = @()
  foreach ($b in $bases) {
    if (Test-Path $b) {
      Get-ChildItem $b -Recurse -ErrorAction SilentlyContinue | Where-Object { $_.Name -match 'Man Language|^Man ' -or $_.Name -match 'ManLang' } | ForEach-Object { $out += $_.FullName }
    }
  }
  return $out
}
function Get-PathMan {
  $v = [Environment]::GetEnvironmentVariable('Path', 'User')
  if ([string]::IsNullOrEmpty($v)) { return @() }
  return @($v -split ';' | Where-Object { $_ -match 'Programs\\Man\\bin' })
}
function Invoke-Cmd([string]$exe, [string[]]$a, [int]$timeoutSec = 60) {
  try {
    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = $exe; $psi.Arguments = ($a | ForEach-Object { if ($_ -match '\s') { '"' + $_ + '"' } else { $_ } }) -join ' '
    $psi.UseShellExecute = $false; $psi.RedirectStandardOutput = $true; $psi.RedirectStandardError = $true; $psi.CreateNoWindow = $true
    $p = [System.Diagnostics.Process]::Start($psi)
    $so = $p.StandardOutput.ReadToEndAsync(); $se = $p.StandardError.ReadToEndAsync()
    if (-not $p.WaitForExit($timeoutSec * 1000)) { try { $p.Kill() } catch {}; return [ordered]@{ exit = -999; out = ''; err = 'TIMEOUT' } }
    return [ordered]@{ exit = $p.ExitCode; out = $so.Result; err = $se.Result }
  } catch { return [ordered]@{ exit = -998; out = ''; err = [string]$_.Exception.Message } }
}
function Invoke-Silent([string]$exe, [int]$timeoutSec = 240, [string]$extraLog = '') {
  if (-not (Test-Path $exe)) { return [ordered]@{ exit = -404; err = 'missing:' + $exe } }
  $a = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-')
  if ($extraLog) { $a += ('/LOG=' + $extraLog) }
  try {
    $p = Start-Process -FilePath $exe -ArgumentList $a -PassThru
    if (-not $p.WaitForExit($timeoutSec * 1000)) { try { Stop-Process -Id $p.Id -Force } catch {}; return [ordered]@{ exit = -999; err = 'TIMEOUT' } }
    return [ordered]@{ exit = $p.ExitCode; err = '' }
  } catch { return [ordered]@{ exit = -998; err = [string]$_.Exception.Message } }
}
function Snap {
  $P = Get-Prefix; $L = Join-Path $P 'bin\lanc.exe'; $M = Join-Path $P 'install-manifest.json'
  $s = [ordered]@{
    prefix = (Test-Path $P); lanc = (Test-Path $L); manifest = (Test-Path $M); unins = (Test-Path (Join-Path $P 'unins000.exe'))
    manifestVersion = $null; version = $null; doctor = $null; startmenu = @(Get-StartMenuMan); uninstallReg = @(Get-ManReg); pathMan = @(Get-PathMan)
  }
  if (Test-Path $M) { try { $s.manifestVersion = (Get-Content $M -Raw | ConvertFrom-Json).version } catch {} }
  if (Test-Path $L) {
    $v = Invoke-Cmd $L @('--version') 30; $s.version = @{ exit = $v.exit; out = ($v.out.Trim() -replace '\r?\n', ' | ') }
    $d = Invoke-Cmd $L @('doctor') 60; $s.doctor = @{ exit = $d.exit; summary = (($d.out -split '\r?\n' | Where-Object { $_ -match 'errors|warnings' } | Select-Object -Last 1) -replace '\s+', ' ') }
  }
  return $s
}
function Uninstall-Product {
  $P = Get-Prefix; $u = Join-Path $P 'unins000.exe'
  if (-not (Test-Path $u)) { Log 'uninstall: no unins000.exe'; return [ordered]@{ ran = $false } }
  try { $p = Start-Process -FilePath $u -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART') -PassThru; $ok = $p.WaitForExit(180000); return [ordered]@{ ran = $true; exit = $(if ($ok) { $p.ExitCode } else { -999 }) } } catch { return [ordered]@{ ran = $true; exit = -998; err = [string]$_.Exception.Message } }
}
function Clean-Baseline {
  Log 'clean baseline: uninstalling previous Man if any'
  for ($i = 0; $i -lt 3; $i++) { if (Test-Path (Join-Path (Get-Prefix) 'unins000.exe')) { [void](Uninstall-Product); Start-Sleep -Seconds 2 } else { break } }
  $P = Get-Prefix
  if (Test-Path $P) {
    $bk = Join-Path (Split-Path -Parent $P) ('Man-prev-' + (Get-Date -Format 'HHmmss'))
    try { Move-Item $P $bk -Force; Log ('baseline: moved leftover prefix to ' + $bk) } catch { Log ('baseline: leftover prefix could not be moved: ' + $_.Exception.Message) }
  }
  $regs = @(Get-ManReg)
  if ($regs.Count -gt 0) { Log ('WARN baseline: leftover Man uninstall reg entries: ' + $regs.Count) }
}
function Run-Build([string]$lanc, [string]$tag) {
  $w = Join-Path $env:TEMP ('winfi-r2-hello-' + $tag); if (Test-Path $w) { Remove-Item $w -Recurse -Force -ErrorAction SilentlyContinue }; New-Item -ItemType Directory -Path $w -Force | Out-Null
  $o = [ordered]@{ new = $null; check = $null; build = $null; out = '' }
  Push-Location $w
  try {
    $r = Invoke-Cmd $lanc @('new', 'hello') 60; $o.new = @{ exit = $r.exit; out = (($r.out + $r.err).Trim() -replace '\r?\n', ' | ') }
    $h = Join-Path $w 'hello'
    if (Test-Path $h) {
      Push-Location $h
      $c = Invoke-Cmd $lanc @('--check', 'src\main.man') 60; $o.check = @{ exit = $c.exit; out = (($c.out + $c.err).Trim() -replace '\r?\n', ' | ') }
      $b = Invoke-Cmd $lanc @('build', 'src\main.man') 120; $o.build = @{ exit = $b.exit; out = (($b.out + $b.err).Trim() -replace '\r?\n', ' | ') }
      Pop-Location
    }
  } finally { Pop-Location }
  return $o
}
if (-not (Test-Path $fx.C3)) { Write-Host ('FATAL: fixtures missing: ' + $fx.C3); exit 2 }
$result = [ordered]@{
  schema = 'man-winfi-round2/1'; generated_at = (Get-Date).ToString('o'); operator = 'lead/user (Win11 VM)'
  fixtures = @{}
  env = [ordered]@{ whoami = (& whoami 2>$null | Out-String).Trim(); os = [System.Environment]::OSVersion.VersionString; host = $env:COMPUTERNAME; admin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator) }
  steps = [ordered]@{}
}
foreach ($k in $fx.Keys) { if (Test-Path $fx[$k]) { $result.fixtures[$k] = @{ path = $fx[$k]; sha256 = (Get-FileHash $fx[$k] -Algorithm SHA256).Hash.ToLower(); bytes = (Get-Item $fx[$k]).Length } } }
if ($CollectB01) {
  Log 'CollectB01: state only (no install/uninstall)'
  $result.steps['B01_collect'] = Snap
  $result.final = Snap
  ($result | ConvertTo-Json -Depth 10) | Set-Content -Path $OutJson -Encoding UTF8
  Log ('WROTE ' + $OutJson); try { Stop-Transcript | Out-Null } catch {}; exit 0
}
try {
  $result.baseline = Snap; Log 'baseline captured'
  Clean-Baseline; $result.steps['clean_before'] = Snap
  # ---------------- B02/B03: 0.1.0 -> 0.1.1 -> 0.1.0 ----------------
  Log 'B02: install C3 0.1.0 -> 0.1.1 fixture'
  $result.steps['B02_install_010'] = @{ run = (Invoke-Silent $fx.C3); snap = (Snap) }
  $result.steps['B02_install_011'] = @{ run = (Invoke-Silent $fx.V11); snap = (Snap) }
  Log 'B03: downgrade 0.1.1 -> 0.1.0 (C3)'
  $result.steps['B03_install_010'] = @{ run = (Invoke-Silent $fx.C3); snap = (Snap) }
  $result.steps['B03_uninstall'] = @{ run = (Uninstall-Product); snap = (Snap) }
  # ---------------- B04: interrupted install ----------------
  Log 'B04: start C3 silent then kill mid-install'
  $p = Start-Process -FilePath $fx.C3 -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-') -PassThru
  Start-Sleep -Milliseconds $KillDelayMs
  $killed = @()
  Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -match 'ManLang-Setup-C3|^is-' } | ForEach-Object { $killed += ($_.ProcessName + ':' + $_.Id); try { Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue } catch {} }
  Start-Sleep -Seconds 2
  $alive = ($null -ne (Get-Process -Id $p.Id -ErrorAction SilentlyContinue))
  $result.steps['B04_interrupted'] = @{ killed = $killed; setupStillAlive = $alive; snap = (Snap) }
  Log 'B04: reinstall C3 to recover'
  $result.steps['B04_reinstall'] = @{ run = (Invoke-Silent $fx.C3); snap = (Snap) }
  $result.steps['B04_uninstall'] = @{ run = (Uninstall-Product); snap = (Snap) }
  # ---------------- D01: rollback failure (corrupt / missing old asset) ----------------
  Log 'D01: install C3; corrupt C2 attempt; missing; valid C2 rollback; C3 re-upgrade'
  $result.steps['D01_install_C3'] = @{ run = (Invoke-Silent $fx.C3); snap = (Snap) }
  $corruptRun = $null
  try { $cp = Start-Process -FilePath $fx.C2C -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-') -PassThru; $okc = $cp.WaitForExit(30000); $corruptRun = @{ launched = $true; exited = $okc; exit = $(if ($okc) { $cp.ExitCode } else { -999 }) } } catch { $corruptRun = @{ launched = $false; err = [string]$_.Exception.Message } }
  $result.steps['D01_corrupt_old'] = @{ run = $corruptRun; snap = (Snap) }
  $missingPath = Join-Path $FixturesDir 'ManLang-Setup-C2-MISSING-x64.exe'
  $result.steps['D01_missing_old'] = @{ path = $missingPath; exists = (Test-Path $missingPath); note = 'missing old asset: nothing to execute; C3 install must remain intact'; snap = (Snap) }
  $result.steps['D01_valid_C2_rollback'] = @{ run = (Invoke-Silent $fx.C2); snap = (Snap) }
  $result.steps['D01_C3_upgrade'] = @{ run = (Invoke-Silent $fx.C3); snap = (Snap) }
  $result.steps['D01_uninstall'] = @{ run = (Uninstall-Product); snap = (Snap) }
  # ---------------- E03-Windows injections ----------------
  Log 'E03-Windows: install C3 then inject entry/LLVM/lld/CRT'
  $result.steps['E03_install'] = @{ run = (Invoke-Silent $fx.C3); snap = (Snap) }
  $P = Get-Prefix; $L = Join-Path $P 'bin\lanc.exe'; $LLVM = Join-Path $P 'lib\man\llvm'; $BIN = Join-Path $LLVM 'bin'; $CRT = Join-Path $P 'lib\man\msvc\lib\x64\ucrt'
  $dlls = @(); if (Test-Path $P) { $dlls = @(Get-ChildItem $P -Recurse -Filter '*.dll' -ErrorAction SilentlyContinue | ForEach-Object { $_.FullName }) }
  $result.steps['E03_dll_inventory'] = @{ dllCount = $dlls.Count; dlls = $dlls; note = 'full zip uses static CRT; no product-owned DLLs expected -> DLL-missing injection not applicable; replaced by CRT lib / LLVM / lld / entry injections' }
  # E03A: corrupt lanc.exe
  $bak = $L + '.bak'; $e = [ordered]@{}
  try { if (Test-Path $L) { Copy-Item $L $bak -Force; [IO.File]::WriteAllText($L, 'BROKEN'); $e.version = (Invoke-Cmd $L @('--version') 30); $e.doctor = (Invoke-Cmd $L @('doctor') 30) } } finally { if (Test-Path $bak) { Copy-Item $bak $L -Force; Remove-Item $bak -Force -ErrorAction SilentlyContinue } }
  $e.restored = Snap; $result.steps['E03A_entry_corrupt'] = $e
  # E03B: missing clang.exe
  $e = [ordered]@{}; $cb = Join-Path $BIN 'clang.exe'; $cbk = $cb + '.bak'
  try { if (Test-Path $cb) { Move-Item $cb $cbk -Force }; $e.version = (Invoke-Cmd $L @('--version') 30); $e.doctor = (Invoke-Cmd $L @('doctor') 60); $e.build = (Run-Build $L 'e03b') } finally { if (Test-Path $cbk) { Move-Item $cbk $cb -Force } }
  $e.restored = Snap; $result.steps['E03B_missing_clang'] = $e
  # E03C: missing ld.lld.exe
  $e = [ordered]@{}; $lb = Join-Path $BIN 'ld.lld.exe'; $lbk = $lb + '.bak'
  try { if (Test-Path $lb) { Move-Item $lb $lbk -Force }; $e.build = (Run-Build $L 'e03c') } finally { if (Test-Path $lbk) { Move-Item $lbk $lb -Force } }
  $e.restored = Snap; $result.steps['E03C_missing_ldlld'] = $e
  # E03C2: missing lld-link.exe
  $e = [ordered]@{}; $lk = Join-Path $BIN 'lld-link.exe'; $lkk = $lk + '.bak'
  try { if (Test-Path $lk) { Move-Item $lk $lkk -Force }; $e.build = (Run-Build $L 'e03c2') } finally { if (Test-Path $lkk) { Move-Item $lkk $lk -Force } }
  $e.restored = Snap; $result.steps['E03C2_missing_lldlink'] = $e
  # E03D: missing LLVM dir
  $e = [ordered]@{}; $db = $LLVM + '.bak'
  try { if (Test-Path $LLVM) { Move-Item $LLVM $db -Force }; $e.version = (Invoke-Cmd $L @('--version') 30); $e.doctor = (Invoke-Cmd $L @('doctor') 60); $e.build = (Run-Build $L 'e03d') } finally { if (Test-Path $db) { Move-Item $db $LLVM -Force } }
  $e.restored = Snap; $result.steps['E03D_missing_llvm_dir'] = $e
  # E03E: missing CRT lib ucrt.lib
  $e = [ordered]@{}; $ul = Join-Path $CRT 'ucrt.lib'; $ulk = $ul + '.bak'
  try { if (Test-Path $ul) { Move-Item $ul $ulk -Force }; $e.build = (Run-Build $L 'e03e') } finally { if (Test-Path $ulk) { Move-Item $ulk $ul -Force } }
  $e.restored = Snap; $result.steps['E03E_missing_ucrt_lib'] = $e
  # E03F: missing libvcruntime.lib
  $e = [ordered]@{}; $vl = Join-Path $P 'lib\man\msvc\lib\x64\msvc\libvcruntime.lib'; $vlk = $vl + '.bak'
  try { if (Test-Path $vl) { Move-Item $vl $vlk -Force }; $e.build = (Run-Build $L 'e03f') } finally { if (Test-Path $vlk) { Move-Item $vlk $vl -Force } }
  $e.restored = Snap; $result.steps['E03F_missing_libvcruntime'] = $e
  $result.steps['E03_uninstall'] = @{ run = (Uninstall-Product); snap = (Snap) }
  $result.final = Snap
  Log 'all automated scenarios done'
} catch {
  $result.error = [string]$_.Exception.Message; Log ('ERROR: ' + $result.error)
  try { $result.final = Snap } catch {}
}
($result | ConvertTo-Json -Depth 12) | Set-Content -Path $OutJson -Encoding UTF8
Log ('WROTE ' + $OutJson)
try { Stop-Transcript | Out-Null } catch {}
