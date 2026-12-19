# D61 acceptance for the Inno Setup installer (dist/windows/inno.iss).
#
# Usage:  powershell -NoProfile -ExecutionPolicy Bypass -File dist\windows\inno-smoke.ps1 [-Full]
#
# What it does:
#   1. compiles inno.iss with ISCC (skips with a clear message if ISCC is not installed)
#   2. silently installs to a temp dir with the addtopath task; PATH changes are routed to
#      a scratch HKCU key via MAN_INNO_ENV_KEY, so the REAL user PATH is never modified
#   3. checks: files installed, install-manifest.json written by [Code] (files+sha256,
#      path_entries, created_root), Start Menu group, HKCU uninstall entry
#   4. silently uninstalls; checks: files/dirs/manifest gone, Start Menu + uninstall entry
#      gone, scratch PATH exactly restored, real PATH/env unchanged
#
# -Full (D53 default): stage must contain the private LLVM/CRT payload (built with
#   dist\package.ps1 -Full -KeepStage -SkipBuild); additionally asserts the bundled
#   LLVM/clang/CRT/lib files are installed and runs clean-PATH `--version`/`doctor` +
#   `new/check/build/run hello` from the installed toolchain before uninstalling.
#
# Requires the portable stage (dist\stage): the script builds it with
# dist\package.ps1 -KeepStage -SkipBuild when missing. A dynamic-CRT lanc.exe makes
# package.ps1 refuse (D53), so this only runs where a static-CRT release build exists.

param([switch]$Full)

$ErrorActionPreference = 'Stop'
$dist = $PSScriptRoot
$repoDist = Split-Path -Parent $dist
$setup = Join-Path $repoDist 'out\ManLang-Setup-0.1.0-x64.exe'
$testKey = 'HKCU:\Software\ManLangD61Inno\Environment'
$fail = 0

function Ok([string]$Message) { Write-Host "PASS: $Message" }
function Bad([string]$Message) { Write-Host "FAIL: $Message" -ForegroundColor Red; $script:fail = 1 }

