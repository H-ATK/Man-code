# Man Language toolchain -- Windows portable installer (zip/portable layout).
#
# D61 (spec ch.14 s3.9.4.1): every install writes <root>\install-manifest.json;
# -Uninstall deletes ONLY what the manifest lists (files/dirs + the user PATH entry
# this installer added), never user files, never follows junctions/reparse points,
# and is repeatable. This is the testable stand-in for the Inno installer; Inno
# will follow the same manifest schema.
#
# Usage:
#   powershell -File install.ps1 [-Prefix <dir>] [-ModifyPath]
#   powershell -File install.ps1 -Force          # upgrade (old manifest cleaned first)
#   powershell -File install.ps1 -Uninstall
#
# Default prefix: %LOCALAPPDATA%\Man (per-user, no admin).
# -ModifyPath appends <root>\bin to the USER PATH (HKCU\Environment) only.
# Tests point MAN_INSTALL_PATH_KEY at a scratch registry key to stay isolated.
param(
    [string]$Prefix = (Join-Path $env:LOCALAPPDATA 'Man'),
    [switch]$Force,
    [switch]$ModifyPath,
    [switch]$Uninstall
)

$ErrorActionPreference = 'Stop'

$Root = [IO.Path]::GetFullPath($Prefix)
$Stage = $PSScriptRoot
$ManifestPath = Join-Path $Root 'install-manifest.json'
$BinDir = Join-Path $Root 'bin'
$PathKey = if ($env:MAN_INSTALL_PATH_KEY) { $env:MAN_INSTALL_PATH_KEY } else { 'HKCU:\Environment' }
$sep = [IO.Path]::DirectorySeparatorChar

function Fail([string]$Message) {
    Write-Host "error: $Message" -ForegroundColor Red
    exit 1
}

function Warn([string]$Message) {
    Write-Host "warning: $Message" -ForegroundColor Yellow
}

function JsonEscape([string]$Text) {
    # ConvertTo-Json handles escaping; this helper is only for diagnostics.
    return $Text
}

