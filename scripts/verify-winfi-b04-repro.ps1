# verify-winfi-b04-repro.ps1 v4 -- B04 targeted repro, short & split (verify-only; 2026-12-24)
# v3.1 hang post-mortem: progress stopped right after "uninstall[fresh] done" (09:05:41); partial phase=fresh_install;
#   hang between Run-RegistryUninstall return and "Scenario A" log (Save-State or return/PSDirect path); no stderr; end-to-end
#   PSDirect run gave no lineage. v4: split -Mode A / -Mode B (each independent, ~60-90s, MaxSeconds=120); NO fresh reference;
#   NO log_tail/large state in JSON; tiny Save after every step with log before/after save; poll unins names only (no hashing
#   during install); hash only after settle with safe retries/FileShare; safe Get-UninsFiles/Get-Residual/Snap/cleanup (never throw);
#   hard timeouts+Kill on every process; reinstall retry; auto-clean; run in guest console (visible) or per-mode PSDirect.
# Mode A: interrupt -> reinstall -> stale unins000 control -> REAL registry UninstallString (unins001) -> residual/unins*.
# Mode B: interrupt -> reinstall -> read Start Menu Uninstall shortcut target (COM) -> run target /VERYSILENT (interactive click NOT done) -> residual/unins*.
# Does NOT write 29/29; does NOT close B04/F-02/F-03; does NOT publish.
param(
  [ValidateSet('A','B','All')][string]$Mode = 'A',
  [string]$FixturesDir = 'C:\Users\man\Desktop\WinFI-R2V2',
  [string]$OutDir = '',
  [int]$LateKillExtraMs = 150,
  [int]$PollUninsSec = 15,
  [int]$StaleWaitSec = 8,
  [int]$UninstallWaitSec = 20,
  [int]$InstallTimeoutSec = 75,
  [int]$ModeBudgetSec = 120,
  [switch]$NoAutoClean
)
$ErrorActionPreference = 'Continue'
if ([string]::IsNullOrWhiteSpace($OutDir)) { $OutDir = Join-Path $FixturesDir 'b04-repro-v4' }
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$C3 = Join-Path $FixturesDir 'ManLang-Setup-C3-0.1.0-x64.exe'
$script:RunMode = ''; $script:T0 = Get-Date; $script:Progress = ''
function Log([string]$s) {
  $line = ("[{0}] {1}" -f (Get-Date -Format 'HH:mm:ss'), $s)
  try { if ($script:Progress) { [System.IO.File]::AppendAllText($script:Progress, $line + "`r`n", (New-Object System.Text.UTF8Encoding($false))) } } catch {}
  try { Write-Host $line } catch {}
}
function Elapsed { return [int]((Get-Date) - $script:T0).TotalSeconds }
function BudgetLeft { return ($ModeBudgetSec - (Elapsed)) }
$script:Res = $null
function Save([string]$phase) {
  try {
    $script:Res['phase'] = $phase; $script:Res['elapsed_s'] = (Elapsed)
    Log ("save:start $phase")
    if ($null -ne $script:Res) {
      $json = $script:Res | ConvertTo-Json -Depth 8
      $partial = Join-Path $OutDir ("result-$($script:RunMode).partial.json")
      [System.IO.File]::WriteAllText($partial, $json, (New-Object System.Text.UTF8Encoding($false)))
    }
    Log ("save:done $phase")
  } catch { Log ("save warning: " + $_.Exception.Message) }
}
function Get-Prefix { Join-Path $env:LOCALAPPDATA 'Programs\Man' }
function Get-ManRegAll {
  $out = @()
  try {
    foreach ($root in @('HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall', 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall')) {
      try { Get-ChildItem $root -ErrorAction SilentlyContinue | ForEach-Object { try { $p = Get-ItemProperty $_.PSPath -ErrorAction SilentlyContinue; if ($p.DisplayName -and ($p.DisplayName -match 'Man Language')) { $out += [ordered]@{ key = $_.PSChildName; display = $p.DisplayName; version = $p.DisplayVersion; uninstallString = $p.UninstallString } } } catch {} } } catch {}
    }
  } catch {}
  return $out
}
function Get-StartMenuMan {
  $out = @()
  try { foreach ($b in @((Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs'), (Join-Path $env:ProgramData 'Microsoft\Windows\Start Menu\Programs'))) { try { if (Test-Path -LiteralPath $b) { Get-ChildItem -LiteralPath $b -Recurse -ErrorAction SilentlyContinue | Where-Object { $_.Name -match 'Man Language' } | ForEach-Object { $out += $_.FullName } } } catch {} } } catch {}
  return $out
}
function Get-PathMan { $out = @(); try { $v = [Environment]::GetEnvironmentVariable('Path', 'User'); if (-not [string]::IsNullOrEmpty($v)) { $out = @($v -split ';' | Where-Object { $_ -match 'Programs\\Man\\bin' }) } } catch {}; return $out }
function Get-FileSha([string]$path) {
  for ($i = 0; $i -lt 3; $i++) {
    try { return [ordered]@{ ok = $true; sha256 = (Get-FileHash -LiteralPath $path -Algorithm SHA256 -ErrorAction Stop).Hash.ToLower() } } catch { Start-Sleep -Milliseconds 150 }
  }
  try {
    $fs = [System.IO.File]::Open($path, 'Open', 'Read', 'ReadWrite')
    try { $sha = [System.Security.Cryptography.SHA256]::Create(); $h = $sha.ComputeHash($fs); return [ordered]@{ ok = $true; sha256 = (([BitConverter]::ToString($h)) -replace '-', '').ToLower() } } finally { if ($fs) { $fs.Dispose() } }
  } catch { return [ordered]@{ ok = $false; sha256 = $null; locked = $true; error = [string]$_.Exception.Message } }
}
function Get-UninsFiles {
  $out = @()
  try {
    $P = Get-Prefix
    if (Test-Path -LiteralPath $P) {
      $items = @(Get-ChildItem -LiteralPath $P -Filter 'unins*' -File -ErrorAction SilentlyContinue | Sort-Object Name)
      foreach ($f in $items) {
        try { $bytes = $null; try { $bytes = (Get-Item -LiteralPath $f.FullName -ErrorAction Stop).Length } catch {}; $h = Get-FileSha $f.FullName; $e = [ordered]@{ name = $f.Name; bytes = $bytes; sha256 = $h.sha256 }; if (-not $h.ok) { $e['locked'] = $true }; $out += $e } catch { $out += [ordered]@{ name = [string]$f; bytes = $null; sha256 = $null; locked = $true } }
      }
    }
  } catch { Log ('Get-UninsFiles warning (non-fatal): ' + $_.Exception.Message) }
  return $out
}
function Get-Residual {
  $P = Get-Prefix; $r = [ordered]@{ prefix = $false; uninsFiles = @(); pathMan = @(); menu = @(); reg = @() }
  try { $r.prefix = (Test-Path -LiteralPath $P) } catch {}
  try { $r.uninsFiles = @(Get-UninsFiles) } catch {}
  try { $r.pathMan = @(Get-PathMan) } catch {}
  try { $r.menu = @(Get-StartMenuMan) } catch {}
  try { $r.reg = @(Get-ManRegAll) } catch {}
  return $r
}
function Kill-ManProcesses {
  $k = @()
  try { Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -match '^unins\d+$|^ManLang-Setup|^is-|^_iu' } | ForEach-Object { $k += ($_.ProcessName + ':' + $_.Id); try { Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue } catch {} } } catch {}
  if ($k.Count -gt 0) { Log ('killed Man processes: ' + ($k -join ', ')) }
  return $k
}
function Wait-Proc($p, [int]$sec) {
  if ($null -eq $p) { return @{ exited = $true; exit = $null; killed = $false } }
  $deadline = (Get-Date).AddSeconds($sec)
  while ((Get-Date) -lt $deadline) { try { if ($p.HasExited) { return @{ exited = $true; exit = $p.ExitCode; killed = $false } } } catch { return @{ exited = $true; exit = $null; killed = $false } }; Start-Sleep -Milliseconds 250 }
  try { Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue } catch {}
  return @{ exited = $false; exit = $null; killed = $true }
}
function Invoke-Cmd([string]$exe, [string[]]$a, [int]$timeoutSec = 20) {
  try {
    $psi = New-Object System.Diagnostics.ProcessStartInfo; $psi.FileName = $exe; $psi.Arguments = ($a | ForEach-Object { if ($_ -match '\s') { '"' + $_ + '"' } else { $_ } }) -join ' '; $psi.UseShellExecute = $false; $psi.RedirectStandardOutput = $true; $psi.RedirectStandardError = $true; $psi.CreateNoWindow = $true
    $p = [System.Diagnostics.Process]::Start($psi); $so = $p.StandardOutput.ReadToEndAsync(); $se = $p.StandardError.ReadToEndAsync(); if (-not $p.WaitForExit($timeoutSec * 1000)) { try { $p.Kill() } catch {}; return [ordered]@{ exit = -999; out = ''; err = 'TIMEOUT' } }; return [ordered]@{ exit = $p.ExitCode; out = $so.Result; err = $se.Result }
  } catch { return [ordered]@{ exit = -998; out = ''; err = [string]$_.Exception.Message } }
}
function Invoke-Silent([string]$exe, [int]$timeoutSec = 75) {
  if (-not (Test-Path -LiteralPath $exe)) { return [ordered]@{ exit = -404; err = 'missing'; timedOut = $false } }
  try { $p = Start-Process -FilePath $exe -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-') -PassThru; $w = Wait-Proc $p $timeoutSec; if ($w.killed) { try { Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue } catch {}; return [ordered]@{ exit = -999; err = 'TIMEOUT'; timedOut = $true } }; return [ordered]@{ exit = $w.exit; err = ''; timedOut = $false } } catch { return [ordered]@{ exit = -998; err = [string]$_.Exception.Message; timedOut = $false } }
}
function Snap {
  $s = [ordered]@{ prefix = $false; lanc = $false; manifest = $false; manifestVersion = $null; uninsFiles = @(); version = $null; registry = @(); residual = $null }
  try {
    $P = Get-Prefix; $M = Join-Path $P 'install-manifest.json'; $L = Join-Path $P 'bin\lanc.exe'
    $s.prefix = (Test-Path -LiteralPath $P); $s.lanc = (Test-Path -LiteralPath $L); $s.manifest = (Test-Path -LiteralPath $M)
    if ($s.manifest) { try { $s.manifestVersion = (Get-Content -LiteralPath $M -Raw -ErrorAction Stop | ConvertFrom-Json).version } catch {} }
    try { $s.uninsFiles = @(Get-UninsFiles) } catch {}
    try { $s.registry = @(Get-ManRegAll) } catch {}
    if ($s.lanc) { $v = Invoke-Cmd $L @('--version') 15; $s.version = @{ exit = $v.exit; out = ($v.out.Trim() -replace '\r?\n', ' | ') } }
    $s.residual = (Get-Residual)
  } catch { Log ('Snap warning (non-fatal): ' + $_.Exception.Message) }
  return $s
}
function Remove-ManLeftovers {
  try { [void](Kill-ManProcesses) } catch {}
  try {
    $P = Get-Prefix
    if (Test-Path -LiteralPath $P) {
      $moved = $false
      for ($i = 0; $i -lt 4; $i++) {
        $bk = Join-Path (Split-Path -Parent $P) ('Man-b04-leftover-' + (Get-Date -Format 'HHmmss'))
        try { Move-Item -LiteralPath $P -Destination $bk -Force -ErrorAction Stop; Log ('cleanup: moved prefix -> ' + $bk); $moved = $true; break } catch { Log ('cleanup: move attempt ' + ($i + 1) + ' failed: ' + $_.Exception.Message); try { [void](Kill-ManProcesses) } catch {}; Start-Sleep -Milliseconds 800 }
      }
      if (-not $moved) { Log 'cleanup: WARN prefix not moved' }
    }
  } catch { Log ('cleanup prefix warning: ' + $_.Exception.Message) }
  try { Get-ChildItem 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall' -ErrorAction SilentlyContinue | ForEach-Object { try { $p = Get-ItemProperty $_.PSPath -ErrorAction SilentlyContinue; if ($p.DisplayName -and ($p.DisplayName -match 'Man Language')) { Remove-Item $_.PSPath -Recurse -Force -ErrorAction SilentlyContinue; Log ('cleanup: removed reg ' + $_.PSChildName) } } catch {} } } catch {}
  try { $menu = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Man Language'; if (Test-Path -LiteralPath $menu) { Remove-Item -LiteralPath $menu -Recurse -Force -ErrorAction SilentlyContinue; Log 'cleanup: removed Start Menu folder' } } catch {}
  try { $v = [Environment]::GetEnvironmentVariable('Path', 'User'); if ($v) { $nv = (@($v -split ';' | Where-Object { $_ -notmatch 'Programs\\Man\\bin' }) -join ';'); [Environment]::SetEnvironmentVariable('Path', $nv, 'User'); Log 'cleanup: filtered PATH' } } catch {}
  return (Get-Residual)
}
function Get-RegTarget([string]$us) {
  if ([string]::IsNullOrWhiteSpace($us)) { return $null }
  $m = [regex]::Match($us, '^\s*"([^"]+)"'); if ($m.Success) { return $m.Groups[1].Value }
  return (($us -split '\s+')[0]).Trim()
}
function Run-Uninstaller([string]$exe, [string]$tag, [int]$waitSec, [string]$method = 'direct') {
  $log = Join-Path $OutDir ('unins-' + $script:RunMode + '-' + $tag + '.log')
  if ([string]::IsNullOrWhiteSpace($exe) -or -not (Test-Path -LiteralPath $exe)) { Log ("uninstall[$tag] SKIP missing exe: $exe"); return [ordered]@{ ran = $false; exe = $exe; method = $method } }
  Log ("uninstall[$tag] start ($method): $exe wait=${waitSec}s")
  $exit = -998; $timedOut = $false
  try { $p = Start-Process -FilePath $exe -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', ('/LOG=' + $log)) -PassThru; $w = Wait-Proc $p $waitSec; if ($w.killed) { $timedOut = $true; $exit = -999; Log ("uninstall[$tag] TIMEOUT ${waitSec}s -> kill") } else { $exit = $w.exit } } catch { $exit = -998; Log ("uninstall[$tag] EXCEPTION: " + $_.Exception.Message) }
  if ($timedOut) { [void](Kill-ManProcesses) }
  $t = 0; while ($t -lt 8) { $r = Get-Residual; if (-not ($r.prefix -or ($r.uninsFiles.Count -gt 0) -or ($r.pathMan.Count -gt 0) -or ($r.menu.Count -gt 0) -or ($r.reg.Count -gt 0))) { break }; Start-Sleep -Milliseconds 500; $t++ }
  $resd = Get-Residual
  Log ("uninstall[$tag] done: exit=$exit timedOut=$timedOut poll=${t}x0.5s prefix=$($resd.prefix) uninsFiles=$(($resd.uninsFiles | ForEach-Object { $_.name }) -join ',')")
  return [ordered]@{ ran = $true; exe = $exe; method = $method; exit = $exit; timedOut = $timedOut; log = $log; log_exists = (Test-Path -LiteralPath $log); residual = $resd }
}
function Run-RegistryReal([string]$tag, [int]$waitSec) {
  $regs = @(Get-ManRegAll); $r = $regs | Select-Object -First 1
  if (-not $r) { Log ("registry[$tag]: no Man Language uninstall entry"); return [ordered]@{ ran = $false; note = 'no registry entry' } }
  $target = Get-RegTarget $r.uninstallString
  Log ("registry[$tag]: UninstallString=$($r.uninstallString) -> target=$target")
  $resd = Run-Uninstaller $target $tag $waitSec 'registry-UninstallString-silent'
  $resd['registry'] = $r; $resd['parsedTarget'] = $target
  return $resd
}
function Get-ShortcutInfo([string]$lnk) {
  try { $sh = New-Object -ComObject WScript.Shell; $sc = $sh.CreateShortcut($lnk); return [ordered]@{ path = $lnk; target = $sc.TargetPath; arguments = $sc.Arguments } } catch { return [ordered]@{ path = $lnk; error = [string]$_.Exception.Message } }
}
function Run-StartMenuTarget([string]$tag, [int]$waitSec) {
  $menu = @(Get-StartMenuMan); $lnk = $menu | Where-Object { $_ -match 'Uninstall.*\.lnk$' } | Select-Object -First 1
  if (-not $lnk) { Log ("startmenu[$tag]: no Uninstall shortcut"); return [ordered]@{ ran = $false; note = 'no Uninstall shortcut'; menu = $menu } }
  Log ("startmenu[$tag]: shortcut=$lnk")
  $info = Get-ShortcutInfo $lnk; Log ("startmenu[$tag]: target=$($info.target) args=$($info.arguments)")
  if (-not $info.target -or -not (Test-Path -LiteralPath $info.target)) { return [ordered]@{ ran = $false; shortcut = $info; note = 'shortcut target missing/unreadable; .lnk NOT executed' } }
  $resd = Run-Uninstaller $info.target $tag $waitSec 'shortcut-target-silent'
  $resd['shortcut'] = $info; $resd['interactive_click'] = $false; $resd['note'] = 'v4 runs shortcut target with /VERYSILENT (no UI; interactive click NOT done)'
  return $resd
}
function Interrupt-Reinstall([string]$tag) {
  Log ("[$tag] interrupt: start C3, poll unins*.exe names, kill")
  $interrupted = @{ sawUninsBeforeKill = $false; killed = @(); setupStillAlive = $false; snap = $null }
  try {
    $p = Start-Process -FilePath $C3 -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-') -PassThru
    $deadline = (Get-Date).AddSeconds($PollUninsSec)
    while ((Get-Date) -lt $deadline) { try { $names = @(Get-ChildItem -LiteralPath (Get-Prefix) -Filter 'unins*.exe' -File -ErrorAction SilentlyContinue); if ($names.Count -gt 0) { $interrupted.sawUninsBeforeKill = $true; break } } catch {}; Start-Sleep -Milliseconds 100 }
    Start-Sleep -Milliseconds $LateKillExtraMs
    $killed = @(); try { Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -match 'ManLang-Setup-C3|^is-|^_iu' } | ForEach-Object { $killed += ($_.ProcessName + ':' + $_.Id); try { Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue } catch {} } } catch {}
    $interrupted.killed = $killed; Start-Sleep -Seconds 2
    try { $interrupted.setupStillAlive = ($null -ne (Get-Process -Id $p.Id -ErrorAction SilentlyContinue)) } catch {}
    $interrupted.snap = (Snap)
  } catch { Log ("[$tag] interrupt warning: " + $_.Exception.Message) }
  Log ("[$tag] interrupted: sawUnins=$($interrupted.sawUninsBeforeKill) manifest=$($interrupted.snap.manifest) uninsFiles=$(($interrupted.snap.uninsFiles | ForEach-Object { $_.name }) -join ',')")
  for ($i = 0; $i -lt 10; $i++) { $alive = @(Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -match 'ManLang-Setup-C3|^is-|^_iu|^unins\d+$' }); if ($alive.Count -eq 0) { break }; Start-Sleep -Milliseconds 300 }
  $run = $null; $attempts = 0
  for ($try = 1; $try -le 2; $try++) { $attempts = $try; Log ("[$tag] reinstall C3 attempt $try"); try { [void](Kill-ManProcesses) } catch {}; Start-Sleep -Milliseconds 400; $run = Invoke-Silent $C3 $InstallTimeoutSec; if ($run.exit -eq 0) { break }; Log ("[$tag] reinstall attempt $try exit=$($run.exit) timedOut=$($run.timedOut); retry"); Start-Sleep -Seconds 2 }
  Start-Sleep -Milliseconds 1200
  $reinstall = @{ run = $run; attempts = $attempts; snap = (Snap); registry = @(Get-ManRegAll); menu = @(Get-StartMenuMan) }
  Log ("[$tag] reinstalled: exit=$($run.exit) attempts=$attempts manifest=$($reinstall.snap.manifest) uninsFiles=$(($reinstall.snap.uninsFiles | ForEach-Object { $_.name }) -join ',') regTarget=$(($reinstall.registry | ForEach-Object { $_.uninstallString }) -join ';')")
  return @{ interrupted = $interrupted; reinstall = $reinstall }
}
# ------------------------------- main -------------------------------
$modes = if ($Mode -eq 'All') { @('A','B') } else { @($Mode) }
$allResults = [ordered]@{}
foreach ($m in $modes) {
  $script:RunMode = $m; $script:T0 = Get-Date
  $script:Progress = Join-Path $OutDir ("progress-$m.log"); Remove-Item -LiteralPath $script:Progress -Force -ErrorAction SilentlyContinue
  $script:Res = [ordered]@{ schema = 'man-winfi-b04-repro/v4'; mode = $m; generated_at = (Get-Date).ToString('o'); budget_s = $ModeBudgetSec; steps = [ordered]@{}; notes = @(
    'v4 split short modes; no fresh reference (fresh clean already in v3.1 partial/earlier raw: install rc0, registry uninstall exit0/1s/prefix false)',
    'Mode A: interrupt -> reinstall (stale unins000 + new unins001/registry) -> stale unins000 control -> REAL registry UninstallString target -> residual/unins*',
    'Mode B: interrupt -> reinstall -> Start Menu Uninstall shortcut target (COM) -> run target /VERYSILENT (interactive click NOT done) -> residual/unins*',
    'v3.1 hang: progress stopped after uninstall[fresh] done (09:05:41); partial phase=fresh_install; hang before Scenario A log (Save-State or return path); v4 removes fresh reference/log_tail/large state, splits modes, logs before/after every save',
    'B04 remains PARTIAL + FI-FIND-05 candidate; P1 if real path fails or residual unins* after real uninstall; P0 not applicable; IR-41 [P2] candidate; not closed'
  ) }
  Log ("=== mode $m start; budget ${ModeBudgetSec}s ===")
  Save 'start'
  try {
    if (-not (Test-Path -LiteralPath $C3)) { throw ('fixtures missing: ' + $C3) }
    $script:Res['env'] = [ordered]@{ whoami = (& whoami 2>$null | Out-String).Trim(); admin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator); host = $env:COMPUTERNAME }
    $script:Res['fixtures'] = @{ C3 = @{ sha256 = (Get-FileHash -LiteralPath $C3 -Algorithm SHA256).Hash.ToLower(); bytes = (Get-Item -LiteralPath $C3).Length } }
    Log ('baseline-before: ' + ((Get-Residual) | ConvertTo-Json -Compress -Depth 5))
    if (-not $NoAutoClean) { Log 'auto-clean Man leftovers'; $script:Res.steps['pre_clean_before'] = @{ residual = (Get-Residual) }; $script:Res.steps['pre_clean_after'] = @{ residual = (Remove-ManLeftovers) }; Save 'pre_clean' } else { $b = Get-Residual; if ($b.prefix -or ($b.uninsFiles.Count -gt 0) -or ($b.pathMan.Count -gt 0) -or ($b.menu.Count -gt 0) -or ($b.reg.Count -gt 0)) { throw 'baseline not clean (NoAutoClean)' } }
    Log ('baseline-after: ' + ((Get-Residual) | ConvertTo-Json -Compress -Depth 5))
    if ((BudgetLeft) -lt 40) { throw 'budget exhausted before interrupt' }
    Log 'interrupt -> reinstall'
    $ir = Interrupt-Reinstall $m
    $script:Res.steps['interrupted'] = $ir.interrupted; $script:Res.steps['reinstall'] = $ir.reinstall
    Save 'reinstall'
    if ($m -eq 'A') {
      Log 'A: stale unins000 control'
      $stale = Join-Path (Get-Prefix) 'unins000.exe'
      $script:Res.steps['stale_unins000_control'] = Run-Uninstaller $stale 'stale000' $StaleWaitSec 'stale-unins000-control'
      Save 'stale'
      Log 'A: real registry path (UninstallString target)'
      $script:Res.steps['registry_real_path'] = Run-RegistryReal 'registry' $UninstallWaitSec
      $script:Res.steps['after_registry_real'] = @{ residual = (Get-Residual) }
      Save 'registry_real'
    } else {
      Log 'B: Start Menu Uninstall shortcut target (silent)'
      $script:Res.steps['startmenu_target_silent'] = Run-StartMenuTarget 'startmenu' $UninstallWaitSec
      $script:Res.steps['after_startmenu_real'] = @{ residual = (Get-Residual) }
      Save 'startmenu_real'
    }
    Log 'cleanup after mode'
    $script:Res.steps['cleanup'] = @{ residual = (Remove-ManLeftovers) }
    $script:Res.final = Get-Residual
    Save 'final'
  } catch {
    $script:Res['error'] = [string]$_.Exception.Message; Log ('ERROR: ' + $script:Res['error'])
    try { $script:Res.steps['error_cleanup'] = @{ residual = (Remove-ManLeftovers) }; $script:Res.final = Get-Residual } catch {}
    Save 'error'
  }
  try { $script:Res['finished_at'] = (Get-Date).ToString('o'); $script:Res['elapsed_s'] = (Elapsed); $script:Res['phase'] = 'done'; $finalPath = Join-Path $OutDir ("result-$m.json"); [System.IO.File]::WriteAllText($finalPath, ($script:Res | ConvertTo-Json -Depth 8), (New-Object System.Text.UTF8Encoding($false))); [System.IO.File]::WriteAllText((Join-Path $OutDir ("result-$m.partial.json")), ($script:Res | ConvertTo-Json -Depth 8), (New-Object System.Text.UTF8Encoding($false))); Log ("WROTE $finalPath (elapsed $(Elapsed)s)") } catch { Log ('final write warning: ' + $_.Exception.Message) }
  $allResults[$m] = 'done'
  Log ("=== mode $m end (elapsed $(Elapsed)s) ===")
}
