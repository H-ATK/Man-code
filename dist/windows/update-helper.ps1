# D180 (spec ch.14 s3.9.10): update = uninstall the old version first, then install the new one.
#
# Called by dist/windows/inno.iss from InitializeSetup() BEFORE the new setup extracts any
# file.  It decides between three states:
#   * VALID OLD VERSION: install-manifest.json exists at a registered/target install root.
#     Run that install's own Inno uninstaller silently (/VERYSILENT), wait, then verify the
#     old install items are cleared (manifest, product payload, unins*, uninstall registry
#     entry, PATH entry, Start Menu/desktop shortcuts).  Any failure/residual -> abort the
#     new setup (exit != 0); never fall back to overwrite-install.
#   * INCOMPLETE / INTERRUPTED INSTALL: no install-manifest.json (e.g. B04: killed install
#     left stale unins000.exe/.dat).  Not a valid old version: do NOT run the stale
#     uninstaller and do NOT delete user files.  Clean only stale Inno bookkeeping
#     (unins*.exe/.dat in the target dir, stale AppId uninstall key when it points at the
#     target/missing dir) and let the new setup's [InstallDelete] replace known product
#     payload; fresh install then leaves a single unins and keeps user files.
#   * FRESH: nothing to do.
# A registered install at a DIFFERENT root without a manifest is unverifiable: abort and
# ask for manual cleanup (no overwrite, no guessed deletion).
#
# Exit codes: 0 = safe to continue installing; 2 = old uninstall failed/residual;
#             3 = unverifiable registered install / legacy mismatch; 1 = internal error.
# Log: %TEMP%\man-lang-update.log (append).  No user project/config files are deleted.

param(
    [Parameter(Mandatory = $true)][string]$AppDir,
    [string]$AppId = '{7A1F2C64-3B7E-4F2A-9C55-0D1E2B3A4C60}',
    [string]$EnvKey = 'Environment',
    [int]$UninstallTimeoutSec = 180
)

$ErrorActionPreference = 'Stop'
$script:LogPath = Join-Path $env:TEMP 'man-lang-update.log'
# Accept either "{GUID}" or the Inno directive-escaped "{{GUID}}".
if ($AppId.StartsWith('{{')) { $AppId = $AppId.Substring(1) }
if ($AppId.EndsWith('}}')) { $AppId = $AppId.Substring(0, $AppId.Length - 1) }
$script:Target = ''
$script:GroupDir = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Man Language'
$script:DesktopDir = [Environment]::GetFolderPath('Desktop')

function Write-Log([string]$Message) {
    $line = '[' + (Get-Date -Format 'yyyy-MM-dd HH:mm:ss') + '] ' + $Message
    try { Add-Content -LiteralPath $script:LogPath -Value $line -Encoding UTF8 } catch { }
    Write-Host $line
}

function Abort-Update([int]$Code, [string]$Message) {
    Write-Log ("D180 RESULT: ABORT (" + $Code + "): " + $Message)
    exit $Code
}

