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

function Uninstall-FromManifest([string]$ManifestFile) {
    if (-not (Test-Path -LiteralPath $ManifestFile)) { return }
    $raw = [IO.File]::ReadAllText($ManifestFile, [Text.Encoding]::UTF8)
    $m = $raw | ConvertFrom-Json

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

if ((Test-Path -LiteralPath $ManifestPath) -or (Test-Path -LiteralPath (Join-Path $BinDir 'lanc.exe'))) {
    if (-not $Force) {
        Fail "$Root already exists (use -Force to upgrade, -Uninstall to remove)"
    }
    if (Test-Path -LiteralPath $ManifestPath) {
        Write-Host "upgrade: removing the previous manifest-listed install"
        Uninstall-FromManifest $ManifestPath
    } else {
        Fail "existing install has no install-manifest.json; refusing to guess. Remove manually: $Root"
    }
}

$version = 'unknown'
try {
    $pkg = [IO.File]::ReadAllText($StageManifest, [Text.Encoding]::UTF8) | ConvertFrom-Json
    if ($null -ne $pkg.version -and "$($pkg.version)" -ne '') { $version = [string]$pkg.version }
} catch { }

$dirs = New-Object System.Collections.Generic.List[string]
$files = New-Object System.Collections.Generic.List[object]

function Record-Dir([string]$Full) {
    $rel = $Full.Substring($Root.TrimEnd('\').Length).TrimStart('\')
    if ($rel -eq '') { return }
    if (-not $dirs.Contains($rel)) { $dirs.Add($rel) }
}

function Ensure-Dir([string]$Full) {
    if (-not (Test-Path -LiteralPath $Full)) {
        New-Item -ItemType Directory -Path $Full -Force | Out-Null
        Record-Dir $Full
    }
}

function Add-File([string]$Source, [string]$Destination) {
    $rel = $Destination.Substring($Root.TrimEnd('\').Length).TrimStart('\')
    $dir = Split-Path -Parent $Destination
    if ($dir) { Ensure-Dir $dir }
    Copy-Item -LiteralPath $Source -Destination $Destination -Force
    $hash = (Get-FileHash -LiteralPath $Destination -Algorithm SHA256).Hash.ToLower()
    $files.Add([ordered]@{ path = ($rel -replace '\\', '/'); sha256 = $hash; kind = 'file' })
}

$rootCreated = -not (Test-Path -LiteralPath $Root)
Ensure-Dir $Root
Ensure-Dir $BinDir

Add-File $StageLanc (Join-Path $BinDir 'lanc.exe')
foreach ($name in @('README.md', 'mans.toml', 'manifest.json', 'LICENSE', 'sbom.spdx.json')) {
    $src = Join-Path $Stage $name
    if (Test-Path -LiteralPath $src) {
        Add-File $src (Join-Path $Root $name)
    }
}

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
            Add-File $_.FullName $dest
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

Write-Host "installed:"
Write-Host "  $BinDir\lanc.exe"
Write-Host "  $ManifestPath"
if ($ModifyPath) {
    Write-Host "PATH: added $BinDir to the user PATH -- open a new shell."
}
Write-Host ""
Write-Host "then:  lanc doctor"
