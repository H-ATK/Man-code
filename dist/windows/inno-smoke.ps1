# D61 acceptance for the Inno Setup installer (dist/windows/inno.iss).
#
# Usage:  powershell -NoProfile -ExecutionPolicy Bypass -File dist\windows\inno-smoke.ps1 [-Full]
#         [-StageDir <abs stage>] [-OutDir <abs out>] [-EvidenceDir <dir>]
#
# What it does:
#   1. compiles inno.iss with ISCC (skips with a clear message if ISCC is not installed)
#   2. silently installs to a temp dir with the addtopath task; PATH changes are routed to
#      a scratch HKCU key via MAN_INNO_ENV_KEY, so the REAL user PATH is never modified
#   3. checks: files installed, install-manifest.json written by [Code] (files+sha256,
#      path_entries, created_root), Start Menu group, HKCU uninstall entry
#   4. silently uninstalls; checks: files/dirs/manifest gone, Start Menu + uninstall entry
#      gone, scratch PATH exactly restored, real PATH/env unchanged
#   5. D153/task-35 icon assertions: installed man.ico == canonical asset hash;
#      install-manifest lists man.ico; Start Menu Docs/Uninstall shortcut IconLocation
#      == "{app}\man.ico,0"; Setup exe / unins000.exe / installed man.ico extract the
#      same 32x32 icon bitmap; HKCU uninstall DisplayIcon points at man.ico.
#      (No GUI automation: icon resources + .lnk IconLocation are read programmatically.)
#
# -Full (D53 default): stage must contain the private LLVM/CRT payload (built with
#   dist\package.ps1 -Full -KeepStage -SkipBuild); additionally asserts the bundled
#   LLVM/clang/CRT/lib files are installed and runs clean-PATH `--version`/`doctor` +
#   `new/check/build/run hello` from the installed toolchain before uninstalling.
#
# -StageDir/-OutDir: TEMP-layout verification (task-35). Compiles the REAL inno.iss with
#   /DStageDir=<abs> /O<abs> and reads the setup from <OutDir>, so the repo's dist\stage
#   and dist\out are never touched. Both are optional; defaults keep the historical
#   repo-layout behavior (dist\stage -> dist\out\ManLang-Setup-0.1.0-x64.exe).
# -EvidenceDir: optional; writes icon-evidence.json + extracted 32x32 PNGs there.
#
# Requires the portable stage (dist\stage): the script builds it with
# dist\package.ps1 -KeepStage -SkipBuild when missing. A dynamic-CRT lanc.exe makes
# package.ps1 refuse (D53), so this only runs where a static-CRT release build exists.

param([switch]$Full, [string]$StageDir = '', [string]$OutDir = '', [string]$EvidenceDir = '')

$ErrorActionPreference = 'Stop'
$dist = $PSScriptRoot
$repoDist = Split-Path -Parent $dist
$repo = Split-Path -Parent $repoDist
$iconSrc = Join-Path $repo 'assets\brand\man-icon\man-icon.ico'
$customLayout = [bool]($StageDir -or $OutDir)
$stage = if ($StageDir) { [IO.Path]::GetFullPath($StageDir) } else { Join-Path $repoDist 'stage' }
$outDir = if ($OutDir) { [IO.Path]::GetFullPath($OutDir) } else { Join-Path $repoDist 'out' }
$setup = Join-Path $outDir 'ManLang-Setup-0.1.0-x64.exe'
$testKey = 'HKCU:\Software\ManLangD61Inno\Environment'
$fail = 0
$evidence = [ordered]@{
    schema = 'man-icon-inno-smoke/v1'
    tool = 'dist/windows/inno-smoke.ps1'
    task = 'task-35 D153 icon wiring'
    generated_at = (Get-Date).ToString('o')
    full = [bool]$Full
    custom_layout = $customLayout
    stage = $stage
    out_dir = $outDir
    setup = $setup
    canonical_icon = $iconSrc
    notes = @()
}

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

