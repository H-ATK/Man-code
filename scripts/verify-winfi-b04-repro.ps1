# verify-winfi-b04-repro.ps1 v3 -- B04 targeted repro (verify-only; 2026-12-24; P19c-corrected; hang-safe)
# v2 hang post-mortem: Start-Process on the Start Menu .lnk launched the uninstaller interactively (no /VERYSILENT)
#   in the PS Direct session; no visible dialog; WaitForExit + locked-file cleanup could hang; results were end-only.
# v3: (a) NEVER execute .lnk/UI; read shortcut target+args and run target with /VERYSILENT (note: interactive click not done);
#     (b) hard timeouts on every process (kill on timeout, record, continue); (c) incremental progress.log + partial JSON after
#     every step; (d) auto-clean Man leftovers at start (test VM); (e) global budget <= ~5min; (f) enumerate unins*.exe/.dat,
#     registry UninstallString, Start Menu shortcut target; stale unins000 control; real paths: registry target + shortcut target.
# Does NOT write 29/29; does NOT close B04/F-02/F-03; does NOT publish.
param(
  [string]$FixturesDir = 'C:\Users\man\Desktop\WinFI-R2V2',
  [string]$OutDir = '',
  [int]$LateKillExtraMs = 100,
  [int]$PollUninsSec = 20,
  [int]$StaleWaitSec = 8,
  [int]$UninstallWaitSec = 25,
  [int]$InstallTimeoutSec = 90,
  [int]$MaxSeconds = 280,
  [switch]$NoAutoClean
)
$ErrorActionPreference = 'Continue'
if ([string]::IsNullOrWhiteSpace($OutDir)) { $OutDir = Join-Path $FixturesDir 'b04-repro' }
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$Progress = Join-Path $OutDir 'progress.log'; Remove-Item $Progress -Force -ErrorAction SilentlyContinue
$Partial = Join-Path $OutDir 'winfi-b04-repro-result.partial.json'
$Final = Join-Path $OutDir 'winfi-b04-repro-result.json'
$T0 = Get-Date
function Log([string]$s) { $line = ("[{0}] {1}" -f (Get-Date -Format 'HH:mm:ss'), $s); Add-Content -Path $Progress -Value $line -Encoding UTF8 -ErrorAction SilentlyContinue; Write-Host $line }
function Elapsed { return [int]((Get-Date) - $T0).TotalSeconds }
function BudgetLeft { return ($MaxSeconds - (Elapsed)) }
function Save-State([string]$phase) {
  try { $res['phase'] = $phase; $res['elapsed_s'] = (Elapsed); ($res | ConvertTo-Json -Depth 16) | Set-Content -Path $Partial -Encoding UTF8 } catch { Log ('partial-save failed: ' + $_.Exception.Message) }
}
$C3 = Join-Path $FixturesDir 'ManLang-Setup-C3-0.1.0-x64.exe'
function Get-Prefix { Join-Path $env:LOCALAPPDATA 'Programs\Man' }
function Kill-ManProcesses {
  $k = @()
  Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -match '^unins\d+$|^ManLang-Setup|^is-|^_iu' } | ForEach-Object { $k += ($_.ProcessName + ':' + $_.Id); try { Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue } catch {} }
  if ($k.Count -gt 0) { Log ('killed Man processes: ' + ($k -join ', ')) }
  return $k
}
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
function Get-FileSha([string]$path) {
  for ($i = 0; $i -lt 4; $i++) {
    try { return [ordered]@{ ok = $true; sha256 = (Get-FileHash -LiteralPath $path -Algorithm SHA256 -ErrorAction Stop).Hash.ToLower(); locked = $false } } catch { Start-Sleep -Milliseconds 200 }
  }
  try {
    $fs = [System.IO.File]::Open($path, 'Open', 'Read', 'ReadWrite')
    try { $sha = [System.Security.Cryptography.SHA256]::Create(); $h = $sha.ComputeHash($fs); return [ordered]@{ ok = $true; sha256 = (([BitConverter]::ToString($h)) -replace '-', '').ToLower(); locked = $false } } finally { if ($fs) { $fs.Dispose() } }
  } catch { return [ordered]@{ ok = $false; sha256 = $null; locked = $true; error = [string]$_.Exception.Message } }
}
function Get-UninsFiles {
  $out = @(); $P = Get-Prefix
  try {
    if (Test-Path -LiteralPath $P) {
      $items = @(Get-ChildItem -LiteralPath $P -Filter 'unins*' -File -ErrorAction SilentlyContinue | Sort-Object Name)
      foreach ($f in $items) {
        try {
          $bytes = $null; try { $bytes = (Get-Item -LiteralPath $f.FullName -ErrorAction Stop).Length } catch {}
          $h = Get-FileSha $f.FullName
          $e = [ordered]@{ name = $f.Name; bytes = $bytes; sha256 = $h.sha256 }
          if (-not $h.ok) { $e['locked'] = $true; $e['error'] = $h.error }
          $out += $e
        } catch { $out += [ordered]@{ name = [string]$f; bytes = $null; sha256 = $null; locked = $true; error = [string]$_.Exception.Message } }
      }
    }
  } catch { Log ('Get-UninsFiles warning (non-fatal): ' + $_.Exception.Message) }
  return $out
}
function Get-Residual {
  $P = Get-Prefix; $r = [ordered]@{ prefix = $false; uninsFiles = @(); pathMan = @(); menu = @(); reg = @() }
  try { $r.prefix = (Test-Path -LiteralPath $P) } catch {}
  try { $r.uninsFiles = @(Get-UninsFiles) } catch { $r.uninsFiles = @() }
  try { $r.pathMan = @(Get-PathMan) } catch { $r.pathMan = @() }
  try { $r.menu = @(Get-StartMenuMan) } catch { $r.menu = @() }
  try { $r.reg = @(Get-ManRegAll) } catch { $r.reg = @() }
  return $r
}
function Invoke-Cmd([string]$exe, [string[]]$a, [int]$timeoutSec = 30) {
  try {
    $psi = New-Object System.Diagnostics.ProcessStartInfo; $psi.FileName = $exe; $psi.Arguments = ($a | ForEach-Object { if ($_ -match '\s') { '"' + $_ + '"' } else { $_ } }) -join ' '; $psi.UseShellExecute = $false; $psi.RedirectStandardOutput = $true; $psi.RedirectStandardError = $true; $psi.CreateNoWindow = $true
    $p = [System.Diagnostics.Process]::Start($psi); $so = $p.StandardOutput.ReadToEndAsync(); $se = $p.StandardError.ReadToEndAsync(); if (-not $p.WaitForExit($timeoutSec * 1000)) { try { $p.Kill() } catch {}; return [ordered]@{ exit = -999; out = ''; err = 'TIMEOUT' } }; return [ordered]@{ exit = $p.ExitCode; out = $so.Result; err = $se.Result }
  } catch { return [ordered]@{ exit = -998; out = ''; err = [string]$_.Exception.Message } }
}
function Wait-Proc($p, [int]$sec) {
  if ($null -eq $p) { return @{ exited = $true; exit = $null; killed = $false } }
  $deadline = (Get-Date).AddSeconds($sec)
  while ((Get-Date) -lt $deadline) { try { if ($p.HasExited) { return @{ exited = $true; exit = $p.ExitCode; killed = $false } } } catch { return @{ exited = $true; exit = $null; killed = $false } }; Start-Sleep -Milliseconds 250 }
  try { Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue } catch {}
  return @{ exited = $false; exit = $null; killed = $true }
}
function Invoke-Silent([string]$exe, [int]$timeoutSec = 90) {
  if (-not (Test-Path $exe)) { return [ordered]@{ exit = -404; err = 'missing:' + $exe; timedOut = $false } }
  try {
    $p = Start-Process -FilePath $exe -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-') -PassThru
    $w = Wait-Proc $p $timeoutSec
    if ($w.killed) { try { Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue } catch {}; Log ("install TIMEOUT ${timeoutSec}s: $exe (killed; continue)"); return [ordered]@{ exit = -999; err = 'TIMEOUT'; timedOut = $true } }
    return [ordered]@{ exit = $w.exit; err = ''; timedOut = $false }
  } catch { return [ordered]@{ exit = -998; err = [string]$_.Exception.Message; timedOut = $false } }
}
function Snap {
  $s = [ordered]@{ prefix = $false; lanc = $false; manifest = $false; manifestVersion = $null; uninsFiles = @(); version = $null; doctor = $null; residual = (Get-Residual) }
  try {
    $P = Get-Prefix; $M = Join-Path $P 'install-manifest.json'; $L = Join-Path $P 'bin\lanc.exe'
    $s.prefix = (Test-Path -LiteralPath $P); $s.lanc = (Test-Path -LiteralPath $L); $s.manifest = (Test-Path -LiteralPath $M)
    if ($s.manifest) { try { $s.manifestVersion = (Get-Content -LiteralPath $M -Raw -ErrorAction Stop | ConvertFrom-Json).version } catch {} }
    try { $s.uninsFiles = @(Get-UninsFiles) } catch {}
    if ($s.lanc) {
      $v = Invoke-Cmd $L @('--version') 20; $s.version = @{ exit = $v.exit; out = ($v.out.Trim() -replace '\r?\n', ' | ') }
      $d = Invoke-Cmd $L @('doctor') 30; $s.doctor = @{ exit = $d.exit; fails = @(($d.out -split '\r?\n' | Where-Object { $_ -match '\[FAIL\]' }) | ForEach-Object { ($_ -replace '\s+', ' ').Trim() }) }
    }
  } catch { Log ('Snap warning (non-fatal): ' + $_.Exception.Message) }
  return $s
}
function Get-RegTarget([string]$us) {
  if ([string]::IsNullOrWhiteSpace($us)) { return $null }
  $m = [regex]::Match($us, '^\s*"([^"]+)"'); if ($m.Success) { return $m.Groups[1].Value }
  return (($us -split '\s+')[0]).Trim()
}
function Run-Uninstaller([string]$exe, [string]$tag, [int]$waitSec, [string]$method = 'direct') {
  $log = Join-Path $OutDir ('unins-' + $tag + '.log')
  if ([string]::IsNullOrWhiteSpace($exe) -or -not (Test-Path $exe)) { Log ("uninstall[$tag] SKIP: exe missing: $exe"); return [ordered]@{ ran = $false; exe = $exe; method = $method; residual = (Get-Residual) } }
  Log ("uninstall[$tag] start ($method): $exe (wait ${waitSec}s)")
  $exit = -998; $timedOut = $false
  try {
    $p = Start-Process -FilePath $exe -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', ('/LOG=' + $log)) -PassThru
    $w = Wait-Proc $p $waitSec
    if ($w.killed) { $timedOut = $true; $exit = -999; Log ("uninstall[$tag] TIMEOUT ${waitSec}s -> kill + continue") } else { $exit = $w.exit }
  } catch { $exit = -998; Log ("uninstall[$tag] EXCEPTION: " + $_.Exception.Message) }
  if ($timedOut) { [void](Kill-ManProcesses) }
  $t = 0
  while ($t -lt 8) { $r = Get-Residual; if (-not ($r.prefix -or ($r.uninsFiles.Count -gt 0) -or ($r.pathMan.Count -gt 0) -or ($r.menu.Count -gt 0) -or ($r.reg.Count -gt 0))) { break }; Start-Sleep -Seconds 1; $t++ }
  $tail = @(); if (Test-Path $log) { $tail = @(Get-Content $log -Encoding UTF8 -ErrorAction SilentlyContinue | Select-Object -Last 20) }
  $resd = Get-Residual
  Log ("uninstall[$tag] done: exit=$exit timedOut=$timedOut waited=${t}s prefix=$($resd.prefix) uninsFiles=$(($resd.uninsFiles | ForEach-Object { $_.name }) -join ',')")
  return [ordered]@{ ran = $true; exe = $exe; method = $method; exit = $exit; timedOut = $timedOut; waited_s = $t; residual = $resd; log = $log; log_exists = (Test-Path $log); log_tail = $tail }
}
function Run-RegistryUninstall([string]$tag, [int]$waitSec) {
  $regs = @(Get-ManRegAll); $r = $regs | Select-Object -First 1
  if (-not $r) { Log ("registry[$tag]: no Man Language uninstall entry"); return [ordered]@{ ran = $false; note = 'no Man Language uninstall registry entry' } }
  $target = Get-RegTarget $r.uninstallString
  $resd = Run-Uninstaller $target $tag $waitSec 'registry-UninstallString-silent'
  $resd['registry'] = $r; $resd['parsedTarget'] = $target
  return $resd
}
function Get-ShortcutInfo([string]$lnk) {
  try { $sh = New-Object -ComObject WScript.Shell; $sc = $sh.CreateShortcut($lnk); return [ordered]@{ path = $lnk; target = $sc.TargetPath; arguments = $sc.Arguments; workingDir = $sc.WorkingDirectory } } catch { return [ordered]@{ path = $lnk; error = [string]$_.Exception.Message } }
}
function Run-StartMenuTarget([string]$tag, [int]$waitSec) {
  $menu = @(Get-StartMenuMan); $lnk = $menu | Where-Object { $_ -match 'Uninstall Man Language\.lnk$' -or $_ -match 'Uninstall.*\.lnk$' } | Select-Object -First 1
  if (-not $lnk) { Log ("startmenu[$tag]: no Uninstall shortcut found"); return [ordered]@{ ran = $false; note = 'no Uninstall shortcut found'; menu = $menu } }
  $info = Get-ShortcutInfo $lnk; Log ("startmenu[$tag]: shortcut=$lnk target=$($info.target) args=$($info.arguments)")
  if (-not $info.target -or -not (Test-Path $info.target)) { return [ordered]@{ ran = $false; shortcut = $info; note = 'shortcut target missing/not readable; interactive .lnk NOT executed (v2 hang lesson); skipped' } }
  # v3: DO NOT execute .lnk/UI; run shortcut target with silent args (record interactive not done)
  $resd = Run-Uninstaller $info.target $tag $waitSec 'shortcut-target-silent'
  $resd['shortcut'] = $info; $resd['interactive_click'] = $false
  $resd['note'] = 'v3 runs shortcut target with /VERYSILENT (no UI wait; avoids v2 hang); interactive Start Menu click NOT performed'
  return $resd
}
function Remove-ManLeftovers {
  try { [void](Kill-ManProcesses) } catch {}
  try {
    $P = Get-Prefix
    if (Test-Path -LiteralPath $P) {
      $moved = $false
      for ($i = 0; $i -lt 4; $i++) {
        $bk = Join-Path (Split-Path -Parent $P) ('Man-b04-leftover-' + (Get-Date -Format 'HHmmss'))
        try { Move-Item -LiteralPath $P -Destination $bk -Force -ErrorAction Stop; Log ('cleanup: moved prefix -> ' + $bk); $moved = $true; break } catch { Log ('cleanup: move prefix attempt ' + ($i + 1) + ' failed: ' + $_.Exception.Message); try { [void](Kill-ManProcesses) } catch {}; Start-Sleep -Seconds 1 }
      }
      if (-not $moved) { Log 'cleanup: WARN prefix not moved (locked); residual recorded' }
    }
  } catch { Log ('cleanup prefix warning: ' + $_.Exception.Message) }
  try { foreach ($root in @('HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall')) { Get-ChildItem $root -ErrorAction SilentlyContinue | ForEach-Object { $p = Get-ItemProperty $_.PSPath -ErrorAction SilentlyContinue; if ($p.DisplayName -and ($p.DisplayName -match 'Man Language')) { Remove-Item $_.PSPath -Recurse -Force -ErrorAction SilentlyContinue; Log ('cleanup: removed reg ' + $_.PSChildName) } } } } catch {}
  try { $menu = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Man Language'; if (Test-Path -LiteralPath $menu) { Remove-Item -LiteralPath $menu -Recurse -Force -ErrorAction SilentlyContinue; Log 'cleanup: removed Start Menu folder' } } catch {}
  try { $v = [Environment]::GetEnvironmentVariable('Path', 'User'); if ($v) { $nv = (@($v -split ';' | Where-Object { $_ -notmatch 'Programs\\Man\\bin' }) -join ';'); [Environment]::SetEnvironmentVariable('Path', $nv, 'User'); Log 'cleanup: filtered PATH' } } catch {}
  return (Get-Residual)
}
function Invoke-InterruptReinstall([string]$tag) {
  Log ("[$tag] install C3 -> wait unins*.exe -> extra wait -> kill")
  $interrupted = @{ sawUninsBeforeKill = $false; killed = @(); setupStillAlive = $false; snap = $null }
  $p = $null
  try {
    $p = Start-Process -FilePath $C3 -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-') -PassThru
    $deadline = (Get-Date).AddSeconds($PollUninsSec)
    while ((Get-Date) -lt $deadline) { try { if ((@(Get-UninsFiles) | Where-Object { $_.name -match '\.exe$' }).Count -gt 0) { $interrupted.sawUninsBeforeKill = $true; break } } catch {}; Start-Sleep -Milliseconds 150 }
    Start-Sleep -Milliseconds $LateKillExtraMs
    $killed = @(); try { Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -match 'ManLang-Setup-C3|^is-|^_iu' } | ForEach-Object { $killed += ($_.ProcessName + ':' + $_.Id); try { Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue } catch {} } } catch {}
    $interrupted.killed = $killed
    Start-Sleep -Seconds 2
    try { $interrupted.setupStillAlive = ($null -ne (Get-Process -Id $p.Id -ErrorAction SilentlyContinue)) } catch {}
    $interrupted.snap = (Snap)
  } catch { Log ("[$tag] interrupt step warning: " + $_.Exception.Message) }
  Log ("[$tag] interrupted: sawUnins=$($interrupted.sawUninsBeforeKill) uninsFiles=$(($interrupted.snap.uninsFiles | ForEach-Object { $_.name }) -join ',') manifest=$($interrupted.snap.manifest) ver=$($interrupted.snap.version.exit)")
  for ($i = 0; $i -lt 10; $i++) { $alive = @(Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -match 'ManLang-Setup-C3|^is-|^_iu|^unins\d+$' }); if ($alive.Count -eq 0) { break }; Start-Sleep -Milliseconds 300 }
  $run = $null; $attempts = 0
  for ($try = 1; $try -le 2; $try++) {
    $attempts = $try
    Log ("[$tag] reinstall C3 (attempt $try)")
    try { [void](Kill-ManProcesses) } catch {}
    Start-Sleep -Milliseconds 400
    $run = Invoke-Silent $C3 $InstallTimeoutSec
    if ($run.exit -eq 0) { break }
    Log ("[$tag] reinstall attempt $try exit=$($run.exit) timedOut=$($run.timedOut); kill/wait and retry")
    Start-Sleep -Seconds 2
  }
  Start-Sleep -Milliseconds 500
  $reinstall = @{ run = $run; attempts = $attempts; snap = (Snap); registry = @(Get-ManRegAll); menu = @(Get-StartMenuMan) }
  Log ("[$tag] reinstalled: exit=$($run.exit) attempts=$attempts uninsFiles=$(($reinstall.snap.uninsFiles | ForEach-Object { $_.name }) -join ',') reg=$(($reinstall.registry | ForEach-Object { $_.uninstallString }) -join ';')")
  return @{ interrupted = $interrupted; reinstall = $reinstall }
}
$res = [ordered]@{
  schema = 'man-winfi-b04-repro/v3.1'; generated_at = (Get-Date).ToString('o')
  p19c_correction = 'B04: interrupted install leaves stale unins000; reinstall creates unins001 + registry UninstallString->unins001; old scripts hardcoded unins000 (stale path); v3 tests registry target + shortcut target (silent), stale control, enumerates unins*'
  v2_hang_note = 'ACTUAL v2 hang (partial logs recovered): after [B] reinstall C3, Get-UninsFiles called Get-FileHash on locked unins001.dat (being used by another process) -> null .Hash -> terminating errors -> catch null-method error at 08:51:40; end-only output; not the .lnk. v3.1: Get-FileSha safe (retries + FileShare.ReadWrite + null/locked, never throws); Get-UninsFiles/Get-Residual/Snap/cleanup never throw; reinstall retry + Kill-ManProcesses/wait; no .lnk/UI (shortcut target silent); hard timeouts; incremental progress.log + partial JSON; auto-clean; budget.'
  env = [ordered]@{ whoami = (& whoami 2>$null | Out-String).Trim(); admin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator); host = $env:COMPUTERNAME }
  fixtures = @{}; steps = [ordered]@{}; notes = @(
    'v3 shortcut path = shortcut target run with /VERYSILENT (interactive click NOT done; avoids v2 hang)',
    'D01_clean in earlier v2 was NOT fresh (ran stale unins000 then moved prefix); D01 fresh install+uninstall then exit0/clean',
    'P19c: real user path = registry UninstallString (unins001 after reinstall) or Start Menu Uninstall shortcut target',
    'B04 remains PARTIAL + FI-FIND-05 candidate P2 (P1 if real path fails or residual unins* after real uninstall); IR-41 [P2] candidate; P0 not applicable',
    'auto-clean at start moves any leftover prefix and removes Man reg/Start Menu/PATH entries on this test VM'
  )
  budget_s = $MaxSeconds
}
try {
  $base = Get-Residual; Log ('baseline-before: ' + ($base | ConvertTo-Json -Compress -Depth 6))
  if (-not (Test-Path $C3)) { throw ('fixtures missing: ' + $C3) }
  $res.fixtures['C3'] = @{ sha256 = (Get-FileHash $C3 -Algorithm SHA256).Hash.ToLower(); bytes = (Get-Item $C3).Length }
  if (-not $NoAutoClean) {
    Log 'pre-clean Man leftovers'; $res.steps['pre_clean_before'] = @{ residual = $base }; $res.steps['pre_clean_after'] = @{ residual = (Remove-ManLeftovers) }; Save-State 'pre_clean'
  } else {
    if ($base.prefix -or ($base.uninsFiles.Count -gt 0) -or ($base.pathMan.Count -gt 0) -or ($base.menu.Count -gt 0) -or ($base.reg.Count -gt 0)) { throw 'baseline not clean and -NoAutoClean set' }
  }
  $b2 = Get-Residual; Log ('baseline-after-clean: ' + ($b2 | ConvertTo-Json -Compress -Depth 6)); Save-State 'baseline'
  # --- fresh reference ---
  if ((BudgetLeft) -lt 70) { $res.steps['fresh_skipped'] = @{ reason = 'budget'; left = (BudgetLeft) }; Log 'budget low: skip fresh' } else {
    Log 'fresh: install C3'; $res.steps['fresh_install'] = @{ run = (Invoke-Silent $C3 $InstallTimeoutSec); snap = (Snap); registry = @(Get-ManRegAll); menu = @(Get-StartMenuMan) }; Save-State 'fresh_install'
    Log 'fresh: uninstall via registry target'; $res.steps['fresh_uninstall_registry'] = Run-RegistryUninstall 'fresh' $UninstallWaitSec; Save-State 'fresh_uninstall'
  }
  # --- Scenario A: interrupt -> reinstall -> stale control -> real registry path ---
  if ((BudgetLeft) -lt 100) { $res.steps['A_skipped'] = @{ reason = 'budget'; left = (BudgetLeft) }; Log 'budget low: skip Scenario A' } else {
    Log 'Scenario A: interrupt -> reinstall -> stale unins000 control -> registry real path'
    $A = Invoke-InterruptReinstall 'A'; $res.steps['A_interrupted'] = $A.interrupted; $res.steps['A_reinstall'] = $A.reinstall; Save-State 'A_reinstall'
    $stale = Join-Path (Get-Prefix) 'unins000.exe'
    Log 'A: stale unins000 control'; $res.steps['A_stale_unins000_control'] = Run-Uninstaller $stale 'A-stale' $StaleWaitSec 'stale-unins000-control'; Save-State 'A_stale'
    if ((BudgetLeft) -gt 30) { Log 'A: real registry path'; $res.steps['A_registry_real_path'] = Run-RegistryUninstall 'A-registry' $UninstallWaitSec; Save-State 'A_registry' } else { $res.steps['A_registry_skipped'] = @{ reason = 'budget'; left = (BudgetLeft) } }
    $res.steps['A_leftovers_after_registry'] = @{ residual = (Get-Residual) }; $res.steps['A_cleanup'] = @{ residual = (Remove-ManLeftovers) }; Save-State 'A_cleanup'
  }
  # --- Scenario B: interrupt -> reinstall -> Start Menu shortcut target (silent; no .lnk execution) ---
  if ((BudgetLeft) -lt 80) { $res.steps['B_skipped'] = @{ reason = 'budget'; left = (BudgetLeft) }; Log 'budget low: skip Scenario B' } else {
    Log 'Scenario B: interrupt -> reinstall -> Start Menu Uninstall shortcut target (silent)'
    $B = Invoke-InterruptReinstall 'B'; $res.steps['B_interrupted'] = $B.interrupted; $res.steps['B_reinstall'] = $B.reinstall; Save-State 'B_reinstall'
    if ((BudgetLeft) -gt 30) { Log 'B: Start Menu shortcut target (silent)'; $res.steps['B_startmenu_target_silent'] = Run-StartMenuTarget 'B-startmenu' $UninstallWaitSec; Save-State 'B_startmenu' } else { $res.steps['B_startmenu_skipped'] = @{ reason = 'budget'; left = (BudgetLeft) } }
    $res.steps['B_leftovers_after_startmenu'] = @{ residual = (Get-Residual) }; $res.steps['B_cleanup'] = @{ residual = (Remove-ManLeftovers) }; Save-State 'B_cleanup'
  }
  $res.final = Get-Residual; Log ('final: ' + ($res.final | ConvertTo-Json -Compress -Depth 6))
} catch {
  $res.error = [string]$_.Exception.Message; Log ('ERROR: ' + $res.error)
  try { $res.steps['error_cleanup'] = @{ residual = (Remove-ManLeftovers) }; $res.final = Get-Residual } catch {}
}
$res['finished_at'] = (Get-Date).ToString('o'); $res['elapsed_s'] = (Elapsed); $res['phase'] = 'done'
try { ($res | ConvertTo-Json -Depth 16) | Set-Content -Path $Final -Encoding UTF8; ($res | ConvertTo-Json -Depth 16) | Set-Content -Path $Partial -Encoding UTF8 } catch { Log ('final write failed: ' + $_.Exception.Message) }
Log ('WROTE ' + $Final + ' (elapsed ' + (Elapsed) + 's)')
