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
    # D53: bundle the private LLVM/LLD backend under lib/man/llvm/bin so the
    # package does not need a system LLVM. The MSVC CRT/sysroot is still a gap.
    [switch]$Full,
    [string]$LlvmBin = '',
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
$kind = 'portable-zip'
if ($Full) { $zipName = "man-lang-$version-$hostTriple-full.zip"; $kind = 'portable-zip-full' }

Write-Host "== Man portable package: $version ($commit) / $hostTriple ==" -ForegroundColor Cyan

# ---- 1. build ---------------------------------------------------------------
$releaseExe = Join-Path $root "target\$Configuration\$exeName"
if (-not $SkipBuild) {
    Write-Host "cargo build --$Configuration -p lanc ..." -ForegroundColor DarkGray
    Push-Location $root
    try {
        # D53：静态 CRT —— lanc 不得依赖 VCRUNTIME140.dll（安装包要求"用户依赖为零"）
        $oldRustFlags = $env:RUSTFLAGS
        $staticCrt = '-C target-feature=+crt-static'
        $env:RUSTFLAGS = if ([string]::IsNullOrEmpty($oldRustFlags)) { $staticCrt } else { "$oldRustFlags $staticCrt" }
        try {
            & cargo build "--$Configuration" -p lanc
            if ($LASTEXITCODE -ne 0) { throw "cargo build failed (exit $LASTEXITCODE)" }
        } finally {
            $env:RUSTFLAGS = $oldRustFlags
        }
    } finally {
        Pop-Location
    }
}
if (-not (Test-Path $releaseExe)) {
    throw "missing $releaseExe (run once without -SkipBuild)"
}

# D53 自检：包里的 lanc 不能动态依赖 VC runtime（VCRUNTIME140/MSVCP），否则干净机器起不来。
if ($isWindowsHost) {
    $objdump = $null
    $cands = @()
    if ($LlvmBin) { $cands += $LlvmBin }
    if ($env:MAN_LLVM) { $cands += (Join-Path $env:MAN_LLVM 'bin') }
    $cmdPath = (Get-Command llvm-objdump.exe -ErrorAction SilentlyContinue)
    if ($cmdPath) { $cands += (Split-Path $cmdPath.Source) }
    foreach ($c in $cands) {
        if (-not $c) { continue }
        $p = Join-Path $c 'llvm-objdump.exe'
        if (Test-Path $p) { $objdump = $p; break }
    }
    if ($objdump) {
        $dlls = & $objdump -p $releaseExe 2>$null | Select-String 'DLL Name' | ForEach-Object { $_.Line.Trim() }
        $bad = @($dlls | Where-Object { $_ -match 'VCRUNTIME|MSVCP|ucrtbase' })
        if ($bad.Count -gt 0) {
            throw "lanc.exe 仍动态依赖 VC runtime（D53）：$($bad -join '; ')"
        }
        Write-Host "  D53 自检：lanc.exe 无 VC runtime 动态依赖（静态 CRT）" -ForegroundColor DarkGray
    } else {
        Write-Host "  D53 自检：找不到 llvm-objdump，跳过 CRT 依赖检查" -ForegroundColor Yellow
    }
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

# The package root carries mans.toml (product boundary) for doctor/spec checks, and
# doctor D12 runs `pkg verify` there -- a mans.toml without a matching mans.lock
# makes an otherwise clean package report 1 error. Generate the lock (0 deps) so
# "unzip and run doctor" is 0 errors from the package root as well.
$lockTmp = Join-Path $env:TEMP ("manlock-" + [guid]::NewGuid().ToString('N').Substring(0, 8))
New-Item -ItemType Directory -Path $lockTmp -Force | Out-Null
try {
    Copy-Item (Join-Path $root 'mans.toml') $lockTmp -Force
    Push-Location $lockTmp
    & $releaseExe pkg lock 2>&1 | Out-Null
    Pop-Location
    if (Test-Path (Join-Path $lockTmp 'mans.lock')) {
        Copy-Item (Join-Path $lockTmp 'mans.lock') (Join-Path $stage 'mans.lock') -Force
    }
} finally {
    Pop-Location -ErrorAction SilentlyContinue
    Remove-Item $lockTmp -Recurse -Force -ErrorAction SilentlyContinue
}

# ---- 2b. D53 full: bundle the private LLVM/LLD backend ----------------------
# Layout mirrors the lookup order: <pkg>/lib/man/llvm/bin, found via the
# exe-relative dir in find_tool(), so an unzipped package works with no system
# LLVM. The MSVC CRT/sysroot is still a known D53 gap (recorded in manifest).
if ($Full) {
    $llvmSrc = $LlvmBin
    if (-not $llvmSrc) {
        $as = Get-Command llvm-as -ErrorAction SilentlyContinue
        if ($as) { $llvmSrc = Split-Path -Parent $as.Source }
    }
    if (-not $llvmSrc -or -not (Test-Path $llvmSrc)) {
        throw 'full package needs an LLVM bin dir: pass -LlvmBin or put llvm-as on PATH'
    }
    $llvmDst = Join-Path $stage 'lib\man\llvm\bin'
    New-Item -ItemType Directory -Path $llvmDst -Force | Out-Null
    $tools = @('clang', 'ld.lld', 'lld-link', 'llvm-as', 'llvm-objcopy', 'llvm-dwarfdump')
    foreach ($t in $tools) {
        $name = $t
        if ($isWindowsHost) { $name = "$t.exe" }
        $src = Join-Path $llvmSrc $name
        if (-not (Test-Path $src)) { throw "missing LLVM tool: $src" }
        Copy-Item $src (Join-Path $llvmDst $name) -Force
    }
    if ($isWindowsHost) {
        # These LLVM Windows builds are statically linked against their CRT: the
        # tools import only KERNEL32/ADVAPI32/ntdll/ole32/SHELL32 (checked with
        # llvm-readobj --coff-imports), so no MSVC runtime DLLs are bundled.
        Write-Host 'tools are statically linked CRT (no vcruntime/msvcp bundling needed)' -ForegroundColor DarkGray
    }
    $llvmBytes = (Get-ChildItem $llvmDst -File | Measure-Object Length -Sum).Sum
    Write-Host ("bundled private LLVM/LLD: {0} files, {1:N1} MB" -f (Get-ChildItem $llvmDst -File).Count, ($llvmBytes / 1MB)) -ForegroundColor Green
    Write-Host 'note: MSVC CRT/sysroot libs are NOT bundled yet (D53 remaining gap)' -ForegroundColor DarkYellow
}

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
    kind    = $kind
    llvm_bundled = [bool]$Full
    llvm_dir     = $(if ($Full) { 'lib/man/llvm/bin' } else { '' })
    crt          = $(if ($Full) { 'system (D53 gap: sysroot/CRT not bundled)' } else { 'system' })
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
