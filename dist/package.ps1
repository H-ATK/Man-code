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
# D153 / task-35 (2026-12-24): the finalized Man icon (lycoris seed,
# assets/brand/man-icon/man-icon.ico) is staged as <stage>\man.ico. Because the
# manifest is built from the staged tree, man.ico lands in manifest.files, the
# SBOM file list and both full/portable zips; doctor D16 therefore covers it.
# The Inno installer (dist/windows/inno.iss) copies it to {app}\man.ico and uses
# it for SetupIconFile / Start Menu / Uninstall shortcuts. Missing icon => build
# fails (fail closed).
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
    [string]$Configuration = 'release',
    # 284: commit hash written to manifest AND baked into lanc (`--version`/`env --json`)
    # via MAN_COMMIT at build time. Defaults to `git rev-parse --short HEAD`.
    [string]$Commit = ''
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$dist = $PSScriptRoot
if ([string]::IsNullOrEmpty($OutDir)) { $OutDir = Join-Path $dist 'out' }
# 284: make the caller-supplied LLVM bin dir visible to the whole script (llvm
# version detection, llvm-objdump CRT check, and the packaged build) so
# `-Full -LlvmBin <dir>` works on machines/CI runners with no LLVM on PATH.
if (-not [string]::IsNullOrEmpty($LlvmBin) -and (Test-Path $LlvmBin)) {
    $env:PATH = "$LlvmBin;$env:PATH"
}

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
$commit = if ([string]::IsNullOrEmpty($Commit)) { Get-CommitHash } else { $Commit }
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
        # D53: static CRT - lanc must not depend on VCRUNTIME140.dll.
        $oldRustFlags = $env:RUSTFLAGS
        $oldManCommit = $env:MAN_COMMIT
        $staticCrt = '-C target-feature=+crt-static'
        $env:RUSTFLAGS = if ([string]::IsNullOrEmpty($oldRustFlags)) { $staticCrt } else { "$oldRustFlags $staticCrt" }
        # 284: bake the commit into lanc (option_env!("MAN_COMMIT")), so `--version`
        # and `env --json` no longer report "commit unknown" in packaged builds.
        $env:MAN_COMMIT = $commit
        try {
            & cargo build "--$Configuration" -p lanc
            if ($LASTEXITCODE -ne 0) { throw "cargo build failed (exit $LASTEXITCODE)" }
        } finally {
            $env:RUSTFLAGS = $oldRustFlags
            $env:MAN_COMMIT = $oldManCommit
        }
    } finally {
        Pop-Location
    }
}
if (-not (Test-Path $releaseExe)) {
    throw "missing $releaseExe (run once without -SkipBuild)"
}

# D53 self-check: the packaged lanc must not depend on VC runtime DLLs.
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
            throw "lanc.exe still depends on VC runtime (D53): $($bad -join '; ')"
        }
        Write-Host "  D53 self-check: lanc.exe has no VC runtime DLL dependency (static CRT)" -ForegroundColor DarkGray
    } else {
        Write-Host "  D53 self-check: llvm-objdump not found, skip CRT dependency check" -ForegroundColor Yellow
    }
}

# ---- 2. stage (portable layout) ---------------------------------------------
# bin/lanc[.exe]   - the only executable
# README.md        - usage and support boundary
# mans.toml        - product boundary (spec s0.9)
# man.ico          - D153 brand icon (assets/brand/man-icon/man-icon.ico)
# manifest.json    - machine-readable metadata
$stage = Join-Path $dist 'stage'
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory -Path (Join-Path $stage 'bin') -Force | Out-Null

Copy-Item $releaseExe (Join-Path $stage "bin\$exeName") -Force
Copy-Item (Join-Path $root 'README.md') (Join-Path $stage 'README.md') -Force
Copy-Item (Join-Path $root 'mans.toml') (Join-Path $stage 'mans.toml') -Force
Copy-Item (Join-Path $root 'LICENSE') (Join-Path $stage 'LICENSE') -Force