function Get-FileSha256([string]$Path) {
    return (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLower()
}

function Get-IconBitmapInfo([string]$Path) {
    # D153/task-35: read the associated 32x32 icon and hash its PNG bitmap. Works for
    # .exe (setup/uninstaller/lanc.exe) and .ico (installed man.ico) without GUI.
    try {
        Add-Type -AssemblyName System.Drawing
        $icon = [System.Drawing.Icon]::ExtractAssociatedIcon($Path)
        if ($null -eq $icon) { return @{ hash = ''; png = $null; error = 'no icon' } }
        $bmp = $icon.ToBitmap()
        try {
            $ms = New-Object System.IO.MemoryStream
            try {
                $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
                $bytes = $ms.ToArray()
                $sha = [System.Security.Cryptography.SHA256]::Create()
                try { $hex = ([BitConverter]::ToString($sha.ComputeHash($bytes)) -replace '-', '').ToLower() } finally { $sha.Dispose() }
                return @{ hash = $hex; png = $bytes }
            } finally { $ms.Dispose() }
        } finally { $bmp.Dispose(); $icon.Dispose() }
    } catch {
        return @{ hash = ''; png = $null; error = $_.Exception.Message }
    }
}

function Get-ShortcutInfo([string]$Path) {
    $sh = New-Object -ComObject WScript.Shell
    $sc = $sh.CreateShortcut($Path)
    return @{ target = [string]$sc.TargetPath; icon = [string]$sc.IconLocation }
}

function Get-UninstallItem {
    $base = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall'
    if (-not (Test-Path $base)) { return $null }
    foreach ($k in Get-ChildItem $base -ErrorAction SilentlyContinue) {
        $p = Get-ItemProperty -Path $k.PSPath -ErrorAction SilentlyContinue
        if ($p.DisplayName -like 'Man Language*') { return $p }
    }
    return $null
}

$iscc = Find-Iscc
if ($null -eq $iscc) {
    Write-Host "SKIP: Inno Setup (ISCC.exe) is not installed; cannot compile inno.iss"
    Write-Host "Install it with: winget install --id JRSoftware.InnoSetup -e"
    exit 0
}

if (-not (Test-Path -LiteralPath $iconSrc)) {
    Bad "canonical Man icon missing: $iconSrc (D153 assets/brand/man-icon/man-icon.ico)"
    exit 1
}
$iconHash = Get-FileSha256 $iconSrc

$stageFull = Test-Path -LiteralPath (Join-Path $stage 'lib\man\llvm\bin\clang.exe')
if (-not $customLayout -and (-not (Test-Path -LiteralPath $stage) -or ($Full -and -not $stageFull))) {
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
if (-not (Test-Path -LiteralPath $stage)) {
    Bad "stage missing: $stage (pass -StageDir <fixture> or build dist\stage via dist\package.ps1)"
    exit 1
}
# D153/task-35: the stage must carry man.ico (staged by package.ps1 from the canonical
# asset). Missing/mismatched icon = fail before compile; never silently ship icon-less.
$stageIcon = Join-Path $stage 'man.ico'
if (-not (Test-Path -LiteralPath $stageIcon)) {
    Bad "stage missing man.ico (D153 icon): $stageIcon -- rebuild stage via dist\package.ps1 [-Full] -KeepStage -SkipBuild"
    exit 1
}
if ((Get-FileSha256 $stageIcon) -ne $iconHash) {
    Bad "stage man.ico differs from canonical icon ($(Get-FileSha256 $stageIcon) vs $iconHash)"
    exit 1
}
Ok "stage man.ico matches canonical D153 icon ($iconHash)"

$T = Join-Path $env:TEMP ("d61-inno-" + [Guid]::NewGuid().ToString('N').Substring(0, 8))
New-Item -ItemType Directory -Path $T -Force | Out-Null
$prefix = Join-Path $T 'ManTest'
$group = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Man Language'
$groupBefore = Test-Path -LiteralPath $group

try {
    Write-Host "== 0. compile inno.iss =="
    $issArgs = "/DAppVersion=0.1.0"
    if ($StageDir) { $issArgs += " /DStageDir=`"$stage`"" }
    if ($OutDir) { $issArgs += " /O`"$outDir`"" }
    $issArgs += " `"$(Join-Path $dist 'inno.iss')`""
    Write-Host ("ISCC " + $issArgs)
    $code = Invoke-Exe $iscc $issArgs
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

    Write-Host "== 1a. D153/task-35 icon assertions =="
    $manIcon = Join-Path $prefix 'man.ico'
    $installedIconHash = ''
    if (Test-Path -LiteralPath $manIcon) {
        $installedIconHash = Get-FileSha256 $manIcon
        Ok "man.ico installed at {app}\man.ico ($((Get-Item -LiteralPath $manIcon).Length) bytes)"
        if ($installedIconHash -eq $iconHash) { Ok "installed man.ico sha256 == canonical D153 icon ($iconHash)" } else { Bad "installed man.ico sha256 mismatch ($installedIconHash vs $iconHash)" }
    } else { Bad 'man.ico missing in install root' }
    $iconEntry = @($m.files) | Where-Object { $_.path -eq 'man.ico' } | Select-Object -First 1
    if ($null -ne $iconEntry -and $iconEntry.sha256 -eq $iconHash) { Ok 'install-manifest lists man.ico with matching sha256' } else { Bad 'install-manifest missing/wrong man.ico entry' }

    # Shortcuts: Start Menu Docs + Uninstall must point IconLocation at {app}\man.ico,0.
    # (lanc.exe has no embedded icon yet, so shortcuts must NOT point at lanc.exe.)
    $wantIconLoc = "$manIcon,0"
    $shortcuts = @()
    $lnks = @(Get-ChildItem -LiteralPath $group -Filter '*.lnk' -ErrorAction SilentlyContinue)
    if ($lnks.Count -ge 2) { Ok "Start Menu shortcut files present ($($lnks.Count))" } else { Bad "Start Menu shortcut files missing (count=$($lnks.Count))" }
    $docsLnk = $lnks | Where-Object { $_.Name -like '*Docs*' } | Select-Object -First 1
    $uninsLnk = $lnks | Where-Object { $_.Name -like 'Uninstall*' } | Select-Object -First 1
    foreach ($pair in @(
            @('Start Menu Docs', $docsLnk, (Join-Path $prefix 'README.md')),
            @('Start Menu Uninstall', $uninsLnk, (Join-Path $prefix 'unins000.exe')))) {
        $label = $pair[0]; $lnk = $pair[1]; $wantTarget = $pair[2]
        if ($null -eq $lnk) { Bad "$label shortcut missing"; continue }
        $sc = Get-ShortcutInfo $lnk.FullName
        $shortcuts += [ordered]@{ name = $lnk.Name; target = $sc.target; icon_location = $sc.icon }
        if ($sc.icon -ieq $wantIconLoc) { Ok "$label IconLocation = {app}\man.ico,0" } else { Bad "$label IconLocation wrong: [$($sc.icon)] (want $wantIconLoc)" }
        if ($sc.target -ieq $wantTarget) { Ok "$label target ok" } else { Bad "$label target wrong: [$($sc.target)]" }
    }

    # Icon resources: Setup exe / unins000.exe / installed man.ico must extract the same
    # 32x32 bitmap (programmatic; no GUI automation / no screenshot).
    $docIcon = Get-IconBitmapInfo $manIcon
    $setupIcon = Get-IconBitmapInfo $setup
    $uninsPath = Join-Path $prefix 'unins000.exe'
    $uninsIcon = if (Test-Path -LiteralPath $uninsPath) { Get-IconBitmapInfo $uninsPath } else { @{ hash = ''; png = $null; error = 'unins000.exe missing' } }
    if ($setupIcon.hash -and $docIcon.hash -and ($setupIcon.hash -eq $docIcon.hash)) {
        Ok "SetupIconFile: setup exe icon bitmap == man.ico 32x32 ($($setupIcon.hash))"
    } else {
        Bad "setup exe icon bitmap differs from man.ico (setup=$($setupIcon.hash) man=$($docIcon.hash) err=$($setupIcon.error))"
    }
    if ($uninsIcon.hash -and $docIcon.hash -and ($uninsIcon.hash -eq $docIcon.hash)) {
        Ok "uninstaller exe icon bitmap == man.ico 32x32 ($($uninsIcon.hash))"
    } else {
        Bad "uninstaller exe icon bitmap differs from man.ico (unins=$($uninsIcon.hash) man=$($docIcon.hash) err=$($uninsIcon.error))"
    }
    $ui = Get-UninstallItem
    $displayIcon = if ($null -ne $ui) { [string]$ui.DisplayIcon } else { '' }
    if ($displayIcon -like '*man.ico*') { Ok "HKCU uninstall DisplayIcon -> man.ico ($displayIcon)" } else { Bad "HKCU uninstall DisplayIcon not man.ico ($displayIcon)" }
    $evidence.icon = [ordered]@{
        canonical_src = $iconSrc
        canonical_sha256 = $iconHash
        canonical_bytes = (Get-Item -LiteralPath $iconSrc).Length
        installed_path = $manIcon
        installed_sha256 = $installedIconHash
        manifest_entry = if ($null -ne $iconEntry) { [ordered]@{ path = $iconEntry.path; sha256 = $iconEntry.sha256 } } else { $null }
        setup_exe = [ordered]@{ path = $setup; bytes = (Get-Item -LiteralPath $setup).Length; setup_icon_bitmap_sha256 = $setupIcon.hash }
        uninstaller = [ordered]@{ path = $uninsPath; icon_bitmap_sha256 = $uninsIcon.hash }
        man_ico_bitmap_sha256 = $docIcon.hash
        shortcuts = $shortcuts
        shortcut_expected_icon_location = $wantIconLoc
        display_icon = $displayIcon
    }
    if ($EvidenceDir) {
        $evidence.icon_pngs = @{ 'setup-icon.png' = $setupIcon.png; 'unins-icon.png' = $uninsIcon.png; 'man-ico.png' = $docIcon.png }
    }

    if ($Full) {
        Write-Host "== 1b. full payload assertions (D53) =="
        foreach ($rel in @(
            'lib\man\llvm\bin\clang.exe',
            'lib\man\llvm\bin\ld.lld.exe',
            'lib\man\llvm\bin\lld-link.exe',
            'lib\man\llvm\bin\llvm-as.exe',
            'lib\man\msvc\lib\x64\msvc\libcmt.lib',
            'lib\man\msvc\lib\x64\ucrt\ucrt.lib',
            'LICENSE', 'mans.lock', 'sbom.spdx.json', 'man.ico')) {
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
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'man.ico'))) { Ok 'man.ico removed' } else { Bad 'man.ico left behind' }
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
    # task-35: clean residue if a run failed before uninstall (only entries pointing into
    # our TEMP dir; a pre-existing Start Menu group is never touched).
    foreach ($k in @(Get-ChildItem 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall' -ErrorAction SilentlyContinue)) {
        $loc = (Get-ItemProperty -Path $k.PSPath -Name InstallLocation -ErrorAction SilentlyContinue).InstallLocation
        $dn = (Get-ItemProperty -Path $k.PSPath -Name DisplayName -ErrorAction SilentlyContinue).DisplayName
        if ($dn -like 'Man Language*' -and $loc -and ($loc -like "$T*")) { Remove-Item -Path $k.PSPath -Recurse -Force -ErrorAction SilentlyContinue }
    }
    if ((-not $groupBefore) -and (Test-Path -LiteralPath $group)) { Remove-Item -LiteralPath $group -Recurse -Force -ErrorAction SilentlyContinue }
    Remove-Item -LiteralPath $T -Recurse -Force -ErrorAction SilentlyContinue
}

$evidence.result = if ($fail -eq 0) { 'ALL PASS' } else { 'SOME FAILED' }
$evidence.fail = $fail
if ($EvidenceDir) {
    New-Item -ItemType Directory -Path $EvidenceDir -Force | Out-Null
    $evOut = [ordered]@{}
    foreach ($k in $evidence.Keys) { if ($k -ne 'icon_pngs') { $evOut[$k] = $evidence[$k] } }
    [IO.File]::WriteAllText((Join-Path $EvidenceDir 'icon-evidence.json'), ($evOut | ConvertTo-Json -Depth 10), (New-Object System.Text.UTF8Encoding($false)))
    if ($null -ne $evidence.icon_pngs) {
        foreach ($n in @('setup-icon.png', 'unins-icon.png', 'man-ico.png')) {
            if ($evidence.icon_pngs.ContainsKey($n) -and $null -ne $evidence.icon_pngs[$n]) {
                [IO.File]::WriteAllBytes((Join-Path $EvidenceDir $n), [byte[]]$evidence.icon_pngs[$n])
            }
        }
    }
    Write-Host "icon evidence: $EvidenceDir"
}

Write-Host ""
if ($fail -eq 0) { Write-Host 'ALL PASS'; exit 0 } else { Write-Host 'SOME FAILED'; exit 1 }
