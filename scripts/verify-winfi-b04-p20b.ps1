# verify-winfi-b04-p20b.ps1 -- B04/P20b clean-VM verification for repair-496 fix (verify; 2026-12-24)
# New fixed full installer (repair-496; [InstallDelete]+[UninstallDelete] unins???.exe/.dat) must make:
#   - reinstall after interrupted install leave a SINGLE unins000.exe/.dat (no unins001 / stale duplicate);
#   - registry UninstallString and Start Menu Uninstall target point to that unins000.exe;
#   - uninstall exit=0 and prefix/unins/menu/reg/PATH all clean (zero residue; D61);
#   - fresh install/uninstall clean;
#   - Legacy: old C3 interrupted (stale unins000) -> new installer reinstall -> single unins000, clean uninstall.
# FAIL if dual uninstaller (any unins*.exe other than exactly unins000.exe) or any residual, or target != unins000.exe.
# Modes: Fresh | A (registry real path) | B (Start Menu target) | L (Legacy old-interrupt -> new) | All.
# No build/cargo/gate; read-only w.r.t. repo; auto-clean before/after each mode; hard timeouts; incremental progress/partial.
param(
  [ValidateSet('Fresh','A','B','L','All')][string]$Mode = 'All',
  [string]$FixturesDir = 'C:\Users\man\Desktop\WinFI-R2V2',
  [string]$Installer = '',
  [string]$OldInstaller = '',
  [string]$OutDir = '',
  [int]$PollUninsSec = 25,
  [int]$InstallTimeoutSec = 120,
  [int]$UninstallWaitSec = 20,
  [int]$ModeBudgetSec = 160,
  [switch]$NoAutoClean,
  [switch]$CheckIcons,
  [string]$ExpectedIconSha = '7b72b2282ad85a7a892fb6094382adbdc003e17e3aa0bd58a114cedf8e43709a'
)
$ErrorActionPreference = 'Continue'
if ([string]::IsNullOrWhiteSpace($Installer)) { $Installer = Join-Path $FixturesDir 'ManLang-Setup-FullFix-0.1.0-x64.exe' }
if ([string]::IsNullOrWhiteSpace($OldInstaller)) { $OldInstaller = Join-Path $FixturesDir 'ManLang-Setup-C3-0.1.0-x64.exe' }
if ([string]::IsNullOrWhiteSpace($OutDir)) { $OutDir = Join-Path $FixturesDir 'b04-p20b' }
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$script:RunMode = ''; $script:T0 = Get-Date; $script:Progress = ''; $script:Res = $null
function Log([string]$s) {
  $line = ("[{0}] {1}" -f (Get-Date -Format 'HH:mm:ss'), $s)
  try { if ($script:Progress) { [System.IO.File]::AppendAllText($script:Progress, $line + "`r`n", (New-Object System.Text.UTF8Encoding($false))) } } catch {}
  try { Write-Host $line } catch {}
}
function Elapsed { return [int]((Get-Date) - $script:T0).TotalSeconds }
function BudgetLeft { return ($ModeBudgetSec - (Elapsed)) }
function Save([string]$phase) {
  try {
    $script:Res['phase'] = $phase; $script:Res['elapsed_s'] = (Elapsed)
    Log ("save:start $phase")
    $partial = Join-Path $OutDir ("result-$($script:RunMode).partial.json")
    [System.IO.File]::WriteAllText($partial, ($script:Res | ConvertTo-Json -Depth 8), (New-Object System.Text.UTF8Encoding($false)))
    Log ("save:done $phase")
  } catch { Log ("save warning: " + $_.Exception.Message) }
}
function Get-Prefix { Join-Path $env:LOCALAPPDATA 'Programs\Man' }
function Get-ManRegAll {
  $out = @()
  try {
    foreach ($root in @('HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall', 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall')) {
      try { Get-ChildItem $root -ErrorAction SilentlyContinue | ForEach-Object { try { $p = Get-ItemProperty $_.PSPath -ErrorAction SilentlyContinue; if ($p.DisplayName -and ($p.DisplayName -match 'Man Language')) { $out += [ordered]@{ key = $_.PSChildName; display = $p.DisplayName; version = $p.DisplayVersion; uninstallString = $p.UninstallString; displayIcon = $p.DisplayIcon } } } catch {} } } catch {}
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
  for ($i = 0; $i -lt 3; $i++) { try { return [ordered]@{ ok = $true; sha256 = (Get-FileHash -LiteralPath $path -Algorithm SHA256 -ErrorAction Stop).Hash.ToLower() } } catch { Start-Sleep -Milliseconds 150 } }
  try { $fs = [System.IO.File]::Open($path, 'Open', 'Read', 'ReadWrite'); try { $sha = [System.Security.Cryptography.SHA256]::Create(); $h = $sha.ComputeHash($fs); return [ordered]@{ ok = $true; sha256 = (([BitConverter]::ToString($h)) -replace '-', '').ToLower() } } finally { if ($fs) { $fs.Dispose() } } } catch { return [ordered]@{ ok = $false; sha256 = $null; locked = $true } }
}
function Get-UninsFiles {
  $out = @()
  try {
    $P = Get-Prefix
    if (Test-Path -LiteralPath $P) {
      $items = @(Get-ChildItem -LiteralPath $P -Filter 'unins*' -File -ErrorAction SilentlyContinue | Sort-Object Name)
      foreach ($f in $items) { try { $bytes = $null; try { $bytes = (Get-Item -LiteralPath $f.FullName -ErrorAction Stop).Length } catch {}; $h = Get-FileSha $f.FullName; $e = [ordered]@{ name = $f.Name; bytes = $bytes; sha256 = $h.sha256 }; if (-not $h.ok) { $e['locked'] = $true }; $out += $e } catch { $out += [ordered]@{ name = [string]$f; bytes = $null; sha256 = $null } } }
    }
  } catch { Log ('Get-UninsFiles warning: ' + $_.Exception.Message) }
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
function Test-ResidualClean($r) {
  return (-not $r.prefix) -and ($r.uninsFiles.Count -eq 0) -and ($r.pathMan.Count -eq 0) -and ($r.menu.Count -eq 0) -and ($r.reg.Count -eq 0)
}
function Kill-ManProcesses {
  $k = @()
  try { Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -match '^unins\d+$|^ManLang-Setup|^is-|^_iu' } | ForEach-Object { $k += ($_.ProcessName + ':' + $_.Id); try { Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue } catch {} } } catch {}
  if ($k.Count -gt 0) { Log ('killed: ' + ($k -join ', ')) }
  return $k
}
function Wait-Proc($p, [int]$sec) {
  if ($null -eq $p) { return @{ exited = $true; exit = $null; killed = $false } }
  $deadline = (Get-Date).AddSeconds($sec)
  while ((Get-Date) -lt $deadline) { try { if ($p.HasExited) { return @{ exited = $true; exit = $p.ExitCode; killed = $false } } } catch { return @{ exited = $true; exit = $null; killed = $false } }; Start-Sleep -Milliseconds 250 }
  try { Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue } catch {}
  return @{ exited = $false; exit = $null; killed = $true }
}
function Invoke-Silent([string]$exe, [int]$timeoutSec = 120) {
  if (-not (Test-Path -LiteralPath $exe)) { return [ordered]@{ exit = -404; err = 'missing'; timedOut = $false } }
  try { $p = Start-Process -FilePath $exe -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-') -PassThru; $w = Wait-Proc $p $timeoutSec; if ($w.killed) { try { Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue } catch {}; return [ordered]@{ exit = -999; err = 'TIMEOUT'; timedOut = $true } }; return [ordered]@{ exit = $w.exit; err = ''; timedOut = $false } } catch { return [ordered]@{ exit = -998; err = [string]$_.Exception.Message; timedOut = $false } }
}
function Get-RegTarget([string]$us) {
  if ([string]::IsNullOrWhiteSpace($us)) { return $null }
  $m = [regex]::Match($us, '^\s*"([^"]+)"'); if ($m.Success) { return $m.Groups[1].Value }
  return (($us -split '\s+')[0]).Trim()
}
function Get-ShortcutInfo([string]$lnk) {
  try { $sh = New-Object -ComObject WScript.Shell; $sc = $sh.CreateShortcut($lnk); return [ordered]@{ path = $lnk; target = $sc.TargetPath; arguments = $sc.Arguments; icon = [string]$sc.IconLocation } } catch { return [ordered]@{ path = $lnk; error = [string]$_.Exception.Message } }
}
function Get-IconBitmapInfo([string]$Path) {
  # D153/task-35/48: associated 32x32 icon -> PNG bitmap sha256 (no GUI). Works for .exe/.ico.
  try {
    Add-Type -AssemblyName System.Drawing
    $icon = [System.Drawing.Icon]::ExtractAssociatedIcon($Path)
    if ($null -eq $icon) { return [ordered]@{ hash = ''; error = 'no icon' } }
    $bmp = $icon.ToBitmap()
    try {
      $ms = New-Object System.IO.MemoryStream
      try {
        $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png); $bytes = $ms.ToArray()
        $sha = [System.Security.Cryptography.SHA256]::Create()
        try { $hex = ([BitConverter]::ToString($sha.ComputeHash($bytes)) -replace '-', '').ToLower() } finally { $sha.Dispose() }
        return [ordered]@{ hash = $hex; error = '' }
      } finally { $ms.Dispose() }
    } finally { $bmp.Dispose(); $icon.Dispose() }
  } catch { return [ordered]@{ hash = ''; error = [string]$_.Exception.Message } }
}
function Get-IconChecks {
  $P = Get-Prefix; $iconPath = Join-Path $P 'man.ico'; $manifestPath = Join-Path $P 'install-manifest.json'
  $r = [ordered]@{
    installed_path = $iconPath; installed_sha256 = ''; expected_sha256 = $ExpectedIconSha; installed_matches = $false
    manifest_entry = $null; manifest_matches = $false; shortcuts = @(); shortcut_expected_icon = ($iconPath + ',0'); shortcuts_icon_ok = $false
    display_icon = ''; registry_display_ok = $false; setup_bitmap = ''; unins_bitmap = ''; man_bitmap = ''
    setup_matches = $false; unins_matches = $false; lanc_bitmap = ''; lanc_pe_icon_embedded = $false; lanc_note = 'lanc.exe PE icon known limitation (D153/C+4); not required'
  }
  try { if (Test-Path -LiteralPath $iconPath) { $r.installed_sha256 = (Get-FileHash -LiteralPath $iconPath -Algorithm SHA256).Hash.ToLower(); $r.installed_matches = ($r.installed_sha256 -eq $ExpectedIconSha) } } catch { Log ('icon sha warning: ' + $_.Exception.Message) }
  try { if (Test-Path -LiteralPath $manifestPath) { $m = Get-Content -LiteralPath $manifestPath -Raw -ErrorAction Stop | ConvertFrom-Json; $ent = @($m.files | Where-Object { $_.path -eq 'man.ico' }) | Select-Object -First 1; if ($ent) { $r.manifest_entry = [ordered]@{ path = $ent.path; sha256 = $ent.sha256 }; $r.manifest_matches = ($ent.sha256 -eq $ExpectedIconSha) } } } catch { Log ('icon manifest warning: ' + $_.Exception.Message) }
  try {
    $docs = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Man Language\Man Language Docs.lnk'; $unins = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Man Language\Uninstall Man Language.lnk'
    $allOk = $true
    foreach ($pair in @(@('docs', $docs), @('uninstall', $unins))) {
      if (Test-Path -LiteralPath $pair[1]) { $si = Get-ShortcutInfo $pair[1]; $ok = ($si.icon -ieq ($iconPath + ',0')) -or ($si.icon -like '*man.ico*'); if (-not $ok) { $allOk = $false }; $r.shortcuts += [ordered]@{ name = $pair[0]; path = $pair[1]; target = $si.target; icon = $si.icon; ok = $ok } } else { $allOk = $false; $r.shortcuts += [ordered]@{ name = $pair[0]; missing = $true; ok = $false } }
    }
    $r.shortcuts_icon_ok = $allOk
  } catch { Log ('icon shortcut warning: ' + $_.Exception.Message) }
  try { $regs = @(Get-ManRegAll); if ($regs.Count -gt 0) { $r.display_icon = [string]$regs[0].displayIcon; $r.registry_display_ok = ($r.display_icon -like '*man.ico*') } } catch { Log ('icon registry warning: ' + $_.Exception.Message) }
  try {
    $r.man_bitmap = (Get-IconBitmapInfo $iconPath).hash
    $r.setup_bitmap = (Get-IconBitmapInfo $Installer).hash
    $uninsExe = Join-Path $P 'unins000.exe'; if (Test-Path -LiteralPath $uninsExe) { $r.unins_bitmap = (Get-IconBitmapInfo $uninsExe).hash }
    $lancExe = Join-Path $P 'bin\lanc.exe'; if (Test-Path -LiteralPath $lancExe) { $r.lanc_bitmap = (Get-IconBitmapInfo $lancExe).hash }
    $r.setup_matches = ([bool]$r.setup_bitmap -and [bool]$r.man_bitmap -and ($r.setup_bitmap -eq $r.man_bitmap))
    $r.unins_matches = ([bool]$r.unins_bitmap -and [bool]$r.man_bitmap -and ($r.unins_bitmap -eq $r.man_bitmap))
    $r.lanc_pe_icon_embedded = ([bool]$r.lanc_bitmap -and [bool]$r.man_bitmap -and ($r.lanc_bitmap -eq $r.man_bitmap))
  } catch { Log ('icon bitmap warning: ' + $_.Exception.Message) }
  return $r
}
function Add-IconChecks($ic) {
  $script:Res.checks['icon_installed_canonical'] = [bool]$ic.installed_matches
  $script:Res.checks['icon_manifest'] = [bool]$ic.manifest_matches
  $script:Res.checks['icon_shortcuts'] = [bool]$ic.shortcuts_icon_ok
  $script:Res.checks['icon_registry_display'] = [bool]$ic.registry_display_ok
  $script:Res.checks['icon_setup_bitmap'] = [bool]$ic.setup_matches
  $script:Res.checks['icon_unins_bitmap'] = [bool]$ic.unins_matches
  Log ("icons: man.ico_match=$($ic.installed_matches) manifest=$($ic.manifest_matches) shortcuts=$($ic.shortcuts_icon_ok) display=$($ic.registry_display_ok) setup=$($ic.setup_matches) unins=$($ic.unins_matches) lanc_pe_icon_embedded=$($ic.lanc_pe_icon_embedded) [known limitation, not fail]")
}
function Get-ShortcutTarget {
  $menu = @(Get-StartMenuMan); $lnk = $menu | Where-Object { $_ -match 'Uninstall.*\.lnk$' } | Select-Object -First 1
  if (-not $lnk) { return $null }
  $info = Get-ShortcutInfo $lnk; if ($info -and $info.target) { return $info.target }; return $null
}
function Check-Single($snap) {
  $exes = @($snap.uninsFiles | Where-Object { $_.name -match '^unins\d+\.exe$' } | ForEach-Object { $_.name })
  $dats = @($snap.uninsFiles | Where-Object { $_.name -match '^unins\d+\.dat$' } | ForEach-Object { $_.name })
  $other = @($snap.uninsFiles | Where-Object { $_.name -notmatch '^unins\d+\.(exe|dat)$' } | ForEach-Object { $_.name })
  $exe = if ($exes.Count -eq 1) { $exes[0] } else { '' }
  $dat = if ($dats.Count -eq 1) { $dats[0] } else { '' }
  $datBytes = 0; $exeBytes = 0
  foreach ($f in $snap.uninsFiles) { if ($f.name -eq $dat -and $f.bytes) { $datBytes = [int64]$f.bytes }; if ($f.name -eq $exe -and $f.bytes) { $exeBytes = [int64]$f.bytes } }
  $single = ($exe -eq 'unins000.exe') -and ($dat -eq 'unins000.dat') -and ($exes.Count -eq 1) -and ($dats.Count -eq 1) -and ($other.Count -eq 0) -and ($datBytes -gt 1000) -and ($exeBytes -gt 1000000)
  return [ordered]@{ exe_names = $exes; dat_names = $dats; other_unins = $other; single_unins000 = $single; exe = $exe; dat = $dat; dat_bytes = $datBytes; exe_bytes = $exeBytes }
}
function Snap {
  $s = [ordered]@{ prefix = $false; lanc = $false; manifest = $false; manifestVersion = $null; uninsFiles = @(); registry = @(); regTarget = $null; menuTarget = $null; pathMan = @(); menu = @() }
  try {
    $P = Get-Prefix; $M = Join-Path $P 'install-manifest.json'; $L = Join-Path $P 'bin\lanc.exe'
    $s.prefix = (Test-Path -LiteralPath $P); $s.lanc = (Test-Path -LiteralPath $L); $s.manifest = (Test-Path -LiteralPath $M)
    if ($s.manifest) { try { $s.manifestVersion = (Get-Content -LiteralPath $M -Raw -ErrorAction Stop | ConvertFrom-Json).version } catch {} }
    try { $s.uninsFiles = @(Get-UninsFiles) } catch {}
    try { $s.registry = @(Get-ManRegAll) } catch {}
    try { if ($s.registry.Count -gt 0) { $s.regTarget = Get-RegTarget $s.registry[0].uninstallString } } catch {}
    try { $s.menuTarget = Get-ShortcutTarget } catch {}
    try { $s.pathMan = @(Get-PathMan) } catch {}
    try { $s.menu = @(Get-StartMenuMan) } catch {}
    $s['single'] = Check-Single $s
  } catch { Log ('Snap warning: ' + $_.Exception.Message) }
  return $s
}
function Remove-ManLeftovers {
  try { [void](Kill-ManProcesses) } catch {}
  try {
    $P = Get-Prefix
    if (Test-Path -LiteralPath $P) {
      $moved = $false
      for ($i = 0; $i -lt 4; $i++) { $bk = Join-Path (Split-Path -Parent $P) ('Man-b04-leftover-' + (Get-Date -Format 'HHmmss')); try { Move-Item -LiteralPath $P -Destination $bk -Force -ErrorAction Stop; Log ('cleanup: moved prefix -> ' + $bk); $moved = $true; break } catch { Log ('cleanup: move attempt ' + ($i + 1) + ' failed: ' + $_.Exception.Message); Start-Sleep -Milliseconds 800 } }
      if (-not $moved) { Log 'cleanup: WARN prefix not moved' }
    }
  } catch { Log ('cleanup prefix warning: ' + $_.Exception.Message) }
  try { Get-ChildItem 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall' -ErrorAction SilentlyContinue | ForEach-Object { try { $p = Get-ItemProperty $_.PSPath -ErrorAction SilentlyContinue; if ($p.DisplayName -and ($p.DisplayName -match 'Man Language')) { Remove-Item $_.PSPath -Recurse -Force -ErrorAction SilentlyContinue; Log ('cleanup: removed reg ' + $_.PSChildName) } } catch {} } } catch {}
  try { $menu = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Man Language'; if (Test-Path -LiteralPath $menu) { Remove-Item -LiteralPath $menu -Recurse -Force -ErrorAction SilentlyContinue; Log 'cleanup: removed Start Menu folder' } } catch {}
  try { $v = [Environment]::GetEnvironmentVariable('Path', 'User'); if ($v) { $nv = (@($v -split ';' | Where-Object { $_ -notmatch 'Programs\\Man\\bin' }) -join ';'); [Environment]::SetEnvironmentVariable('Path', $nv, 'User'); Log 'cleanup: filtered PATH' } } catch {}
  return (Get-Residual)
}
function Run-Uninstaller([string]$exe, [string]$tag, [int]$waitSec, [string]$method = 'registry-UninstallString-silent') {
  $log = Join-Path $OutDir ('unins-' + $script:RunMode + '-' + $tag + '.log')
  if ([string]::IsNullOrWhiteSpace($exe) -or -not (Test-Path -LiteralPath $exe)) { Log ("uninstall[$tag] SKIP missing exe: $exe"); return [ordered]@{ ran = $false; exe = $exe; method = $method; exit = $null } }
  Log ("uninstall[$tag] start ($method): $exe wait=${waitSec}s")
  $exit = -998; $timedOut = $false
  try { $p = Start-Process -FilePath $exe -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', ('/LOG=' + $log)) -PassThru; $w = Wait-Proc $p $waitSec; if ($w.killed) { $timedOut = $true; $exit = -999; Log ("uninstall[$tag] TIMEOUT ${waitSec}s -> kill") } else { $exit = $w.exit } } catch { $exit = -998; Log ("uninstall[$tag] EXCEPTION: " + $_.Exception.Message) }
  if ($timedOut) { [void](Kill-ManProcesses) }
  $t = 0; while ($t -lt 8) { $r = Get-Residual; if (Test-ResidualClean $r) { break }; Start-Sleep -Milliseconds 500; $t++ }
  $resd = Get-Residual; $clean = Test-ResidualClean $resd
  Log ("uninstall[$tag] done: exit=$exit timedOut=$timedOut poll=${t}x0.5s prefix=$($resd.prefix) uninsFiles=$(($resd.uninsFiles | ForEach-Object { $_.name }) -join ',') menu=$($resd.menu.Count) reg=$($resd.reg.Count) path=$($resd.pathMan.Count) clean=$clean")
  return [ordered]@{ ran = $true; exe = $exe; method = $method; exit = $exit; timedOut = $timedOut; log = $log; log_exists = (Test-Path -LiteralPath $log); residual = $resd; residual_clean = $clean }
}
function Interrupt-Install([string]$exe, [string]$tag) {
  Log ("[$tag] interrupt: start installer, poll unins*.exe names, kill setup+.tmp")
  $out = @{ sawUnins = $false; killed = @(); preSnap = $null; postSnap = $null }
  try {
    $p = Start-Process -FilePath $exe -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-') -PassThru
    $deadline = (Get-Date).AddSeconds($PollUninsSec)
    while ((Get-Date) -lt $deadline) { try { $names = @(Get-ChildItem -LiteralPath (Get-Prefix) -Filter 'unins*.exe' -ErrorAction SilentlyContinue); if ($names.Count -gt 0) { $out.sawUnins = $true; break } } catch {}; Start-Sleep -Milliseconds 100 }
    Start-Sleep -Milliseconds 150
    $killed = @(); try { Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -match '^ManLang-Setup|^is-|^_iu' } | ForEach-Object { $killed += ($_.ProcessName + ':' + $_.Id); try { Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue } catch {} } } catch {}
    $out.killed = $killed; Start-Sleep -Seconds 2
    $out.postSnap = (Snap)
  } catch { Log ("[$tag] interrupt warning: " + $_.Exception.Message) }
  Log ("[$tag] interrupted: sawUnins=$($out.sawUnins) unins=$(($out.postSnap.uninsFiles | ForEach-Object { $_.name }) -join ',') manifest=$($out.postSnap.manifest)")
  for ($i = 0; $i -lt 12; $i++) { $alive = @(Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -match '^ManLang-Setup|^is-|^_iu|^unins\d+$' }); if ($alive.Count -eq 0) { break }; Start-Sleep -Milliseconds 300 }
  return $out
}
function Reinstall-New([string]$tag) {
  $run = $null; $attempts = 0
  for ($try = 1; $try -le 2; $try++) { $attempts = $try; Log ("[$tag] reinstall new installer attempt $try"); try { [void](Kill-ManProcesses) } catch {}; Start-Sleep -Milliseconds 400; $run = Invoke-Silent $Installer $InstallTimeoutSec; if ($run.exit -eq 0) { break }; Log ("[$tag] reinstall attempt $try exit=$($run.exit); retry"); Start-Sleep -Seconds 2 }
  Start-Sleep -Milliseconds 1300
  $s = Snap
  Log ("[$tag] reinstalled: exit=$($run.exit) attempts=$attempts unins=$(($s.uninsFiles | ForEach-Object { $_.name + ':' + $_.bytes }) -join ',') regTarget=$($s.regTarget) menuTarget=$($s.menuTarget) single000=$($s.single.single_unins000)")
  return @{ run = $run; attempts = $attempts; snap = $s }
}
function New-ModeResult([string]$m) {
  return [ordered]@{
    schema = 'man-winfi-b04-p20b/v1'; mode = $m; label = 'P20b clean VM; repair-496 fixed full installer; verify; 2026-12-24'
    generated_at = (Get-Date).ToString('o'); criteria = 'single unins000.exe/.dat; registry & Start Menu targets = unins000.exe; uninstall exit0; prefix/unins/menu/reg/PATH all clean; fresh clean; dual or residual=FAIL'
    steps = [ordered]@{}; checks = [ordered]@{}; verdict = 'PENDING'; failed_checks = @()
  }
}
$modes = if ($Mode -eq 'All') { @('Fresh','A','B','L') } else { @($Mode) }
$summary = [ordered]@{ schema = 'man-winfi-b04-p20b-summary/v1'; at = (Get-Date).ToString('o'); modes = [ordered]@{}; installer = $null; old_installer = $null }
if (-not (Test-Path -LiteralPath $Installer)) { Write-Host ('FATAL: installer missing: ' + $Installer); exit 2 }
$summary.installer = @{ path = $Installer; bytes = (Get-Item -LiteralPath $Installer).Length; sha256 = (Get-FileHash -LiteralPath $Installer -Algorithm SHA256).Hash.ToLower() }
if (Test-Path -LiteralPath $OldInstaller) { $summary.old_installer = @{ path = $OldInstaller; bytes = (Get-Item -LiteralPath $OldInstaller).Length; sha256 = (Get-FileHash -LiteralPath $OldInstaller -Algorithm SHA256).Hash.ToLower() } } else { $summary.old_installer = @{ path = $OldInstaller; missing = $true } }
foreach ($m in $modes) {
  $script:RunMode = $m; $script:T0 = Get-Date
  $script:Progress = Join-Path $OutDir ("progress-$m.log"); Remove-Item -LiteralPath $script:Progress -Force -ErrorAction SilentlyContinue
  $script:Res = New-ModeResult $m
  Log ("=== mode $m start; installer sha=$($summary.installer.sha256.Substring(0,16)); budget ${ModeBudgetSec}s ===")
  $script:Res['env'] = @{ whoami = (& whoami 2>$null | Out-String).Trim(); admin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator); host = $env:COMPUTERNAME }
  $script:Res['installer'] = $summary.installer; $script:Res['old_installer'] = $summary.old_installer
  Save 'start'
  try {
    if (-not $NoAutoClean) { $script:Res.steps['pre_clean_before'] = @{ residual = (Get-Residual) }; $script:Res.steps['pre_clean_after'] = @{ residual = (Remove-ManLeftovers) }; Save 'pre_clean' } else { $b = Get-Residual; if (-not (Test-ResidualClean $b)) { throw 'baseline not clean (NoAutoClean)' } }
    if ($m -eq 'Fresh') {
      Log 'Fresh: install new fixed installer'
      $run = Invoke-Silent $Installer $InstallTimeoutSec; Start-Sleep -Milliseconds 1300; $snap = Snap
      $script:Res.steps['install'] = @{ run = $run; snap = $snap }; Save 'installed'
      $regExe = $null; if ($snap.regTarget) { $regExe = Split-Path -Leaf $snap.regTarget }; $menuExe = $null; if ($snap.menuTarget) { $menuExe = Split-Path -Leaf $snap.menuTarget }
      Log ("Fresh: installed rc=$($run.exit) single000=$($snap.single.single_unins000) unins=$(($snap.uninsFiles | ForEach-Object { $_.name }) -join ',') regExe=$regExe menuExe=$menuExe")
      $script:Res.checks['install_exit0'] = ($run.exit -eq 0)
      $script:Res.checks['single_unins000'] = [bool]$snap.single.single_unins000
      $script:Res.checks['registry_target_unins000'] = ($regExe -eq 'unins000.exe')
      $script:Res.checks['menu_target_unins000'] = ($menuExe -eq 'unins000.exe')
      if ($CheckIcons) { $ic = Get-IconChecks; $script:Res.steps['icons'] = $ic; Add-IconChecks $ic; Save 'icons' }
      $u = Run-Uninstaller $snap.regTarget 'fresh-registry' $UninstallWaitSec 'registry-UninstallString-silent'
      $script:Res.steps['uninstall'] = $u; Save 'uninstalled'
      $script:Res.checks['uninstall_exit0'] = ($u.exit -eq 0)
      $script:Res.checks['residual_clean'] = [bool]$u.residual_clean
    } elseif ($m -eq 'A' -or $m -eq 'B') {
      $ir = Interrupt-Install $Installer $m; $script:Res.steps['interrupted'] = $ir; Save 'interrupted'
      $re = Reinstall-New $m; $script:Res.steps['reinstalled'] = $re; Save 'reinstalled'
      $snap = $re.snap; $regExe = $null; if ($snap.regTarget) { $regExe = Split-Path -Leaf $snap.regTarget }; $menuExe = $null; if ($snap.menuTarget) { $menuExe = Split-Path -Leaf $snap.menuTarget }
      $script:Res.checks['interrupt_saw_unins'] = [bool]$ir.sawUnins
      $script:Res.checks['reinstall_exit0'] = ($re.run.exit -eq 0)
      $script:Res.checks['single_unins000'] = [bool]$snap.single.single_unins000
      $script:Res.checks['no_dual_or_extra_unins'] = (($snap.uninsFiles | Where-Object { $_.name -notin @('unins000.exe','unins000.dat') }).Count -eq 0)
      $script:Res.checks['registry_target_unins000'] = ($regExe -eq 'unins000.exe')
      $script:Res.checks['menu_target_unins000'] = ($menuExe -eq 'unins000.exe')
      Log ("${m}: pre-uninstall single000=$($snap.single.single_unins000) unins=$(($snap.uninsFiles | ForEach-Object { $_.name + ':' + $_.bytes }) -join ',') regExe=$regExe menuExe=$menuExe")
      if ($CheckIcons) { $ic = Get-IconChecks; $script:Res.steps['icons'] = $ic; Add-IconChecks $ic; Save 'icons' }
      if ($m -eq 'A') { $u = Run-Uninstaller $snap.regTarget 'registry-real' $UninstallWaitSec 'registry-UninstallString-silent' }
      else { $u = Run-Uninstaller $snap.menuTarget 'startmenu-real' $UninstallWaitSec 'shortcut-target-silent'; $u['interactive_click'] = $false; $u['note'] = 'v5 runs shortcut target /VERYSILENT (interactive click NOT done)' }
      $script:Res.steps['uninstall'] = $u; Save 'uninstalled'
      $script:Res.checks['uninstall_exit0'] = ($u.exit -eq 0)
      $script:Res.checks['residual_clean'] = [bool]$u.residual_clean
    } elseif ($m -eq 'L') {
      if (-not (Test-Path -LiteralPath $OldInstaller)) { throw ('OldInstaller missing for Legacy mode: ' + $OldInstaller) }
      Log 'L: interrupt OLD C3 installer (stale unins000) -> reinstall NEW fixed installer'
      $ir = Interrupt-Install $OldInstaller 'L-old'; $script:Res.steps['interrupted_old'] = $ir; Save 'interrupted_old'
      $re = Reinstall-New 'L-new'; $script:Res.steps['reinstalled_new'] = $re; Save 'reinstalled_new'
      $snap = $re.snap; $regExe = $null; if ($snap.regTarget) { $regExe = Split-Path -Leaf $snap.regTarget }; $menuExe = $null; if ($snap.menuTarget) { $menuExe = Split-Path -Leaf $snap.menuTarget }
      $script:Res.checks['old_interrupt_saw_unins'] = [bool]$ir.sawUnins
      $script:Res.checks['reinstall_exit0'] = ($re.run.exit -eq 0)
      $script:Res.checks['single_unins000'] = [bool]$snap.single.single_unins000
      $script:Res.checks['no_dual_or_extra_unins'] = (($snap.uninsFiles | Where-Object { $_.name -notin @('unins000.exe','unins000.dat') }).Count -eq 0)
      $script:Res.checks['registry_target_unins000'] = ($regExe -eq 'unins000.exe')
      $script:Res.checks['menu_target_unins000'] = ($menuExe -eq 'unins000.exe')
      Log ("L: after new reinstall single000=$($snap.single.single_unins000) unins=$(($snap.uninsFiles | ForEach-Object { $_.name + ':' + $_.bytes }) -join ',') regExe=$regExe menuExe=$menuExe")
      if ($CheckIcons) { $ic = Get-IconChecks; $script:Res.steps['icons'] = $ic; Add-IconChecks $ic; Save 'icons' }
      $u = Run-Uninstaller $snap.regTarget 'registry-real' $UninstallWaitSec 'registry-UninstallString-silent'
      $script:Res.steps['uninstall'] = $u; Save 'uninstalled'
      $script:Res.checks['uninstall_exit0'] = ($u.exit -eq 0)
      $script:Res.checks['residual_clean'] = [bool]$u.residual_clean
    }
    $script:Res.steps['cleanup'] = @{ residual = (Remove-ManLeftovers) }
    $script:Res['final'] = Get-Residual
    $script:Res.checks['final_clean'] = (Test-ResidualClean $script:Res['final'])
    $script:Res['finished_at'] = (Get-Date).ToString('o')
    $failed = @(); foreach ($k in $script:Res.checks.Keys) { if (-not $script:Res.checks[$k]) { $failed += $k } }
    $script:Res['failed_checks'] = $failed
    $script:Res['verdict'] = if ($failed.Count -eq 0) { 'PASS' } else { 'FAIL' }
    Log ("$m VERDICT=$($script:Res.verdict) failed=$(($failed -join ',') ) elapsed=$(Elapsed)s")
    Save 'final'
  } catch {
    $script:Res['error'] = [string]$_.Exception.Message; Log ('ERROR: ' + $script:Res['error'])
    try { $script:Res.steps['error_cleanup'] = @{ residual = (Remove-ManLeftovers) }; $script:Res['final'] = Get-Residual } catch {}
    $script:Res['verdict'] = 'ERROR'; Save 'error'
  }
  try { $script:Res['elapsed_s'] = (Elapsed); $finalPath = Join-Path $OutDir ("result-$m.json"); [System.IO.File]::WriteAllText($finalPath, ($script:Res | ConvertTo-Json -Depth 10), (New-Object System.Text.UTF8Encoding($false))); [System.IO.File]::WriteAllText((Join-Path $OutDir ("result-$m.partial.json")), ($script:Res | ConvertTo-Json -Depth 10), (New-Object System.Text.UTF8Encoding($false))); Log ("WROTE $finalPath (elapsed $(Elapsed)s)") } catch { Log ('final write warning: ' + $_.Exception.Message) }
  $summary.modes[$m] = @{ verdict = $script:Res.verdict; failed_checks = $script:Res.failed_checks; elapsed_s = $script:Res.elapsed_s; result = ("result-$m.json") }
  Log ("=== mode $m end (elapsed $(Elapsed)s) ===")
}
try { $summary['finished_at'] = (Get-Date).ToString('o'); [System.IO.File]::WriteAllText((Join-Path $OutDir 'summary.json'), ($summary | ConvertTo-Json -Depth 8), (New-Object System.Text.UTF8Encoding($false))); Log ('WROTE summary.json') } catch { Log ('summary write warning: ' + $_.Exception.Message) }
$all = @($summary.modes.Values | ForEach-Object { $_.verdict })
if ($all -contains 'FAIL' -or $all -contains 'ERROR') { exit 1 }
