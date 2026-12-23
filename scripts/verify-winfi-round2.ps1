# verify-winfi-round2.ps1 v2 -- WinFi round2 automated evidence collection (verify-only; 2026-12-24)
# Runs on Windows 11 test VM. Scenarios: B02/B03 version fixtures, B04 interrupted install, D01 rollback-failure,
# E03-Windows entry/LLVM/lld/lld-link/CRT injection, B01 state collect (-CollectB01).
# v2 fixes found in run1 raw review: (1) explicit WorkingDirectory for child processes (lanc new/build);
# (2) uninstaller async wait + residual poll; (3) clean baseline before each group; (4) E03 baseline build + doctor fails;
# (5) work around leftover hello/. Does NOT write 29/29, does NOT close F-02/F-03, does NOT publish.
param(
  [string]$FixturesDir = 'C:\Users\man\Desktop\WinFI-R2',
  [string]$OutJson = '',
  [switch]$CollectB01,
  [int]$KillDelayMs = 1200,
  [int]$UninstallWaitSec = 90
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
function Get-Residual {
  $P = Get-Prefix
  return [ordered]@{ prefix = (Test-Path $P); unins = (Test-Path (Join-Path $P 'unins000.exe')); pathMan = @(Get-PathMan); menu = @(Get-StartMenuMan); reg = @(Get-ManReg) }
}
function Invoke-Cmd([string]$exe, [string[]]$a, [int]$timeoutSec = 60, [string]$wd = '') {
  try {
    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = $exe; $psi.Arguments = ($a | ForEach-Object { if ($_ -match '\s') { '"' + $_ + '"' } else { $_ } }) -join ' '
    $psi.UseShellExecute = $false; $psi.RedirectStandardOutput = $true; $psi.RedirectStandardError = $true; $psi.CreateNoWindow = $true
    if ($wd) { $psi.WorkingDirectory = $wd }
    $p = [System.Diagnostics.Process]::Start($psi)
    $so = $p.StandardOutput.ReadToEndAsync(); $se = $p.StandardError.ReadToEndAsync()
    if (-not $p.WaitForExit($timeoutSec * 1000)) { try { $p.Kill() } catch {}; return [ordered]@{ exit = -999; out = ''; err = 'TIMEOUT'; wd = $wd } }
    return [ordered]@{ exit = $p.ExitCode; out = $so.Result; err = $se.Result; wd = $wd }
  } catch { return [ordered]@{ exit = -998; out = ''; err = [string]$_.Exception.Message; wd = $wd } }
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
    $d = Invoke-Cmd $L @('doctor') 60
    $s.doctor = @{ exit = $d.exit; summary = (($d.out -split '\r?\n' | Where-Object { $_ -match 'errors|warnings' } | Select-Object -Last 1) -replace '\s+', ' '); fails = @(($d.out -split '\r?\n' | Where-Object { $_ -match '\[FAIL\]' }) | ForEach-Object { ($_ -replace '\s+', ' ').Trim() }) }
  }
  return $s
}
function Uninstall-Product {
  $P = Get-Prefix; $u = Join-Path $P 'unins000.exe'
  if (-not (Test-Path $u)) { Log 'uninstall: no unins000.exe'; return [ordered]@{ ran = $false; residual = (Get-Residual) } }
  $exit = -998
  try { $p = Start-Process -FilePath $u -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART') -PassThru; $ok = $p.WaitForExit(180000); $exit = $(if ($ok) { $p.ExitCode } else { -999 }) } catch { return [ordered]@{ ran = $true; exit = -998; err = [string]$_.Exception.Message; residual = (Get-Residual) } }
  $t = 0
  while ($t -lt $UninstallWaitSec) {
    $res = Get-Residual
    if (-not ($res.prefix -or $res.unins -or ($res.pathMan.Count -gt 0) -or ($res.menu.Count -gt 0) -or ($res.reg.Count -gt 0))) { break }
    Start-Sleep -Seconds 1; $t++
  }
  $res = Get-Residual
  Log ("uninstall: exit=$exit waited=${t}s residual prefix=$($res.prefix) unins=$($res.unins) menu=$($res.menu.Count) reg=$($res.reg.Count) path=$($res.pathMan.Count)")
  return [ordered]@{ ran = $true; exit = $exit; waited_s = $t; residual = $res }
}
function Clean-Baseline {
  Log 'clean baseline: uninstalling previous Man if any'
  for ($i = 0; $i -lt 2; $i++) {
    if (Test-Path (Join-Path (Get-Prefix) 'unins000.exe')) { $r = Uninstall-Product; Start-Sleep -Seconds 2 } else { break }
  }
  $P = Get-Prefix
  if (Test-Path $P) {
    $bk = Join-Path (Split-Path -Parent $P) ('Man-prev-' + (Get-Date -Format 'HHmmss'))
    try { Move-Item $P $bk -Force; Log ('baseline: moved leftover prefix to ' + $bk) } catch { Log ('baseline: leftover prefix could not be moved: ' + $_.Exception.Message) }
  }
  $h = Join-Path $FixturesDir 'hello'
  if (Test-Path $h) {
    $hb = Join-Path (Split-Path -Parent $OutJson) ('hello-leftover-' + (Get-Date -Format 'HHmmss'))
    try { Move-Item $h $hb -Force; Log ('baseline: moved leftover hello to ' + $hb) } catch { Log ('baseline: leftover hello could not be moved: ' + $_.Exception.Message) }
  }
  $regs = @(Get-ManReg)
  if ($regs.Count -gt 0) { Log ('WARN baseline: leftover Man uninstall reg entries: ' + $regs.Count) }
  return (Get-Residual)
}
function Run-Build([string]$lanc, [string]$tag) {
  $w = Join-Path $env:TEMP ('winfi-r2-build-' + $tag)
  if (Test-Path $w) { Remove-Item $w -Recurse -Force -ErrorAction SilentlyContinue }
  New-Item -ItemType Directory -Path $w -Force | Out-Null
  $o = [ordered]@{ dir = $w; new = $null; check = $null; build = $null; projectDir = $null }
  try {
    $r = Invoke-Cmd $lanc @('new', 'hello') 60 $w
    $o.new = @{ exit = $r.exit; out = (($r.out + $r.err).Trim() -replace '\r?\n', ' | ') }
    $h = Join-Path $w 'hello'; $o.projectDir = $h
    if (Test-Path $h) {
      $c = Invoke-Cmd $lanc @('--check', 'src\main.man') 60 $h
      $o.check = @{ exit = $c.exit; out = (($c.out + $c.err).Trim() -replace '\r?\n', ' | ') }
      $b = Invoke-Cmd $lanc @('build') 120 $h
      $o.build = @{ exit = $b.exit; out = (($b.out + $b.err).Trim() -replace '\r?\n', ' | ') }
    }
  } finally {
    # keep evidence only; remove temp build tree to avoid residue
    try { if (Test-Path $w) { Remove-Item $w -Recurse -Force -ErrorAction SilentlyContinue } } catch {}
  }
  return $o
}
if (-not (Test-Path $fx.C3)) { Write-Host ('FATAL: fixtures missing: ' + $fx.C3); exit 2 }
$result = [ordered]@{
  schema = 'man-winfi-round2/v2'; generated_at = (Get-Date).ToString('o'); operator = 'lead/user (Win11 VM)'
  fixtures = @{}; limitations = @()
  env = [ordered]@{ whoami = (& whoami 2>$null | Out-String).Trim(); os = [System.Environment]::OSVersion.VersionString; host = $env:COMPUTERNAME; admin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator) }
  steps = [ordered]@{}
}
foreach ($k in $fx.Keys) { if (Test-Path $fx[$k]) { $result.fixtures[$k] = @{ path = $fx[$k]; sha256 = (Get-FileHash $fx[$k] -Algorithm SHA256).Hash.ToLower(); bytes = (Get-Item $fx[$k]).Length } } }
$result.limitations += '0.1.1 fixture = same E4 payload, installer version 0.1.1 only (verify-only; not C+3 archive/release)'
$result.limitations += 'run context: if env.admin=true (elevated token), B01 non-admin/UAC is NOT validated by this run; B01 uses manual non-admin double-click + -CollectB01'
$result.limitations += 'B04 = silent install force-kill (not power-loss / snapshot revert); partial prefix may remain until reinstall'
$result.limitations += 'full zip uses static CRT: no product-owned DLLs; DLL-missing injection not applicable; CRT lib/LLVM/lld/entry used instead'
if ($CollectB01) {
  Log 'CollectB01: state only (no install/uninstall)'
  $result.steps['B01_collect'] = Snap
  $result.final = Snap
  ($result | ConvertTo-Json -Depth 12) | Set-Content -Path $OutJson -Encoding UTF8
  Log ('WROTE ' + $OutJson); try { Stop-Transcript | Out-Null } catch {}; exit 0
}
try {
  $result.baseline = Snap; Log 'baseline captured'
  $result.steps['clean_before'] = @{ residual = (Clean-Baseline); snap = (Snap) }
  # ---------------- B02/B03: 0.1.0 -> 0.1.1 -> 0.1.0 ----------------
  Log 'B02: install C3 0.1.0 -> 0.1.1 fixture'
  $result.steps['B02_install_010'] = @{ run = (Invoke-Silent $fx.C3); snap = (Snap) }
  $result.steps['B02_install_011'] = @{ run = (Invoke-Silent $fx.V11); snap = (Snap) }
  Log 'B03: downgrade 0.1.1 -> 0.1.0 (C3)'
  $result.steps['B03_install_010'] = @{ run = (Invoke-Silent $fx.C3); snap = (Snap) }
  $result.steps['B03_uninstall'] = @{ run = (Uninstall-Product); snap = (Snap) }
  # ---------------- B04: interrupted install ----------------
  Log 'B04: clean baseline, start C3 silent then kill mid-install'
  $result.steps['B04_clean'] = @{ residual = (Clean-Baseline); snap = (Snap) }
  $p = Start-Process -FilePath $fx.C3 -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-') -PassThru
  Start-Sleep -Milliseconds $KillDelayMs
  $killed = @()
  Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -match 'ManLang-Setup-C3|^is-|^_iu' } | ForEach-Object { $killed += ($_.ProcessName + ':' + $_.Id); try { Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue } catch {} }
  Start-Sleep -Seconds 2
  $alive = ($null -ne (Get-Process -Id $p.Id -ErrorAction SilentlyContinue))
  $result.steps['B04_interrupted'] = @{ killed = $killed; setupStillAlive = $alive; snap = (Snap) }
  Log 'B04: reinstall C3 to recover'
  $result.steps['B04_reinstall'] = @{ run = (Invoke-Silent $fx.C3); snap = (Snap) }
  $result.steps['B04_uninstall'] = @{ run = (Uninstall-Product); snap = (Snap) }
  # ---------------- D01: rollback failure (corrupt / missing old asset) ----------------
  Log 'D01: clean baseline, install C3; corrupt C2 attempt; missing; valid C2 rollback; C3 re-upgrade'
  $result.steps['D01_clean'] = @{ residual = (Clean-Baseline); snap = (Snap) }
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
  Log 'E03-Windows: clean baseline, install C3, baseline build, then inject entry/LLVM/lld/lld-link/CRT'
  $result.steps['E03_clean'] = @{ residual = (Clean-Baseline); snap = (Snap) }
  $result.steps['E03_install'] = @{ run = (Invoke-Silent $fx.C3); snap = (Snap) }
  $P = Get-Prefix; $L = Join-Path $P 'bin\lanc.exe'; $LLVM = Join-Path $P 'lib\man\llvm'; $BIN = Join-Path $LLVM 'bin'; $CRT = Join-Path $P 'lib\man\msvc\lib\x64\ucrt'
  $dlls = @(); if (Test-Path $P) { $dlls = @(Get-ChildItem $P -Recurse -Filter '*.dll' -ErrorAction SilentlyContinue | ForEach-Object { $_.FullName }) }
  $result.steps['E03_dll_inventory'] = @{ dllCount = $dlls.Count; dlls = $dlls; note = 'full zip uses static CRT; no product-owned DLLs expected -> DLL-missing injection not applicable; replaced by CRT lib / LLVM / lld / lld-link / entry injections' }
  $result.steps['E03_baseline_build'] = Run-Build $L 'baseline'
  $e = [ordered]@{}
  try { if (Test-Path $L) { $bak = $L + '.bak'; Copy-Item $L $bak -Force; [IO.File]::WriteAllText($L, 'BROKEN'); $e.version = (Invoke-Cmd $L @('--version') 30); $e.doctor = (Invoke-Cmd $L @('doctor') 30) } } finally { if (Test-Path ($L + '.bak')) { Copy-Item ($L + '.bak') $L -Force; Remove-Item ($L + '.bak') -Force -ErrorAction SilentlyContinue } }
  $e.restored = Snap; $result.steps['E03A_entry_corrupt'] = $e
  $e = [ordered]@{}; $cb = Join-Path $BIN 'clang.exe'; $cbk = $cb + '.bak'
  try { if (Test-Path $cb) { Move-Item $cb $cbk -Force }; $e.moved = (Test-Path $cbk); $e.version = (Invoke-Cmd $L @('--version') 30); $e.doctor = (Invoke-Cmd $L @('doctor') 60); $e.build = (Run-Build $L 'e03b') } finally { if (Test-Path $cbk) { Move-Item $cbk $cb -Force } }
  $e.restored = Snap; $result.steps['E03B_missing_clang'] = $e
  $e = [ordered]@{}; $lb = Join-Path $BIN 'ld.lld.exe'; $lbk = $lb + '.bak'
  try { if (Test-Path $lb) { Move-Item $lb $lbk -Force }; $e.moved = (Test-Path $lbk); $e.build = (Run-Build $L 'e03c') } finally { if (Test-Path $lbk) { Move-Item $lbk $lb -Force } }
  $e.restored = Snap; $result.steps['E03C_missing_ldlld'] = $e
  $e = [ordered]@{}; $lk = Join-Path $BIN 'lld-link.exe'; $lkk = $lk + '.bak'
  try { if (Test-Path $lk) { Move-Item $lk $lkk -Force }; $e.moved = (Test-Path $lkk); $e.build = (Run-Build $L 'e03c2') } finally { if (Test-Path $lkk) { Move-Item $lkk $lk -Force } }
  $e.restored = Snap; $result.steps['E03C2_missing_lldlink'] = $e
  $e = [ordered]@{}; $db = $LLVM + '.bak'
  try { if (Test-Path $LLVM) { Move-Item $LLVM $db -Force }; $e.moved = (Test-Path $db); $e.version = (Invoke-Cmd $L @('--version') 30); $e.doctor = (Invoke-Cmd $L @('doctor') 60); $e.build = (Run-Build $L 'e03d') } finally { if (Test-Path $db) { Move-Item $db $LLVM -Force } }
  $e.restored = Snap; $result.steps['E03D_missing_llvm_dir'] = $e
  $e = [ordered]@{}; $ul = Join-Path $CRT 'ucrt.lib'; $ulk = $ul + '.bak'
  try { if (Test-Path $ul) { Move-Item $ul $ulk -Force }; $e.moved = (Test-Path $ulk); $e.build = (Run-Build $L 'e03e') } finally { if (Test-Path $ulk) { Move-Item $ulk $ul -Force } }
  $e.restored = Snap; $result.steps['E03E_missing_ucrt_lib'] = $e
  $e = [ordered]@{}; $vl = Join-Path $P 'lib\man\msvc\lib\x64\msvc\libvcruntime.lib'; $vlk = $vl + '.bak'
  try { if (Test-Path $vl) { Move-Item $vl $vlk -Force }; $e.moved = (Test-Path $vlk); $e.build = (Run-Build $L 'e03f') } finally { if (Test-Path $vlk) { Move-Item $vlk $vl -Force } }
  $e.restored = Snap; $result.steps['E03F_missing_libvcruntime'] = $e
  $result.steps['E03_uninstall'] = @{ run = (Uninstall-Product); snap = (Snap) }
  $result.final = Snap
  Log 'all automated scenarios done'
} catch {
  $result.error = [string]$_.Exception.Message; Log ('ERROR: ' + $result.error)
  try { $result.final = Snap } catch {}
}
($result | ConvertTo-Json -Depth 14) | Set-Content -Path $OutJson -Encoding UTF8
Log ('WROTE ' + $OutJson)
try { Stop-Transcript | Out-Null } catch {}