function Test-SafeRelative([string]$Rel) {
    if ([string]::IsNullOrWhiteSpace($Rel)) { return $false }
    $r = $Rel -replace '/', '\'
    if ($r.StartsWith('\')) { return $false }
    if ($r -match '^[A-Za-z]:') { return $false }
    foreach ($part in ($r -split '\\')) {
        if ($part -eq '..') { return $false }
    }
    return $true
}

function Resolve-InRoot([string]$Rel) {
    if (-not (Test-SafeRelative $Rel)) { return $null }
    $full = [IO.Path]::GetFullPath((Join-Path $Root ($Rel -replace '/', '\')))
    $prefix = $Root.TrimEnd('\') + '\'
    if (-not $full.StartsWith($prefix, [StringComparison]::OrdinalIgnoreCase)) { return $null }
    return $full
}

function Get-UserPathValue {
    $item = Get-ItemProperty -Path $PathKey -Name Path -ErrorAction SilentlyContinue
    if ($null -eq $item -or $null -eq $item.Path) { return $null }
    return [string]$item.Path
}

function Set-UserPathValue([string]$Value) {
    $sub = $PathKey -replace '^HKCU:\\', ''
    $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey($sub, $true)
    if ($null -eq $key) {
        New-Item -Path $PathKey -Force | Out-Null
        $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey($sub, $true)
    }
    if ($null -eq $key) { Fail "cannot open registry key $PathKey" }
    $kind = [Microsoft.Win32.RegistryValueKind]::String
    if ($key.GetValueNames() -contains 'Path') {
        $kind = $key.GetValueKind('Path')
        if ($kind -ne [Microsoft.Win32.RegistryValueKind]::String -and
            $kind -ne [Microsoft.Win32.RegistryValueKind]::ExpandString) {
            $kind = [Microsoft.Win32.RegistryValueKind]::String
        }
    }
    $key.SetValue('Path', $Value, $kind)
    $key.Close()
}

function Remove-UserPathValue {
    $sub = $PathKey -replace '^HKCU:\\', ''
    $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey($sub, $true)
    if ($null -eq $key) { return }
    if ($key.GetValueNames() -contains 'Path') { $key.DeleteValue('Path', $false) }
    $key.Close()
}

function Add-PathEntry([string]$Entry) {
    $current = Get-UserPathValue
    $existed = $null -ne $current
    if ([string]::IsNullOrEmpty($current)) { $current = '' }
    $present = $false
    foreach ($part in ($current -split ';')) {
        if ($part -ne '' -and $part.TrimEnd('\') -ieq $Entry.TrimEnd('\')) { $present = $true; break }
    }
    if (-not $present) {
        $next = if ($current -eq '') { $Entry } else { $current.TrimEnd(';') + ';' + $Entry }
        Set-UserPathValue $next
    }
    return $existed
}

function Remove-PathEntry([string]$Entry, [bool]$PreviousExisted) {
    $current = Get-UserPathValue
    if ($null -eq $current) { return }
    $kept = @()
    foreach ($part in ($current -split ';')) {
        if ($part -eq '') { continue }
        if ($part.TrimEnd('\') -ieq $Entry.TrimEnd('\')) { continue }
        $kept += $part
    }
    $next = $kept -join ';'
    if ($next -eq '' -and -not $PreviousExisted) {
        Remove-UserPathValue
    } else {
        Set-UserPathValue $next
    }
}

# F-02 (2026-12-22): read an *installed* manifest defensively. A corrupt/truncated/hostile
# install-manifest.json must never be partially trusted: uninstall/upgrade refuse before
# deleting anything (fail-closed, clear message) instead of throwing a bare JSON error.
function Read-InstalledManifest([string]$ManifestFile) {
    if (-not (Test-Path -LiteralPath $ManifestFile)) { return $null }
    try {
        $m = [IO.File]::ReadAllText($ManifestFile, [Text.Encoding]::UTF8) | ConvertFrom-Json
    } catch { return $null }
    return $m
}

function Test-InstalledManifestShape($m) {
    if ($null -eq $m) { return $false }
    if ($m.schema -ne 1) { return $false }
    if ("$($m.product)" -ne 'man-lang') { return $false }
    if ($null -eq $m.files) { return $false }
    return $true
}

function Uninstall-FromManifest([string]$ManifestFile) {
    if (-not (Test-Path -LiteralPath $ManifestFile)) { return }
    $m = Read-InstalledManifest $ManifestFile
    if (-not (Test-InstalledManifestShape $m)) {
        Fail "$ManifestFile is corrupt or not a Man install manifest (schema=1 / product=man-lang / files expected); refusing to guess or delete anything. Remove manually: $Root"
    }

    # 1) user PATH entries this installer added
    foreach ($pe in @($m.path_entries)) {
        if ($null -eq $pe) { continue }
        if ($pe.scope -ne 'user' -or [string]::IsNullOrEmpty($pe.value)) { continue }
        $previousExisted = $true
        if ($null -ne $pe.previous_existed) { $previousExisted = [bool]$pe.previous_existed }
        Remove-PathEntry ([string]$pe.value) $previousExisted
    }

    # 2) files (ReparsePoint = delete the link itself; never follow it)
    foreach ($f in @($m.files)) {
        if ($null -eq $f) { continue }
        $full = Resolve-InRoot ([string]$f.path)
        if ($null -eq $full) { Warn "refusing unsafe manifest path: $($f.path)"; continue }
        if (Test-Path -LiteralPath $full) {
            try { Remove-Item -LiteralPath $full -Force -Recurse:$false -ErrorAction Stop }
            catch { Warn "could not remove: $full" }
        }
    }

    # 3) manifest last (spec s3.9.4.1)
    try { Remove-Item -LiteralPath $ManifestFile -Force -ErrorAction Stop }
    catch { Warn "could not remove: $ManifestFile" }

    # 4) dirs, deepest first; non-recursive and never through a reparse point
    $dirs = @($m.dirs) | Where-Object { $_ -ne $null -and -not [string]::IsNullOrEmpty([string]$_) }
    $dirs = $dirs | Sort-Object { ([string]$_).Length } -Descending
    foreach ($d in $dirs) {
        $full = Resolve-InRoot ([string]$d)
        if ($null -eq $full) { continue }
        $item = Get-Item -LiteralPath $full -Force -ErrorAction SilentlyContinue
        if ($null -eq $item) { continue }
        if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) { continue }
        try { [IO.Directory]::Delete($full, $false) } catch { }
    }

    # 5) the install root itself, only when this installer created it and it is empty
    if ($m.created_root -eq $true -and (Test-Path -LiteralPath $Root)) {
        $left = @(Get-ChildItem -LiteralPath $Root -Force -ErrorAction SilentlyContinue)
        if ($left.Count -eq 0) {
            try { [IO.Directory]::Delete($Root, $false) } catch { }
        }
    }
}

if ($Uninstall) {
    if (-not (Test-Path -LiteralPath $ManifestPath)) {
        if (Test-Path -LiteralPath (Join-Path $BinDir 'lanc.exe')) {
            Fail "no $ManifestPath (pre-D61 install?). Refusing to guess. Remove manually: $Root"
        }
        Write-Host "nothing to uninstall"
        exit 0
    }
    Uninstall-FromManifest $ManifestPath
    Write-Host "uninstalled: files listed in $ManifestPath are gone (user files kept)."
    exit 0
}

# ---------------------------------------------------------------- install

$StageLanc = Join-Path $Stage 'bin\lanc.exe'
if (-not (Test-Path -LiteralPath $StageLanc)) {
    Fail "$StageLanc not found -- run this from an unpacked portable package"
}
$StageManifest = Join-Path $Stage 'manifest.json'
if (-not (Test-Path -LiteralPath $StageManifest)) {
    Fail "$StageManifest missing -- the package is incomplete"
}

# --- F-02: package integrity preflight (fail-closed; runs BEFORE any existing install is touched) ---
# A corrupted/truncated/incomplete package must never overwrite a working install, and must never
# be installed half-way. Checks: manifest parses, product=man-lang, version present, files list
# non-empty with sha256 for each, every listed file exists inside the package dir with matching
# sha256, bin/lanc.exe is listed and looks like a PE binary (MZ), and no path escapes the package.
try {
    $pkg = [IO.File]::ReadAllText($StageManifest, [Text.Encoding]::UTF8) | ConvertFrom-Json
} catch {
    Fail "manifest.json is not valid JSON -- package is corrupt; refusing to install (existing install untouched)"
}
if ($null -eq $pkg -or "$($pkg.product)" -ne 'man-lang') {
    Fail "manifest.json product is not 'man-lang' -- refusing to install (existing install untouched)"
}
if ([string]::IsNullOrWhiteSpace("$($pkg.version)")) {
    Fail "manifest.json has no version -- package is incomplete; refusing to install (existing install untouched)"
}
$stageFiles = @($pkg.files)
if ($stageFiles.Count -eq 0) {
    Fail "manifest.json lists no files -- package is incomplete; refusing to install (existing install untouched)"
}
$sep = [IO.Path]::DirectorySeparatorChar
$stagePrefix = ([IO.Path]::GetFullPath($Stage)).TrimEnd($sep) + $sep
$hasLanc = $false
foreach ($sf in $stageFiles) {
    $rel = [string]$sf.path
    if ([string]::IsNullOrWhiteSpace($rel)) {
        Fail "manifest.json has a file entry without path -- refusing to install (existing install untouched)"
    }
    $candidate = $rel.Replace('/', $sep)
    if ([IO.Path]::IsPathRooted($candidate)) {
        Fail "manifest.json entry is absolute (escapes package dir): $rel -- refusing to install (existing install untouched)"
    }
    $fullAbs = [IO.Path]::GetFullPath((Join-Path $Stage $candidate))
    if (-not $fullAbs.StartsWith($stagePrefix, [StringComparison]::OrdinalIgnoreCase)) {
        Fail "manifest.json entry escapes the package dir: $rel -- refusing to install (existing install untouched)"
    }
    if (-not (Test-Path -LiteralPath $fullAbs)) {
        Fail "package file missing: $rel -- refusing to install (existing install untouched)"
    }
    $exp = ([string]$sf.sha256).ToLower()
    if ($exp.Length -ne 64 -or ($exp -notmatch '^[0-9a-f]{64}$')) {
        Fail "manifest.json entry has no valid sha256: $rel -- refusing to install (existing install untouched)"
    }
    $act = (Get-FileHash -LiteralPath $fullAbs -Algorithm SHA256).Hash.ToLower()
    if ($act -ne $exp) {
        Fail "package file corrupted (sha256 mismatch): $rel -- refusing to install (existing install untouched)"
    }
    if ($rel -eq 'bin/lanc.exe' -or $rel -eq 'bin\lanc.exe') { $hasLanc = $true }
}
if (-not $hasLanc) {
    Fail "manifest.json does not list bin/lanc.exe -- package is incomplete; refusing to install (existing install untouched)"
}
$fsHead = [IO.File]::OpenRead($StageLanc)
try {
    $magic = New-Object byte[] 2
    $nRead = $fsHead.Read($magic, 0, 2)
} finally { $fsHead.Close() }
if ($nRead -lt 2 -or $magic[0] -ne 0x4D -or $magic[1] -ne 0x5A) {
    Fail "bin/lanc.exe is not a PE executable (missing MZ header) -- package is corrupt; refusing to install (existing install untouched)"
}
Write-Host "package preflight ok: version=$($pkg.version) files=$($stageFiles.Count) sha256+PE verified"

$upgrade = $false
$backupDir = ''
$backupFiles = @()
$oldManifestObj = $null
if ((Test-Path -LiteralPath $ManifestPath) -or (Test-Path -LiteralPath (Join-Path $BinDir 'lanc.exe'))) {
    if (-not $Force) {
        Fail "$Root already exists (use -Force to upgrade, -Uninstall to remove)"
    }
    if (-not (Test-Path -LiteralPath $ManifestPath)) {
        Fail "existing install has no install-manifest.json; refusing to guess. Remove manually: $Root"
    }
    $oldManifestObj = Read-InstalledManifest $ManifestPath
    if (-not (Test-InstalledManifestShape $oldManifestObj)) {
        Fail "$ManifestPath is corrupt or not a Man install manifest (schema=1 / product=man-lang / files expected); refusing to guess or delete anything. Remove manually: $Root"
    }
    # F-02 (2026-12-22): transactional upgrade. Copy the old install (manifest + all listed
    # files that still exist) to a temp backup BEFORE deleting anything. If removing the old
    # install or copying the new payload fails (disk full / permission / read-only / conflict /
    # interrupt), roll back to the backup so a failed upgrade never leaves the user without the
    # previous working version. (Hard power-loss is still not journaled -- see F-02 remainder.)
    $upgrade = $true
    $backupDir = Join-Path $env:TEMP ("man-upgrade-backup-" + [Guid]::NewGuid().ToString('N').Substring(0, 8))
    New-Item -ItemType Directory -Path (Join-Path $backupDir 'files') -Force | Out-Null
    Copy-Item -LiteralPath $ManifestPath -Destination (Join-Path $backupDir 'install-manifest.json') -Force
    foreach ($of in @($oldManifestObj.files)) {
        if ($null -eq $of) { continue }
        $relO = ([string]$of.path).Replace('/', $sep)
        if ([string]::IsNullOrWhiteSpace($relO)) { continue }
        $srcO = Join-Path $Root $relO
        if (Test-Path -LiteralPath $srcO -PathType Leaf) {
            $dstO = Join-Path (Join-Path $backupDir 'files') $relO
            $pdirO = Split-Path -Parent $dstO
            if ($pdirO -and -not (Test-Path -LiteralPath $pdirO)) { New-Item -ItemType Directory -Path $pdirO -Force | Out-Null }
            try {
                Copy-Item -LiteralPath $srcO -Destination $dstO -Force -ErrorAction Stop
                $backupFiles += $relO
            } catch {
                Remove-Item -LiteralPath $backupDir -Recurse -Force -ErrorAction SilentlyContinue
                Fail "could not back up the existing install ($relO); upgrade aborted, nothing changed: $($_.Exception.Message)"
            }
        }
    }
    Write-Host "upgrade: backed up previous install ($($backupFiles.Count) files) to $backupDir"
}

$version = [string]$pkg.version

$dirs = New-Object System.Collections.Generic.List[string]
$files = New-Object System.Collections.Generic.List[object]
$installedDest = @{}

function Record-Dir([string]$Full) {
    $rel = $Full.Substring($Root.TrimEnd($sep).Length).TrimStart($sep)
    if ($rel -eq '') { return }
    if (-not $dirs.Contains($rel)) { $dirs.Add($rel) }
}

# F-02 (2026-12-22, round 477): record EVERY newly created directory component, not just the leaf.
# `New-Item -Force` creates missing ancestors (lib, lib\man, lib\man\llvm, ...) in one call; the old
# code only recorded the leaf, so uninstall left empty intermediate directories behind for nested
# payloads (full package: lib/man/llvm/..., msvc/lib/...). Deepest-first removal then removes the skeleton.
function Ensure-Dir([string]$Full) {
    if (Test-Path -LiteralPath $Full) { return }
    $rootNorm = $Root.TrimEnd($sep)
    $missing = New-Object System.Collections.Generic.List[string]
    $cur = $Full
    while ($cur -and -not (Test-Path -LiteralPath $cur)) {
        if ($cur.Length -gt $rootNorm.Length) { $missing.Add($cur) }
        $parent = Split-Path -Parent $cur
        if (-not $parent -or $parent -eq $cur -or $parent.Length -lt $rootNorm.Length) { break }
        $cur = $parent
    }
    New-Item -ItemType Directory -Path $Full -Force | Out-Null
    foreach ($d in ($missing | Sort-Object { $_.Length })) { Record-Dir $d }
}

function Add-File([string]$Source, [string]$Destination) {
    $rel = $Destination.Substring($Root.TrimEnd($sep).Length).TrimStart($sep)
    $dir = Split-Path -Parent $Destination
    if ($dir) { Ensure-Dir $dir }
    Copy-Item -LiteralPath $Source -Destination $Destination -Force
    $hash = (Get-FileHash -LiteralPath $Destination -Algorithm SHA256).Hash.ToLower()
    $files.Add([ordered]@{ path = ($rel.Replace($sep, '/')); sha256 = $hash; kind = 'file' })
    $script:installedDest[$Destination.ToLower()] = $true
}

$rootCreated = -not (Test-Path -LiteralPath $Root)

$installErr = ''
try {
    if ($upgrade) {
        Write-Host "upgrade: removing the previous manifest-listed install"
        Uninstall-FromManifest $ManifestPath
    }

    Ensure-Dir $Root
    Ensure-Dir $BinDir

    # F-02: copy EVERY file listed in the validated package manifest (manifest-driven) so that
    # nested payloads (full packages: lib/man/llvm/..., MSVC sysroot libs, targets, ...) are not
    # silently dropped by a hardcoded list (previous behavior missed lib/**, mans.lock, ...).
    foreach ($sf in $stageFiles) {
        $rel = ([string]$sf.path).Replace('/', $sep)
        if ($rel -eq 'manifest.json') { continue }
        Add-File (Join-Path $Stage $rel) (Join-Path $Root $rel)
    }
    # manifest.json itself is the package metadata (not self-listed): copy after the payload.
    Add-File $StageManifest (Join-Path $Root 'manifest.json')

    $stageTargets = Join-Path $Stage 'targets'
    if (Test-Path -LiteralPath $stageTargets) {
        $destTargets = Join-Path $Root 'targets'
        Ensure-Dir $destTargets
        Get-ChildItem -LiteralPath $stageTargets -Recurse -Force | ForEach-Object {
            $rel = $_.FullName.Substring($stageTargets.Length).TrimStart('\')
            $dest = Join-Path $destTargets $rel
            if ($_.PSIsContainer) {
                Ensure-Dir $dest
            } else {
                if (-not $installedDest.ContainsKey($dest.ToLower())) { Add-File $_.FullName $dest }
            }
        }
    }

    $pathEntries = @()
    if ($ModifyPath) {
        $existed = Add-PathEntry $BinDir
        $pathEntries = @([ordered]@{ scope = 'user'; value = $BinDir; previous_existed = $existed })
    }

    $manifest = [ordered]@{
        schema = 1
        product = 'man-lang'
        version = $version
        install_root = $Root
        created_root = $rootCreated
        files = $files.ToArray()
        dirs = $dirs.ToArray()
        path_entries = @($pathEntries)
        env = @()
        registry = @()
        shortcuts = @()
        associations = @()
        cache_roots = @()
        uninstaller = ''
    }
    $json = $manifest | ConvertTo-Json -Depth 8
    [IO.File]::WriteAllText($ManifestPath, $json, (New-Object System.Text.UTF8Encoding($false)))
}
catch {
    $installErr = $_.Exception.Message
    if ($upgrade -and $backupDir) {
        Write-Host "upgrade failed: $installErr"
        Write-Host "rolling back to the previous install..."
        $rbOk = $false
        try {
            # 1) remove files copied by this failed attempt (best effort)
            foreach ($k in @($installedDest.Keys)) {
                if (Test-Path -LiteralPath $k -PathType Leaf) { Remove-Item -LiteralPath $k -Force -ErrorAction SilentlyContinue }
            }
            # 2) remove directories created by this attempt (deepest first, non-recursive)
            foreach ($d in (@($dirs) | Sort-Object { ([string]$_).Length } -Descending)) {
                try { [IO.Directory]::Delete((Join-Path $Root ([string]$d)), $false) } catch { }
            }
            # 3) restore old files + old manifest from the backup
            foreach ($relO in $backupFiles) {
                $dstO = Join-Path $Root $relO
                $pd = Split-Path -Parent $dstO
                if ($pd -and -not (Test-Path -LiteralPath $pd)) { New-Item -ItemType Directory -Path $pd -Force | Out-Null }
                Copy-Item -LiteralPath (Join-Path (Join-Path $backupDir 'files') $relO) -Destination $dstO -Force -ErrorAction Stop
            }
            Copy-Item -LiteralPath (Join-Path $backupDir 'install-manifest.json') -Destination $ManifestPath -Force -ErrorAction Stop
            # 4) restore the PATH entries the old install had added (idempotent; no duplicates)
            foreach ($pe in @($oldManifestObj.path_entries)) {
                if ($null -eq $pe) { continue }
                if ($pe.scope -eq 'user' -and -not [string]::IsNullOrEmpty([string]$pe.value)) { Add-PathEntry ([string]$pe.value) | Out-Null }
            }
            $rbOk = $true
        } catch {
            Write-Host "rollback error: $($_.Exception.Message)"
        }
        if ($rbOk) {
            Remove-Item -LiteralPath $backupDir -Recurse -Force -ErrorAction SilentlyContinue
            Fail "upgrade failed: $installErr; previous install restored (v$($oldManifestObj.version))."
        } else {
            Fail "upgrade failed: $installErr; AUTOMATIC RESTORE FAILED. Previous files kept at: $backupDir -- restore manually (copy files\* back to $Root and install-manifest.json)."
        }
    } else {
        Fail "install failed: $installErr"
    }
}

if ($upgrade -and $backupDir) { Remove-Item -LiteralPath $backupDir -Recurse -Force -ErrorAction SilentlyContinue }

Write-Host "installed:"
Write-Host "  $BinDir\lanc.exe"
Write-Host "  $ManifestPath"
if ($ModifyPath) {
    Write-Host "PATH: added $BinDir to the user PATH -- open a new shell."
}
Write-Host ""
Write-Host "then:  lanc doctor"
