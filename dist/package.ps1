# Man toolchain - portable package builder (L7p, spec ch.14 s3.10.1)
#
# Output (offline-friendly, unzip and run):
#   dist/out/man-lang-<ver>-<host>-portable.zip
#   dist/out/SHA256SUMS
#   dist/out/manifest.json        <- version/commit/llvm/file list (hook for signing + SBOM)
#
# Usage:
#   powershell -File dist/package.ps1                 # cargo build --release, then package
#   powershell -File dist/package.ps1 -SkipBuild      # reuse target\release\lanc.exe
#   powershell -File dist/package.ps1 -OutDir D:\out  # different output dir
#
# Intentionally NOT done (spec s3.9.10): bundling editor/OS/AI, compiling LLVM at
# install time, network access, PATH edits, overwriting system LLVM. Installers
# (Inno/WiX/deb/rpm) are follow-up work; this script only produces the portable
# zip, which is the common input for all of them.
#
# NOTE: ASCII-only on purpose. Windows PowerShell 5.1 reads BOM-less .ps1 as ANSI,
# so non-ASCII text here gets mangled (and once ate a quote, breaking the parse).

[CmdletBinding()]
param(
    [switch]$SkipBuild,
    # Keep dist/stage/ after zipping: the Inno Setup script needs it as [Files] source.
    [switch]$KeepStage,
    [string]$OutDir = '',
    [string]$Configuration = 'release'
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$dist = $PSScriptRoot
if ([string]::IsNullOrEmpty($OutDir)) { $OutDir = Join-Path $dist 'out' }

$isWindowsHost = $true
if ($PSVersionTable.PSEdition -eq 'Core') { $isWindowsHost = $IsWindows }

function Get-WorkspaceVersion {
    $cargo = Get-Content (Join-Path $root 'Cargo.toml') -Raw
    if ($cargo -match '(?m)^version\s*=\s*"([^"]+)"') { return $Matches[1] }
    throw 'cannot read workspace version from Cargo.toml'
}

function Get-CommitHash {
    try {
        $c = & git -C $root rev-parse --short HEAD 2>$null
        if ($LASTEXITCODE -eq 0 -and $c) { return $c.Trim() }
    } catch { }
    return 'unknown'
}

function Get-LlvmVersion {
    $as = Get-Command llvm-as -ErrorAction SilentlyContinue
    if (-not $as) { return 'unknown' }
    $text = (& $as.Source --version) -join "`n"
    if ($text -match 'version\s+([0-9][0-9.]*)') { return $Matches[1] }
    return 'unknown'
}

function Get-HostTriple {
    if ($isWindowsHost) { return 'x86_64-pc-windows-msvc' }
    if ($PSVersionTable.PSEdition -eq 'Core' -and $IsMacOS) { return 'x86_64-apple-darwin' }
    return 'x86_64-unknown-linux-gnu'
}

$version = Get-WorkspaceVersion
$commit = Get-CommitHash
$llvm = Get-LlvmVersion
$hostTriple = Get-HostTriple
$exeName = 'lanc'
if ($isWindowsHost) { $exeName = 'lanc.exe' }
$zipName = "man-lang-$version-$hostTriple-portable.zip"

Write-Host "== Man portable package: $version ($commit) / $hostTriple ==" -ForegroundColor Cyan

# ---- 1. build ---------------------------------------------------------------
$releaseExe = Join-Path $root "target\$Configuration\$exeName"
if (-not $SkipBuild) {
    Write-Host "cargo build --$Configuration -p lanc ..." -ForegroundColor DarkGray
    Push-Location $root
    try {
        & cargo build "--$Configuration" -p lanc
        if ($LASTEXITCODE -ne 0) { throw "cargo build failed (exit $LASTEXITCODE)" }
    } finally {
        Pop-Location
    }
}
if (-not (Test-Path $releaseExe)) {
    throw "missing $releaseExe (run once without -SkipBuild)"
}

# ---- 2. stage (portable layout) ---------------------------------------------
# bin/lanc[.exe]   - the only executable
# README.md        - usage and support boundary
# mans.toml        - product boundary (spec s0.9)
# manifest.json    - machine-readable metadata
$stage = Join-Path $dist 'stage'
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory -Path (Join-Path $stage 'bin') -Force | Out-Null

Copy-Item $releaseExe (Join-Path $stage "bin\$exeName") -Force
Copy-Item (Join-Path $root 'README.md') (Join-Path $stage 'README.md') -Force
Copy-Item (Join-Path $root 'mans.toml') (Join-Path $stage 'mans.toml') -Force
Copy-Item (Join-Path $root 'LICENSE') (Join-Path $stage 'LICENSE') -Force

# ---- 3. manifest.json -------------------------------------------------------
$files = @()
Get-ChildItem $stage -Recurse -File | ForEach-Object {
    $rel = $_.FullName.Substring($stage.Length + 1).Replace('\', '/')
    $hash = (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower()
    $files += [ordered]@{ path = $rel; bytes = $_.Length; sha256 = $hash }
}
$manifest = [ordered]@{
    schema  = 1
    product = 'man-lang'
    version = $version
    commit  = $commit
    llvm    = $llvm
    host    = $hostTriple
    kind    = 'portable-zip'
    files   = $files
}
$manifestPath = Join-Path $stage 'manifest.json'
# Write WITHOUT BOM: PowerShell 5.1 Set-Content -Encoding utf8 adds one, and a BOM
# in JSON is legal but needlessly hostile to naive parsers.
$json = $manifest | ConvertTo-Json -Depth 6
[System.IO.File]::WriteAllText($manifestPath, $json, (New-Object System.Text.UTF8Encoding($false)))

# ---- 3b. SBOM (SPDX 2.3) ---------------------------------------------------
# Generate from the manifest, then add its hash back to the manifest so doctor
# D16 covers it too. This is an SBOM, not a signature: signing is still missing.
$sbomPath = Join-Path $stage 'sbom.spdx.json'
& (Join-Path $dist 'sbom.ps1') -Manifest $manifestPath -Out $sbomPath
$sbomHash = (Get-FileHash $sbomPath -Algorithm SHA256).Hash.ToLower()
$files += [ordered]@{
    path   = 'sbom.spdx.json'
    bytes  = (Get-Item $sbomPath).Length
    sha256 = $sbomHash
}
$manifest['files'] = $files
$json = $manifest | ConvertTo-Json -Depth 6
[System.IO.File]::WriteAllText($manifestPath, $json, (New-Object System.Text.UTF8Encoding($false)))

# ---- 4. zip -----------------------------------------------------------------
New-Item -ItemType Directory -Path $OutDir -Force | Out-Null
$zipPath = Join-Path $OutDir $zipName
if (Test-Path $zipPath) { Remove-Item $zipPath -Force }

Add-Type -AssemblyName System.IO.Compression.FileSystem
[System.IO.Compression.ZipFile]::CreateFromDirectory($stage, $zipPath, 'Optimal', $false)

# ---- 5. checksums -----------------------------------------------------------
$zipHash = (Get-FileHash $zipPath -Algorithm SHA256).Hash.ToLower()
$sumsPath = Join-Path $OutDir 'SHA256SUMS'
"$zipHash  $zipName" | Set-Content $sumsPath -Encoding ascii

Write-Host ''
Write-Host 'artifacts:' -ForegroundColor Green
Write-Host "  $zipPath"
Write-Host ("  {0} bytes, sha256 {1}" -f (Get-Item $zipPath).Length, $zipHash)
Write-Host "  $sumsPath"
Write-Host ''
Write-Host 'self-check after unzip:' -ForegroundColor DarkGray
Write-Host "  Expand-Archive $zipName -DestinationPath C:\tmp\man"
Write-Host '  C:\tmp\man\bin\lanc.exe doctor'
Write-Host ''

# ---- 6. cleanup -------------------------------------------------------------
# stage/ 只是中间产物；留着只会让工作目录里多一个可执行文件。
if (-not $KeepStage) {
    Remove-Item $stage -Recurse -Force -ErrorAction SilentlyContinue
} else {
    Write-Host "kept stage/ (needed by dist/windows/inno.iss)" -ForegroundColor DarkGray
}
Write-Host 'still missing (spec s18.8): Inno/WiX/deb/rpm installers, signing, CI matrix.' -ForegroundColor DarkYellow