# D153 / task-35: stage the finalized Man icon as man.ico (package root). It is
# enumerated into manifest.files + SBOM below and shipped in both zips; the Inno
# installer installs it to {app}\man.ico for SetupIconFile/Start Menu/Uninstall.
# Fail closed: a packaged build must not silently drop the brand icon.
$iconSrc = Join-Path $root 'assets\brand\man-icon\man-icon.ico'
if (-not (Test-Path -LiteralPath $iconSrc)) {
    throw "missing Man icon: $iconSrc (D153 assets/brand/man-icon/man-icon.ico)"
}
$iconDst = Join-Path $stage 'man.ico'
Copy-Item -LiteralPath $iconSrc -Destination $iconDst -Force
$iconHash = (Get-FileHash -LiteralPath $iconDst -Algorithm SHA256).Hash.ToLower()
$iconSrcHash = (Get-FileHash -LiteralPath $iconSrc -Algorithm SHA256).Hash.ToLower()
if ($iconHash -ne $iconSrcHash) { throw "staged man.ico hash mismatch ($iconHash vs $iconSrcHash)" }
Write-Host ("D153 icon: man.ico ({0} bytes, sha256 {1})" -f (Get-Item -LiteralPath $iconDst).Length, $iconHash)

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
$sysrootBundled = $false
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

    # D53: bundle the MSVC CRT + UCRT + Windows SDK import libs so a machine
    # without Visual Studio can still link user programs. lanc passes these dirs
    # to clang as -L via bundled_msvc_lib_dirs(). Layout:
    #   lib/man/msvc/lib/x64/{msvc,ucrt,um,clang}
    $sysDst = Join-Path $stage 'lib\man\msvc\lib\x64'
    $copied = 0
    $vsLib = $null
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (Test-Path $vswhere) {
        $vsPath = @(& $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2>$null)
        if ($vsPath.Count -gt 0) {
            $msvcRoot = Join-Path $vsPath[0] 'VC\Tools\MSVC'
            if (Test-Path $msvcRoot) {
                $ver = Get-ChildItem $msvcRoot -Directory | Sort-Object Name -Descending | Select-Object -First 1
                $cand = Join-Path $ver.FullName 'lib\x64'
                if (Test-Path $cand) { $vsLib = $cand }
            }
        }
    }
    if ($vsLib) {
        $dst = Join-Path $sysDst 'msvc'
        New-Item -ItemType Directory -Path $dst -Force | Out-Null
        foreach ($f in @('libcmt.lib', 'libvcruntime.lib', 'oldnames.lib')) {
            $src = Join-Path $vsLib $f
            if (Test-Path $src) { Copy-Item $src (Join-Path $dst $f) -Force; $copied++ }
        }
    }
    $kitsRoot = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\Lib'
    if (Test-Path $kitsRoot) {
        $kver = Get-ChildItem $kitsRoot -Directory | Sort-Object Name -Descending | Select-Object -First 1
        # F-04 clean-Win11 defect (2026-12-23, repair 482): do NOT use a blanket `-notmatch 'd\.lib$'`
        # filter: it is case-insensitive and dropped 28 legitimate SDK import libs whose names happen
        # to end in `d.lib` (Uuid.Lib, dxguid.lib, dsound.lib, ...). A clean Win11 (no VS/SDK) full
        # package then failed to link user programs: `lld-link: error: could not open 'uuid.lib'`.
        # In these SDK dirs only the two UCRT debug libs are debug libraries; every `um` import lib
        # is copied (454 um + 6 ucrt, incl Uuid.Lib).
        $debugOnly = @('ucrtd.lib', 'libucrtd.lib')
        foreach ($pair in @(@('ucrt', 'ucrt'), @('um', 'um'))) {
            $src = Join-Path (Join-Path $kver.FullName $pair[0]) 'x64'
            if (-not (Test-Path $src)) { continue }
            $dst = Join-Path $sysDst $pair[1]
            New-Item -ItemType Directory -Path $dst -Force | Out-Null
            Get-ChildItem $src -File -Filter '*.lib' | Where-Object { $debugOnly -notcontains $_.Name } | ForEach-Object {
                Copy-Item $_.FullName (Join-Path $dst $_.Name) -Force
                $copied++
            }
        }
    }
    # compiler-rt builtins may be requested by generated code (e.g. __chkstk shims)
    $llvmRoot = Split-Path -Parent $llvmSrc
    $clangLibRoot = Join-Path $llvmRoot 'lib\clang'
    if (Test-Path $clangLibRoot) {
        $clangLib = Get-ChildItem $clangLibRoot -Directory | Sort-Object Name -Descending | Select-Object -First 1
        $builtins = Join-Path $clangLib.FullName 'lib\windows\clang_rt.builtins-x86_64.lib'
        if (Test-Path $builtins) {
            $dst = Join-Path $sysDst 'clang'
            New-Item -ItemType Directory -Path $dst -Force | Out-Null
            Copy-Item $builtins (Join-Path $dst 'clang_rt.builtins-x86_64.lib') -Force
            $copied++
        }
    }
    if ($copied -gt 0) {
        $sysrootBundled = $true
        $sysBytes = (Get-ChildItem $sysDst -Recurse -File | Measure-Object Length -Sum).Sum
        Write-Host ("bundled MSVC/UCRT/SDK libs: {0} files, {1:N1} MB" -f $copied, ($sysBytes / 1MB)) -ForegroundColor Green
        # Regression guard for the F-04 clean-Win11 defect (repair 482): a full package must carry
        # the libs user programs need with no system VS/SDK (lld-link asks for uuid.lib even for
        # `lanc build hello`). Fail the build instead of shipping an incomplete full package.
        if ($Full -and $isWindowsHost) {
            $requiredLibs = @('msvc\libcmt.lib', 'msvc\libvcruntime.lib', 'ucrt\ucrt.lib', 'ucrt\libucrt.lib', 'um\Uuid.Lib', 'clang\clang_rt.builtins-x86_64.lib')
            $missingLibs = @($requiredLibs | Where-Object { -not (Test-Path (Join-Path $sysDst $_)) })
            if ($missingLibs.Count -gt 0) {
                throw ("full package is missing required bundled libs: {0} (SDK/MSVC lib filter regression?)" -f ($missingLibs -join ', '))
            }
        }
    } else {
        Write-Host 'WARNING: MSVC/UCRT/SDK libs not found; this package still needs a system Visual Studio' -ForegroundColor Yellow
    }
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
    crt          = $(if ($sysrootBundled) { 'bundled (lib/man/msvc/lib/x64: msvc+ucrt+um+clang)' } elseif ($Full) { 'system (D53 gap: sysroot/CRT not bundled)' } else { 'system' })
    sysroot_dir  = $(if ($sysrootBundled) { 'lib/man/msvc/lib/x64' } else { '' })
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
# 284: MERGE into SHA256SUMS instead of overwriting it. Before this, building the
# full zip after the portable zip (or vice versa) replaced the single line, so
# SHA256SUMS only ever listed the last artifact. Now existing entries are kept,
# the current zip is upserted, and lines are sorted by file name.
$zipHash = (Get-FileHash $zipPath -Algorithm SHA256).Hash.ToLower()
$sumsPath = Join-Path $OutDir 'SHA256SUMS'
$sumMap = @{}
if (Test-Path $sumsPath) {
    Get-Content $sumsPath | ForEach-Object {
        if ($_ -match '^\s*([0-9a-fA-F]{64})\s{2}(.+?)\s*$') {
            $sumMap[$Matches[2]] = $Matches[1].ToLower()
        }
    }
}
$sumMap[$zipName] = $zipHash
$sumLines = @($sumMap.Keys | Sort-Object | ForEach-Object { "$($sumMap[$_])  $_" })
[System.IO.File]::WriteAllLines($sumsPath, [string[]]$sumLines, (New-Object System.Text.ASCIIEncoding))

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
# stage/ is intermediate only; keeping it just leaves another executable in the work tree.
if (-not $KeepStage) {
    Remove-Item $stage -Recurse -Force -ErrorAction SilentlyContinue
} else {
    Write-Host "kept stage/ (needed by dist/windows/inno.iss)" -ForegroundColor DarkGray
}
Write-Host 'still missing (spec s18.8): WiX, rpm, deb full, signing, clean-VM acceptance.' -ForegroundColor DarkYellow
Write-Host 'Inno full installer: run with -Full -KeepStage, then ISCC dist\windows\inno.iss (or dist\windows\inno-smoke.ps1 -Full).' -ForegroundColor DarkGray