function Find-Iscc {
    if ($env:INNO_ISCC -and (Test-Path -LiteralPath $env:INNO_ISCC)) { return $env:INNO_ISCC }
    foreach ($p in @(
        (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe'),
        (Join-Path $env:ProgramFiles 'Inno Setup 6\ISCC.exe'),
        (Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe'))) {
        if ($p -and (Test-Path -LiteralPath $p)) { return $p }
    }
    return $null
}

function Get-RealPathSnapshot {
    $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment')
    if ($null -eq $key) { return 'KEY-MISSING' }
    $names = $key.GetValueNames()
    if ($names -contains 'Path') {
        $kind = $key.GetValueKind('Path').ToString()
        $value = $key.GetValue('Path', '', [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
        $key.Close()
        return "$kind|$value"
    }
    $key.Close()
    return 'NONE'
}

function Get-TestPath {
    $item = Get-ItemProperty -Path $testKey -Name Path -ErrorAction SilentlyContinue
    if ($null -eq $item -or $null -eq $item.Path) { return $null }
    return [string]$item.Path
}

function Get-UninstallEntry {
    $base = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall'
    if (-not (Test-Path $base)) { return $null }
    foreach ($k in Get-ChildItem $base -ErrorAction SilentlyContinue) {
        $dn = (Get-ItemProperty -Path $k.PSPath -Name DisplayName -ErrorAction SilentlyContinue).DisplayName
        if ($dn -like 'Man Language*') { return $dn }
    }
    return $null
}

function Invoke-Exe([string]$Path, [string]$Arguments) {
    $p = Start-Process -FilePath $Path -ArgumentList $Arguments -Wait -PassThru -NoNewWindow
    return $p.ExitCode
}

$iscc = Find-Iscc
if ($null -eq $iscc) {
    Write-Host "SKIP: Inno Setup (ISCC.exe) is not installed; cannot compile inno.iss"
    Write-Host "Install it with: winget install --id JRSoftware.InnoSetup -e"
    exit 0
}

$stage = Join-Path $repoDist 'stage'
$stageFull = Test-Path -LiteralPath (Join-Path $stage 'lib\man\llvm\bin\clang.exe')
if (-not (Test-Path -LiteralPath $stage) -or ($Full -and -not $stageFull)) {
    $mode = if ($Full) { 'full' } else { 'slim' }
    Write-Host "stage missing or not $mode; running dist\package.ps1 -KeepStage -SkipBuild $(if ($Full) { '-Full' } else { '' })"
    $pkgArgs = @('-KeepStage', '-SkipBuild')
    if ($Full) { $pkgArgs += '-Full' }
    & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $repoDist 'package.ps1') @pkgArgs | Out-Host
    $stageFull = Test-Path -LiteralPath (Join-Path $stage 'lib\man\llvm\bin\clang.exe')
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath $stage) -or ($Full -and -not $stageFull)) {
        Write-Host "SKIP: could not build dist\stage (needs a static-CRT release lanc.exe; full also needs LLVM: -LlvmBin or llvm-as on PATH; see D53)"
        exit 0
    }
}

$T = Join-Path $env:TEMP ("d61-inno-" + [Guid]::NewGuid().ToString('N').Substring(0, 8))
New-Item -ItemType Directory -Path $T -Force | Out-Null
$prefix = Join-Path $T 'ManTest'
$group = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Man Language'

try {
    Write-Host "== 0. compile inno.iss =="
    $code = Invoke-Exe $iscc "/DAppVersion=0.1.0 `"$(Join-Path $dist 'inno.iss')`""
    if ($code -eq 0 -and (Test-Path -LiteralPath $setup)) {
        Ok "ISCC compile exit 0 ($((Get-Item $setup).Length) bytes)"
    } else {
        Bad "ISCC compile failed (exit $code)"
        exit 1
    }

    # ---- isolated PATH --------------------------------------------------------
    if (Test-Path $testKey) { Remove-Item -Path $testKey -Recurse -Force }
    New-Item -Path $testKey -Force | Out-Null
    Set-ItemProperty -Path $testKey -Name Path -Value 'C:\Existing'
    $env:MAN_INNO_ENV_KEY = 'Software\ManLangD61Inno\Environment'
    $realPathBefore = Get-RealPathSnapshot
    $groupBefore = Test-Path -LiteralPath $group
    $uninstBefore = Get-UninstallEntry

    Write-Host "== 1. silent install (addtopath, isolated PATH) =="
    $setupLog = Join-Path $T 'setup.log'
    $code = Invoke-Exe $setup "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /DIR=`"$prefix`" /MERGETASKS=addtopath /LOG=$setupLog"
    if ($code -eq 0) { Ok "installer exit 0" } else { Bad "installer exit $code" }
    if (Test-Path -LiteralPath (Join-Path $prefix 'bin\lanc.exe')) { Ok 'bin\lanc.exe installed' } else { Bad 'lanc.exe missing' }
    if (Test-Path -LiteralPath (Join-Path $prefix 'manifest-helper.ps1')) { Ok 'manifest helper installed' } else { Bad 'manifest helper missing' }
    $manifestPath = Join-Path $prefix 'install-manifest.json'
    if (Test-Path -LiteralPath $manifestPath) { Ok 'install-manifest.json written by [Code]' } else {
        Bad 'install-manifest.json missing'
        $helperLog = Join-Path $prefix 'manifest-helper.log'
        if (Test-Path -LiteralPath $helperLog) {
            Write-Host '--- manifest-helper.log (diagnostics) ---'
            Get-Content -LiteralPath $helperLog -Tail 20 | ForEach-Object { Write-Host $_ }
        }
        if (Test-Path -LiteralPath $setupLog) {
            Write-Host '--- setup.log tail (diagnostics) ---'
            Get-Content -LiteralPath $setupLog -Tail 30 | ForEach-Object { Write-Host $_ }
        }
    }
    $m = $null
    if (Test-Path -LiteralPath $manifestPath) {
        $m = [IO.File]::ReadAllText($manifestPath, [Text.Encoding]::UTF8) | ConvertFrom-Json
    }
    if ($null -ne $m -and $m.schema -eq 1 -and $m.product -eq 'man-lang') { Ok 'manifest schema/product' } else { Bad 'manifest schema/product wrong' }
    # 286e: 8.3 short paths (C:\Users\RUNNER~1\...) vs long paths (C:\Users\runneradmin\...):
    # the installer helper canonicalizes to long form; accept either spelling for the
    # root/bin comparisons so the smoke is correct on both dev boxes and CI runners.
    $rootFull = (Get-Item -LiteralPath $prefix).FullName
    $expRoot = @([IO.Path]::GetFullPath($prefix), $rootFull) | Select-Object -Unique
    $expBin = @($expRoot | ForEach-Object { Join-Path $_ 'bin' })
    $shortBin = Join-Path $prefix 'bin'
    if ($expBin -notcontains $shortBin) { $expBin += $shortBin }
    if ($null -ne $m -and ($expRoot -contains [string]$m.install_root)) { Ok 'install_root matches' } else { Bad "install_root mismatch ($($m.install_root))" }
    if ($null -ne $m -and $m.created_root -eq $true) { Ok 'created_root=true (installer created the dir)' } else { Bad 'created_root not true' }
    $lancEntry = @($m.files) | Where-Object { $_.path -eq 'bin/lanc.exe' } | Select-Object -First 1
    if ($null -ne $lancEntry) { Ok 'manifest lists bin/lanc.exe' } else { Bad 'lanc not in manifest files' }
    if ($null -ne $lancEntry) {
        $real = (Get-FileHash -LiteralPath (Join-Path $prefix 'bin\lanc.exe') -Algorithm SHA256).Hash.ToLower()
        if ($lancEntry.sha256 -eq $real) { Ok 'manifest sha256 matches' } else { Bad 'manifest sha256 mismatch' }
    }
    $pe = @($m.path_entries) | Where-Object { $_.scope -eq 'user' } | Select-Object -First 1
    $peVal = if ($null -ne $pe) { [string]$pe.value } else { '' }
    $peFull = if ($peVal -and (Test-Path -LiteralPath $peVal)) { (Get-Item -LiteralPath $peVal).FullName } else { $peVal }
    if ($null -ne $pe -and (($expBin -contains $peVal) -or ($expBin -contains $peFull))) { Ok 'manifest path_entries recorded' } else { Bad "path_entries not recorded ($peVal)" }
    $testPath = Get-TestPath
    $binHit = $false
    foreach ($b in $expBin) { if ($testPath -like "*$b*") { $binHit = $true } }
    if ($binHit -and $testPath -like '*C:\Existing*') { Ok 'scratch PATH gained our entry' } else { Bad "scratch PATH wrong: $testPath" }
    if ((Get-RealPathSnapshot) -eq $realPathBefore) { Ok 'REAL user PATH untouched' } else { Bad 'REAL user PATH changed!' }
    if (Test-Path -LiteralPath $group) { Ok 'Start Menu group created' } else { Bad 'Start Menu group missing' }
    $uninst = Get-UninstallEntry
    if ($null -ne $uninst -and $uninst -ne $uninstBefore) { Ok "HKCU uninstall entry created ($uninst)" } elseif ($null -ne $uninst) { Ok "HKCU uninstall entry present ($uninst)" } else { Bad 'HKCU uninstall entry missing' }

    if ($Full) {
        Write-Host "== 1b. full payload assertions (D53) =="
        foreach ($rel in @(
            'lib\man\llvm\bin\clang.exe',
            'lib\man\llvm\bin\ld.lld.exe',
            'lib\man\llvm\bin\lld-link.exe',
            'lib\man\llvm\bin\llvm-as.exe',
            'lib\man\msvc\lib\x64\msvc\libcmt.lib',
            'lib\man\msvc\lib\x64\ucrt\ucrt.lib',
            'LICENSE', 'mans.lock', 'sbom.spdx.json')) {
            if (Test-Path -LiteralPath (Join-Path $prefix $rel)) { Ok "full file installed: $rel" } else { Bad "full file missing: $rel" }
        }
        $lancPath = Join-Path $prefix 'bin\lanc.exe'
        $oldPath = $env:PATH
        $oldLlvm = $env:MAN_LLVM
        $oldHome = $env:MAN_HOME
        $env:PATH = 'C:\Windows\System32;C:\Windows'
        Remove-Item Env:MAN_LLVM -ErrorAction SilentlyContinue
        Remove-Item Env:MAN_HOME -ErrorAction SilentlyContinue
        try {
            $ver = (& $lancPath --version 2>&1 | Out-String)
            Write-Host $ver
            if ($LASTEXITCODE -eq 0 -and $ver -match 'LLVM 23\.1\.7') { Ok 'clean PATH: --version shows bundled LLVM 23.1.7' } else { Bad "clean PATH: --version wrong: $ver" }
            $doc = (& $lancPath doctor 2>&1 | Out-String)
            if ($LASTEXITCODE -eq 0 -and $doc -match '0 errors, 0 warnings') { Ok 'clean PATH: doctor 0 errors, 0 warnings' } else { Bad "clean PATH: doctor not clean: $doc" }
            $hp = Join-Path $T 'hello'
            New-Item -ItemType Directory -Path $hp -Force | Out-Null
            Push-Location $hp
            try {
                & $lancPath new hello 2>&1 | Out-Null
                if ($LASTEXITCODE -ne 0) { Bad "clean PATH: lanc new failed ($LASTEXITCODE)" } else {
                    Set-Location hello
                    & $lancPath --check src\main.man 2>&1 | Out-Null
                    if ($LASTEXITCODE -ne 0) { Bad "clean PATH: --check failed ($LASTEXITCODE)" } else {
                        & $lancPath build 2>&1 | Out-Null
                        if ($LASTEXITCODE -ne 0) { Bad "clean PATH: build failed ($LASTEXITCODE)" } else {
                            $hexe = Join-Path (Get-Location) 'target\hello.exe'
                            if (-not (Test-Path -LiteralPath $hexe)) { Bad 'clean PATH: hello.exe missing' } else {
                                & $hexe 2>&1 | Out-Null
                                if ($LASTEXITCODE -eq 0) { Ok 'clean PATH: new/check/build/run hello exit 0' } else { Bad "clean PATH: hello exit $LASTEXITCODE" }
                            }
                        }
                    }
                }
            } finally { Pop-Location }
        } finally {
            $env:PATH = $oldPath
            if ($null -ne $oldLlvm) { $env:MAN_LLVM = $oldLlvm } else { Remove-Item Env:MAN_LLVM -ErrorAction SilentlyContinue }
            if ($null -ne $oldHome) { $env:MAN_HOME = $oldHome } else { Remove-Item Env:MAN_HOME -ErrorAction SilentlyContinue }
        }
    }

    Write-Host "== 2. silent uninstall =="
    $unins = Join-Path $prefix 'unins000.exe'
    if (-not (Test-Path -LiteralPath $unins)) { Bad 'unins000.exe missing' } else {
        $code = Invoke-Exe $unins '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART'
        if ($code -eq 0) { Ok "uninstaller exit 0" } else { Bad "uninstaller exit $code" }
    }
    Start-Sleep -Milliseconds 500
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'bin\lanc.exe'))) { Ok 'files removed' } else { Bad 'lanc.exe left behind' }
    if (-not (Test-Path -LiteralPath $manifestPath)) { Ok 'install-manifest.json removed' } else { Bad 'install-manifest.json left behind' }
    if (-not (Test-Path -LiteralPath $prefix)) { Ok 'install root removed' } else { Bad "install root left: $prefix" }
    if ((Get-TestPath) -eq 'C:\Existing') { Ok 'scratch PATH exactly restored' } else { Bad "scratch PATH not restored: $(Get-TestPath)" }
    if ((Get-RealPathSnapshot) -eq $realPathBefore) { Ok 'REAL user PATH still untouched' } else { Bad 'REAL user PATH changed!' }
    if (-not (Test-Path -LiteralPath $group)) { Ok 'Start Menu group removed' } else { Bad 'Start Menu group left behind' }
    $uninstAfter = Get-UninstallEntry
    if ($null -eq $uninstAfter) { Ok 'HKCU uninstall entry removed' } else { Bad "uninstall entry left: $uninstAfter" }
}
finally {
    Remove-Item Env:MAN_INNO_ENV_KEY -ErrorAction SilentlyContinue
    if (Test-Path $testKey) { Remove-Item -Path $testKey -Recurse -Force -ErrorAction SilentlyContinue }
    if (Test-Path 'HKCU:\Software\ManLangD61Inno') { Remove-Item -Path 'HKCU:\Software\ManLangD61Inno' -Recurse -Force -ErrorAction SilentlyContinue }
    Remove-Item -LiteralPath $T -Recurse -Force -ErrorAction SilentlyContinue
}

Write-Host ""
if ($fail -eq 0) { Write-Host 'ALL PASS'; exit 0 } else { Write-Host 'SOME FAILED'; exit 1 }