function Norm([string]$Path) {
    if ([string]::IsNullOrWhiteSpace($Path)) { return '' }
    $p = $Path.Trim().Trim('"')
    try { return [IO.Path]::GetFullPath($p).TrimEnd('\') } catch { return $p.TrimEnd('\') }
}

function Extract-ExePath([string]$Text) {
    if ([string]::IsNullOrWhiteSpace($Text)) { return '' }
    $t = $Text.Trim()
    if ($t.StartsWith('"')) {
        $i = $t.IndexOf('"', 1)
        if ($i -gt 0) { return $t.Substring(1, $i - 1) }
    }
    $m = [regex]::Match($t, '^(.+?\.exe)(\s|$)')
    if ($m.Success) { return $m.Groups[1].Value }
    return $t
}

function Reg-Open([string]$Hive, [string]$SubKey, [bool]$Writable = $false) {
    $h = if ($Hive -eq 'HKLM') { [Microsoft.Win32.Registry]::LocalMachine } else { [Microsoft.Win32.Registry]::CurrentUser }
    if ($Writable) { return $h.OpenSubKey($SubKey, $true) }
    return $h.OpenSubKey($SubKey, $false)
}

function Reg-Get([string]$Hive, [string]$SubKey, [string]$Name) {
    $k = $null
    try {
        $k = Reg-Open $Hive $SubKey
        if ($null -eq $k) { return '' }
        $v = $k.GetValue($Name, '', [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
        if ($null -eq $v) { return '' }
        return [string]$v
    } finally {
        if ($null -ne $k) { $k.Close() }
    }
}

function Reg-DeleteKeyTree([string]$Hive, [string]$SubKey) {
    try {
        $h = if ($Hive -eq 'HKLM') { [Microsoft.Win32.Registry]::LocalMachine } else { [Microsoft.Win32.Registry]::CurrentUser }
        $h.DeleteSubKeyTree($SubKey, $false)
        Write-Log ("D180 removed registry key " + $Hive + "\" + $SubKey)
    } catch {
        Write-Log ("D180 warn: could not remove " + $Hive + "\" + $SubKey + ": " + $_.Exception.Message)
    }
}

function Reg-DeleteValue([string]$Hive, [string]$SubKey, [string]$Name) {
    $k = $null
    try {
        $k = Reg-Open $Hive $SubKey $true
        if ($null -eq $k) { return }
        if ($k.GetValueNames() -contains $Name) {
            $k.DeleteValue($Name, $false)
            Write-Log ("D180 removed registry value " + $Hive + "\" + $SubKey + "\" + $Name)
        }
    } catch {
        Write-Log ("D180 warn: could not remove value " + $Hive + "\" + $SubKey + "\" + $Name + ": " + $_.Exception.Message)
    } finally {
        if ($null -ne $k) { $k.Close() }
    }
}

function Get-UninsKeyPath() { return 'Software\Microsoft\Windows\CurrentVersion\Uninstall\' + $AppId + '_is1' }

function Get-UninsEntry([string]$Hive) {
    $key = Get-UninsKeyPath
    $loc = Reg-Get $Hive $key 'InstallLocation'
    $us = Reg-Get $Hive $key 'UninstallString'
    $qs = Reg-Get $Hive $key 'QuietUninstallString'
    $dn = Reg-Get $Hive $key 'DisplayName'
    if ($loc -eq '' -and $us -eq '' -and $qs -eq '' -and $dn -eq '') { return $null }
    $root = ''
    if ($loc -ne '') { $root = Norm $loc }
    elseif ($us -ne '') { $root = Norm ([IO.Path]::GetDirectoryName((Extract-ExePath $us))) }
    return [pscustomobject]@{ Hive = $Hive; Root = $root; UninstallString = $us; QuietUninstallString = $qs; DisplayName = $dn }
}

function Get-UninsEntries() {
    $list = @()
    foreach ($h in @('HKCU', 'HKLM')) {
        $e = Get-UninsEntry $h
        if ($null -ne $e) { $list += $e }
    }
    return $list
}

function Get-LegacyInstallDir() { return (Reg-Get 'HKCU' 'Software\ManLanguage' 'InstallDir') }

function Get-InnoFiles([string]$Root) {
    $out = @()
    if (-not (Test-Path -LiteralPath $Root)) { return $out }
    foreach ($f in @(Get-ChildItem -LiteralPath $Root -Force -File -ErrorAction SilentlyContinue)) {
        if ($f.Name -match '^unins...\.(exe|dat)$') { $out += $f.FullName }
    }
    return $out
}

function Get-Markers([string]$Root) {
    $m = @()
    if (-not (Test-Path -LiteralPath $Root)) { return $m }
    foreach ($rel in @('install-manifest.json', 'bin\lanc.exe', 'lib\man', 'targets', 'man.ico', 'README.md',
                       'mans.toml', 'mans.lock', 'manifest.json', 'LICENSE', 'sbom.spdx.json',
                       'manifest-helper.ps1', 'manifest-helper.log', 'manifest-helper.error.txt')) {
        if (Test-Path -LiteralPath (Join-Path $Root $rel)) { $m += $rel }
    }
    if (@(Get-InnoFiles $Root).Count -gt 0) { $m += 'unins*' }
    return $m
}

function Test-HasManifest([string]$Root) {
    if ([string]::IsNullOrWhiteSpace($Root)) { return $false }
    return (Test-Path -LiteralPath (Join-Path $Root 'install-manifest.json'))
}

function Get-Residual([string]$Root) {
    $res = @()
    if (-not (Test-Path -LiteralPath $Root)) { return $res }
    foreach ($rel in @('install-manifest.json', 'bin\lanc.exe', 'man.ico', 'README.md', 'mans.toml', 'mans.lock',
                       'manifest.json', 'LICENSE', 'sbom.spdx.json', 'manifest-helper.ps1',
                       'manifest-helper.log', 'manifest-helper.error.txt')) {
        if (Test-Path -LiteralPath (Join-Path $Root $rel)) { $res += $rel }
    }
    foreach ($d in @('bin', 'lib\man', 'targets')) {
        $p = Join-Path $Root $d
        if (Test-Path -LiteralPath $p) {
            $n = @(Get-ChildItem -LiteralPath $p -Force -ErrorAction SilentlyContinue | Measure-Object).Count
            if ($n -gt 0) { $res += ($d + '\*') }
        }
    }
    foreach ($f in @(Get-InnoFiles $Root)) { $res += ('unins-file:' + [IO.Path]::GetFileName($f)) }
    return $res
}

function Get-ShortcutResidual() {
    $res = @()
    if (Test-Path -LiteralPath $script:GroupDir) {
        foreach ($pat in @('Uninstall*.lnk', 'Man Language Docs.lnk')) {
            foreach ($f in @(Get-ChildItem -LiteralPath $script:GroupDir -Filter $pat -Force -ErrorAction SilentlyContinue)) {
                $res += ('startmenu:' + $f.Name)
            }
        }
    }
    if (Test-Path -LiteralPath $script:DesktopDir) {
        $d = Join-Path $script:DesktopDir 'Man Language Docs.lnk'
        if (Test-Path -LiteralPath $d) { $res += 'desktop:Man Language Docs.lnk' }
    }
    return $res
}

function Get-PathEntries() {
    $k = $null
    try {
        $k = Reg-Open 'HKCU' $EnvKey
        if ($null -eq $k) { return @() }
        $v = $k.GetValue('Path', '', [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
        if ($null -eq $v -or [string]$v -eq '') { return @() }
        return @(([string]$v) -split ';' | Where-Object { $_ -ne '' })
    } finally {
        if ($null -ne $k) { $k.Close() }
    }
}

function Test-PathHasDir([string]$Dir) {
    $d = (Norm $Dir)
    foreach ($e in @(Get-PathEntries)) {
        if ((Norm $e) -ieq $d) { return $true }
    }
    return $false
}

function Remove-PathDir([string]$Dir) {
    $d = (Norm $Dir)
    $k = $null
    try {
        $k = Reg-Open 'HKCU' $EnvKey $true
        if ($null -eq $k) { return }
        if (-not ($k.GetValueNames() -contains 'Path')) { return }
        $kind = $k.GetValueKind('Path')
        $v = $k.GetValue('Path', '', [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
        if ($null -eq $v) { return }
        $parts = @(([string]$v) -split ';')
        $kept = @()
        $changed = $false
        foreach ($p in $parts) {
            if ($p -ne '' -and (Norm $p) -ieq $d) { $changed = $true; continue }
            $kept += $p
        }
        if ($changed) {
            $newVal = ($kept -join ';')
            if ($kind -eq [Microsoft.Win32.RegistryValueKind]::ExpandString) {
                $k.SetValue('Path', $newVal, [Microsoft.Win32.RegistryValueKind]::ExpandString)
            } else {
                $k.SetValue('Path', $newVal, [Microsoft.Win32.RegistryValueKind]::String)
            }
            Write-Log ("D180 removed exact PATH entry: " + $Dir)
        }
    } catch {
        Write-Log ("D180 warn: could not clean PATH entry " + $Dir + ": " + $_.Exception.Message)
    } finally {
        if ($null -ne $k) { $k.Close() }
    }
}

function Find-OldUninstaller([string]$Root, $Entries) {
    $cands = @()
    foreach ($e in @($Entries)) {
        if ($e.Root -ieq (Norm $Root)) {
            foreach ($s in @($e.UninstallString, $e.QuietUninstallString)) {
                $p = Extract-ExePath $s
                if ($p -ne '' -and (Test-Path -LiteralPath $p)) { $cands += $p }
            }
        }
    }
    foreach ($f in @(Get-InnoFiles $Root)) {
        if ($f -match '\.exe$') { $cands += $f }
    }
    $seen = @{}
    foreach ($c in $cands) {
        $n = Norm $c
        if ($seen.ContainsKey($n)) { continue }
        $seen[$n] = $true
        if (Test-Path -LiteralPath $c) {
            $len = (Get-Item -LiteralPath $c -ErrorAction SilentlyContinue).Length
            if ($len -gt 0) { return $c }
            Write-Log ("D180 skip empty/truncated old uninstaller: " + $c)
        }
    }
    return ''
}

function Test-OldCleared([string]$Root) {
    $deadline = (Get-Date).AddSeconds(20)
    while ($true) {
        $res = @(Get-Residual $Root)
        $reg = @()
        foreach ($e in @(Get-UninsEntries)) {
            if ($e.Root -ieq (Norm $Root)) { $reg += ('uninstall-key:' + $e.Hive) }
        }
        $lnk = @(Get-ShortcutResidual)
        $path = @()
        if (Test-PathHasDir (Join-Path $Root 'bin')) { $path += 'PATH:old-bin' }
        if ($res.Count -eq 0 -and $reg.Count -eq 0 -and $lnk.Count -eq 0 -and $path.Count -eq 0) {
            return @{ ok = $true; residual = @() }
        }
        if ((Get-Date) -ge $deadline) {
            return @{ ok = $false; residual = @($res + $reg + $lnk + $path) }
        }
        Start-Sleep -Milliseconds 300
    }
}

function Remove-StaleTargetInno() {
    $removed = 0
    foreach ($f in @(Get-InnoFiles $script:Target)) {
        try { Remove-Item -LiteralPath $f -Force -ErrorAction Stop; $removed++ } catch { Write-Log ("D180 warn: could not remove stale " + $f + ": " + $_.Exception.Message) }
    }
    if ($removed -gt 0) { Write-Log ("D180 removed " + $removed + " stale Inno uninstaller file(s) in target (incomplete install)") }
}

function Clear-IncompleteState([string]$Reason) {
    Write-Log ("D180 incomplete/no-manifest state: " + $Reason + " -> clean stale Inno bookkeeping only")
    $t = Norm $script:Target
    $legacy = Get-LegacyInstallDir
    foreach ($e in @(Get-UninsEntries)) {
        if ($e.Root -eq '' -or $e.Root -ieq $t) {
            Reg-DeleteKeyTree $e.Hive (Get-UninsKeyPath)
        } elseif (Test-Path -LiteralPath $e.Root) {
            $m = @(Get-Markers $e.Root)
            if ($m.Count -gt 0) {
                Abort-Update 3 ("found a registered Man Language install without install-manifest.json at " + $e.Root + " (" + ($m -join ',') + "); refusing to overwrite/guess. Remove it manually, then retry.")
            }
            Reg-DeleteKeyTree $e.Hive (Get-UninsKeyPath)
        } else {
            Reg-DeleteKeyTree $e.Hive (Get-UninsKeyPath)
        }
    }
    if ($legacy -ne '') {
        $ln = Norm $legacy
        if ($ln -eq $t -or -not (Test-Path -LiteralPath $ln)) {
            Reg-DeleteValue 'HKCU' 'Software\ManLanguage' 'InstallDir'
        } else {
            Abort-Update 3 ("legacy ManLanguage InstallDir points to " + $legacy + " without a verifiable manifest; remove it manually, then retry.")
        }
    }
    Remove-StaleTargetInno
}

try {
    $script:Target = Norm $AppDir
    Write-Log ("=== D180 update-helper start: target=" + $script:Target + " appId=" + $AppId + " envKey=" + $EnvKey + " ===")

    $entries = @(Get-UninsEntries)
    $legacy = Get-LegacyInstallDir
    $cands = @()
    foreach ($e in $entries) { if ($e.Root -ne '') { $cands += $e.Root } }
    if ($legacy -ne '') { $cands += (Norm $legacy) }
    $cands += $script:Target
    $roots = @()
    foreach ($c in $cands) {
        $n = Norm $c
        if ($n -eq '') { continue }
        if ($roots -notcontains $n) { $roots += $n }
    }
    $valid = @()
    foreach ($r in $roots) {
        if (Test-HasManifest $r) { $valid += $r }
    }
    Write-Log ("D180 candidates: " + ($roots -join ' | '))
    Write-Log ("D180 valid old roots (install-manifest.json present): " + ($(if ($valid.Count -gt 0) { $valid -join ' | ' } else { '<none>' })))

    if ($valid.Count -eq 0) {
        Clear-IncompleteState 'no install-manifest.json at any candidate root'
        Write-Log 'D180 RESULT: OK (no valid old version; fresh install may proceed)'
        exit 0
    }

    # Uninstall each valid old root.  Registry-pointed roots first, target last.
    $ordered = @()
    foreach ($e in $entries) { if ($e.Root -ne '' -and ($valid -contains $e.Root) -and ($ordered -notcontains $e.Root)) { $ordered += $e.Root } }
    foreach ($v in $valid) { if ($ordered -notcontains $v) { $ordered += $v } }

    foreach ($old in $ordered) {
        if (-not (Test-HasManifest $old)) { continue }
        $unins = Find-OldUninstaller $old $entries
        if ($unins -eq '') {
            Abort-Update 2 ("valid old install at " + $old + " has no usable Inno uninstaller (unins*.exe); cannot perform D180 uninstall-first. Remove it manually, then retry.")
        }
        Write-Log ("D180 uninstalling old version at " + $old + " via " + $unins)
        $p = Start-Process -FilePath $unins -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-') -PassThru -WindowStyle Hidden
        if ($null -eq $p) { Abort-Update 2 ("could not start old uninstaller: " + $unins) }
        if (-not $p.WaitForExit($UninstallTimeoutSec * 1000)) {
            try { $p.Kill() } catch { }
            Abort-Update 2 ("old uninstaller timed out after " + $UninstallTimeoutSec + "s: " + $unins)
        }
        Write-Log ("D180 old uninstaller exit code: " + $p.ExitCode)
        if ($p.ExitCode -ne 0) {
            Abort-Update 2 ("old uninstaller failed with exit code " + $p.ExitCode + ": " + $unins + "; no new version installed.")
        }
        # PATH should be removed by the old uninstaller; clean exact leftover entries and verify.
        if (Test-PathHasDir (Join-Path $old 'bin')) { Remove-PathDir (Join-Path $old 'bin') }
        $chk = Test-OldCleared $old
        if (-not $chk.ok) {
            Abort-Update 2 ("old install at " + $old + " is not cleared after uninstall: " + ($chk.residual -join ', ') + "; no new version installed.")
        }
        Write-Log ("D180 old install cleared: " + $old)
    }

    # Post-uninstall global checks: uninstall entries, legacy key, PATH, shortcuts.
    foreach ($e in @(Get-UninsEntries)) {
        if ($valid -contains $e.Root -or ($e.Root -eq '')) {
            Abort-Update 2 ("uninstall registry entry remains after old uninstall (" + $e.Hive + "): " + $e.Root)
        }
    }
    $legacy2 = Get-LegacyInstallDir
    if ($legacy2 -ne '') {
        $ln = Norm $legacy2
        if ($valid -contains $ln -or -not (Test-Path -LiteralPath $ln)) {
            Reg-DeleteValue 'HKCU' 'Software\ManLanguage' 'InstallDir'
        } else {
            Abort-Update 3 ("legacy ManLanguage InstallDir still points to " + $legacy2 + "; remove it manually, then retry.")
        }
    }
    foreach ($old in $ordered) {
        if (Test-PathHasDir (Join-Path $old 'bin')) {
            Remove-PathDir (Join-Path $old 'bin')
            if (Test-PathHasDir (Join-Path $old 'bin')) { Abort-Update 2 ("old PATH entry remains: " + $old + "\bin") }
        }
    }
    $lnks = @(Get-ShortcutResidual)
    if ($lnks.Count -gt 0) { Abort-Update 2 ("old shortcuts remain: " + ($lnks -join ', ')) }

    # Target dir: remove stale Inno unins files from an incomplete/older state (only Inno-style
    # unins???.exe/.dat; never user files).  New setup's [InstallDelete] also does this.
    if ($valid -notcontains $script:Target) { Remove-StaleTargetInno }

    Write-Log 'D180 RESULT: OK (old version uninstalled and verified cleared; new install may proceed)'
    exit 0
} catch {
    Write-Log ("D180 RESULT: ABORT (internal error): " + $_.Exception.Message + ' @ ' + $_.ScriptStackTrace)
    exit 1
}
