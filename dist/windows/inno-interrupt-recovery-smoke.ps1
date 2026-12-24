# F-02/FI-FIND-05 P1 (B04 v4) regression smoke: interrupted install -> reinstall -> uninstall.
#
# Usage:  powershell -NoProfile -ExecutionPolicy Bypass -File dist\windows\inno-interrupt-recovery-smoke.ps1
#         [-Json <result.json>] [-KillAfterUninsMs 0] [-KeepTemp]
#
# Reproduces the B04 v4 failure mode in a TEMP layout (never publishes; never touches
# real dist\stage / dist\out / C+3 archives):
#   1. interrupt a silent install as soon as unins*.exe appears (stale unins000.exe +
#      0-byte unins000.dat; install-manifest.json not yet written);
#   2. reinstall (recovery) -> assert a SINGLE current uninstaller (stale pair removed;
#      no unins000+unins001 dual state) and a working install;
#   3. uninstall via the REAL user paths:
#        Case A: HKCU UninstallString target (registry)
#        Case B: Start Menu "Uninstall Man Language.lnk" target
#      assert exit 0 and ZERO residue: prefix gone, no unins*.exe/.dat, no registry
#      entry, no Start Menu group, no scratch PATH entry;
#   4. fresh install -> uninstall control: zero residue;
#   5. user file (my-notes.txt in install root) is preserved; only it remains; no
#      unins*/reg/menu/path residue (D61: user files never deleted).
#
# The fixture stage is a TEMP slim stage built by this script (bin/lanc.exe is a fake
# MZ fixture; manifest-helper.ps1 runs for real). The installer is compiled from the
# real dist\windows\inno.iss with /DStageDir=<TEMP stage> /O<TEMP out>, so the icon /
# uninstaller / PATH / D61 logic under test is the real production script.
#
# PATH isolation: MAN_INNO_ENV_KEY points at a scratch HKCU key; real user PATH is
# snapshotted before/after and never modified. Baseline (no Man Language uninstall
# entry / Start Menu group) is asserted before the run; all test residue is removed in
# finally. This is a local TEMP fixture, NOT a clean-VM/real-full acceptance (B04 P20
# still re-runs verify's v4 in the clean Win11 VM on the next candidate).

param(
    [string]$InnoIss = '',
    [string]$Json = '',
    [int]$KillAfterUninsMs = 0,
    [switch]$KeepTemp
)

$ErrorActionPreference = 'Stop'
$dist = $PSScriptRoot
$repoDist = Split-Path -Parent $dist
$repo = Split-Path -Parent $repoDist
if (-not $InnoIss) { $InnoIss = Join-Path $dist 'inno.iss' }
$iscc = $null
if ($env:INNO_ISCC -and (Test-Path -LiteralPath $env:INNO_ISCC)) { $iscc = $env:INNO_ISCC }
if (-not $iscc) {
    foreach ($p in @(
            (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe'),
            (Join-Path $env:ProgramFiles 'Inno Setup 6\ISCC.exe'),
            (Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe'))) {
        if ($p -and (Test-Path -LiteralPath $p)) { $iscc = $p; break }
    }
}
if (-not $iscc) { Write-Host 'SKIP: Inno Setup (ISCC.exe) is not installed; cannot compile inno.iss'; exit 0 }

$fail = 0
function Ok([string]$m) { Write-Host "PASS: $m" }
function Bad([string]$m) { Write-Host "FAIL: $m" -ForegroundColor Red; $script:fail = 1 }
function Sha([string]$p) { if ($p -and (Test-Path -LiteralPath $p)) { return (Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash.ToLower() } else { return '' } }
function CleanTarget([string]$s) { if ($null -eq $s) { return '' }; return $s.Trim().Trim('"') }

$Work = Join-Path $env:TEMP ('inno-b04-' + [Guid]::NewGuid().ToString('N').Substring(0, 8))
$fixtureStage = Join-Path $Work 'stage'
$outDir = Join-Path $Work 'out'
$logDir = Join-Path $Work 'logs'
$prefix = Join-Path $Work 'Man'
$group = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Man Language'
$envKeyRel = 'Software\ManLangB04RecoverySmoke\Environment'
$envKeyPs = 'HKCU:\Software\ManLangB04RecoverySmoke\Environment'
$env:MAN_INNO_ENV_KEY = $envKeyRel
$iconSrc = Join-Path $repo 'assets\brand\man-icon\man-icon.ico'
$evidence = [ordered]@{
    schema = 'man-inno-interrupt-recovery/v1'
    tool = 'dist/windows/inno-interrupt-recovery-smoke.ps1'
    generated_at = (Get-Date).ToString('o')
    task = 'FI-FIND-05 P1 / B04 v4 regression (repair 496)'
    inno_iss = $InnoIss
    inno_iss_sha256 = (Sha $InnoIss)
    notes = @(
        'TEMP fixture; real inno.iss; fake MZ lanc.exe; not a clean VM / real-full acceptance',
        'interrupt = kill ManLang-Setup* + .tmp as soon as unins*.exe appears; assert manifest absent',
        'reinstall must clean the stale unins pair (single current uninstaller); uninstall via registry / Start Menu target must leave zero residue',
        'C+3 E4 9b504a93 and real dist/stage|dist/out are not touched; nothing is published'
    )
}

function Get-Unins {
    $out = @()
    if (Test-Path -LiteralPath $prefix) {
        foreach ($f in @(Get-ChildItem -LiteralPath $prefix -Filter 'unins*' -File -ErrorAction SilentlyContinue | Sort-Object Name)) {
            $out += [ordered]@{ name = $f.Name; bytes = $f.Length; sha256 = (Sha $f.FullName) }
        }
    }
    return $out
}
function Get-ManReg {
    $out = @()
    foreach ($k in @(Get-ChildItem 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall' -ErrorAction SilentlyContinue)) {
        $p = Get-ItemProperty -Path $k.PSPath -ErrorAction SilentlyContinue
        if ($p.DisplayName -and ($p.DisplayName -match 'Man Language')) {
            $out += [ordered]@{ key = $k.PSChildName; display = [string]$p.DisplayName; uninstallString = [string]$p.UninstallString; installLocation = [string]$p.InstallLocation }
        }
    }
    return $out
}
function Get-Menu {
    $out = @()
    if (Test-Path -LiteralPath $group) {
        $out += @(Get-ChildItem -LiteralPath $group -Force -ErrorAction SilentlyContinue | ForEach-Object { $_.Name })
    }
    return $out
}
function Get-MenuUninstallTarget {
    $lnk = Join-Path $group 'Uninstall Man Language.lnk'
    if (-not (Test-Path -LiteralPath $lnk)) { return '' }
    $sh = New-Object -ComObject WScript.Shell
    $sc = $sh.CreateShortcut($lnk)
    return CleanTarget ([string]$sc.TargetPath)
}
function Get-PathMan {
    $p = (Get-ItemProperty -Path $envKeyPs -Name Path -ErrorAction SilentlyContinue).Path
    if (-not $p) { return @() }
    return @($p -split ';' | Where-Object { $_ -match 'Man|inno-b04-' })
}
function Get-Residual {
    $pf = @()
    if (Test-Path -LiteralPath $prefix) {
        $pf = @(Get-ChildItem -LiteralPath $prefix -Recurse -Force -ErrorAction SilentlyContinue | ForEach-Object { $_.FullName.Substring($prefix.Length).TrimStart('\') })
    }
    return [ordered]@{ prefix = (Test-Path -LiteralPath $prefix); prefixFiles = $pf; uninsFiles = @(Get-Unins); reg = @(Get-ManReg); menu = @(Get-Menu); pathMan = @(Get-PathMan) }
}
function Test-ResidualClean($r) {
    return ((-not $r.prefix) -and ($r.uninsFiles.Count -eq 0) -and ($r.reg.Count -eq 0) -and ($r.menu.Count -eq 0) -and ($r.pathMan.Count -eq 0))
}
function Cleanup-Test {
    try { Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -match '^ManLang-Setup|^is-|^_iu|^unins\d+$' } | ForEach-Object { try { Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue } catch {} } } catch {}
    Start-Sleep -Milliseconds 300
    if (Test-Path -LiteralPath $prefix) { Remove-Item -LiteralPath $prefix -Recurse -Force -ErrorAction SilentlyContinue }
    foreach ($k in @(Get-ChildItem 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall' -ErrorAction SilentlyContinue)) {
        $p = Get-ItemProperty -Path $k.PSPath -ErrorAction SilentlyContinue
        if ($p.DisplayName -and ($p.DisplayName -match 'Man Language')) { Remove-Item -Path $k.PSPath -Recurse -Force -ErrorAction SilentlyContinue }
    }
    if (Test-Path -LiteralPath $group) { Remove-Item -LiteralPath $group -Recurse -Force -ErrorAction SilentlyContinue }
    if (Test-Path -LiteralPath $envKeyPs) { Set-ItemProperty -Path $envKeyPs -Name Path -Value 'C:\Existing' -ErrorAction SilentlyContinue }
}
function Invoke-Installer([string]$exe, [string]$dir, [int]$timeoutSec = 90) {
    $log = Join-Path $logDir ('setup-' + [Guid]::NewGuid().ToString('N').Substring(0, 6) + '.log')
    $args = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-', ('/DIR=' + $dir), '/MERGETASKS=addtopath', ('/LOG=' + $log))
    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = $exe
    $psi.Arguments = (($args | ForEach-Object { if ($_ -match ' ') { '"' + $_ + '"' } else { $_ } }) -join ' ')
    $psi.UseShellExecute = $false; $psi.CreateNoWindow = $true
    $p = [System.Diagnostics.Process]::Start($psi)
    if (-not $p.WaitForExit($timeoutSec * 1000)) { try { $p.Kill() } catch {}; return @{ exit = -999; timedOut = $true; log = $log } }
    return @{ exit = $p.ExitCode; timedOut = $false; log = $log }
}
function Invoke-Uninstaller([string]$target, [string]$tag, [int]$waitSec = 30) {
    if (-not $target -or -not (Test-Path -LiteralPath $target)) { return @{ ran = $false; exit = $null; note = "missing target: $target" } }
    $log = Join-Path $logDir ('unins-' + $tag + '.log')
    $args = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', ('/LOG=' + $log))
    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = $target
    $psi.Arguments = (($args | ForEach-Object { if ($_ -match ' ') { '"' + $_ + '"' } else { $_ } }) -join ' ')
    $psi.UseShellExecute = $false; $psi.CreateNoWindow = $true
    $p = [System.Diagnostics.Process]::Start($psi)
    $timedOut = $false
    if (-not $p.WaitForExit($waitSec * 1000)) { $timedOut = $true; try { $p.Kill() } catch {} }
    $exit = if ($timedOut) { -999 } else { $p.ExitCode }
    $t = 0
    while ($t -lt 12) {
        $r = Get-Residual
        if ((-not $r.prefix) -and ($r.uninsFiles.Count -eq 0) -and ($r.reg.Count -eq 0) -and ($r.menu.Count -eq 0) -and ($r.pathMan.Count -eq 0)) { break }
        Start-Sleep -Milliseconds 500; $t++
    }
    return @{ ran = $true; exit = $exit; timedOut = $timedOut; log = $log; target = $target; waited_poll_s = [math]::Round($t * 0.5, 1) }
}
function Invoke-Interrupt([string]$exe) {
    $attempts = 0
    for ($i = 0; $i -lt 4; $i++) {
        $attempts++
        Cleanup-Test
        if (-not (Test-Path -LiteralPath $envKeyPs)) { New-Item -Path $envKeyPs -Force | Out-Null }
        Set-ItemProperty -Path $envKeyPs -Name Path -Value 'C:\Existing'
        $p = Start-Process -FilePath $exe -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-', ('/DIR=' + $prefix)) -PassThru
        $saw = $false; $deadline = (Get-Date).AddSeconds(25)
        while ((Get-Date) -lt $deadline) {
            if (Test-Path -LiteralPath $prefix) {
                $names = @(Get-ChildItem -LiteralPath $prefix -Filter 'unins*.exe' -File -ErrorAction SilentlyContinue)
                if ($names.Count -gt 0) { $saw = $true; break }
            }
            Start-Sleep -Milliseconds 40
        }
        Start-Sleep -Milliseconds $KillAfterUninsMs
        $killed = @()
        try { Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -match '^ManLang-Setup|^is-|^_iu' } | ForEach-Object { $killed += ($_.ProcessName + ':' + $_.Id); try { Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue } catch {} } } catch {}
        Start-Sleep -Milliseconds 1800
        try { if (-not $p.HasExited) { try { $p.Kill() } catch {} } } catch {}
        $t = 0; while ($t -lt 20) { $alive = @(Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -match '^ManLang-Setup|^is-|^_iu' }); if ($alive.Count -eq 0) { break }; Start-Sleep -Milliseconds 250; $t++ }
        $manifest = Test-Path -LiteralPath (Join-Path $prefix 'install-manifest.json')
        $unins = @(Get-Unins)
        $dat0 = (@($unins | Where-Object { $_.name -match '^unins\d{3}\.dat$' -and $_.bytes -eq 0 }).Count -gt 0)
        if ($saw -and (-not $manifest) -and $dat0) {
            return [ordered]@{ ok = $true; attempts = $attempts; killed = $killed; sawUnins = $saw; manifest = $manifest; uninsFiles = $unins }
        }
    }
    return [ordered]@{ ok = $false; attempts = $attempts; killed = @(); sawUnins = $false; manifest = (Test-Path -LiteralPath (Join-Path $prefix 'install-manifest.json')); uninsFiles = @(Get-Unins) }
}
function Assert-ReinstallClean([string]$label) {
    $un = @(Get-Unins)
    $exes = @($un | Where-Object { $_.name -match '^unins\d{3}\.exe$' })
    $dats = @($un | Where-Object { $_.name -match '^unins\d{3}\.dat$' })
    $mirrored = $false
    if ($exes.Count -eq 1 -and $dats.Count -eq 1) {
        $mirrored = (($exes[0].name -replace '\.exe$', '') -eq ($dats[0].name -replace '\.dat$', ''))
    }
    if ($exes.Count -eq 1 -and $mirrored) { Ok "${label}: reinstall left a single current uninstaller ($($exes[0].name) + .dat; stale pair cleaned)" } else { Bad "${label}: reinstall uninstaller state not clean: $(($un | ForEach-Object { $_.name + ':' + $_.bytes }) -join ',')" }
    if (Test-Path -LiteralPath (Join-Path $prefix 'bin\lanc.exe')) { Ok "${label}: bin\lanc.exe present" } else { Bad "${label}: bin\lanc.exe missing" }
    if (Test-Path -LiteralPath (Join-Path $prefix 'install-manifest.json')) { Ok "${label}: install-manifest.json written" } else { Bad "${label}: install-manifest.json missing" }
    return [ordered]@{ uninsFiles = $un; exe = $(if ($exes.Count -eq 1) { $exes[0].name } else { '' }) }
}
function Assert-ResidualClean([string]$label, $res, [string]$expectPrefixMode = 'removed') {
    $clean = Test-ResidualClean $res
    if ($expectPrefixMode -eq 'removed') {
        if ($clean) { Ok "${label}: zero residue (prefix/unins/reg/menu/path all clean)" } else { Bad "${label}: residue: prefix=$($res.prefix) files=$(($res.prefixFiles) -join ',') unins=$(($res.uninsFiles | ForEach-Object { $_.name }) -join ',') reg=$($res.reg.Count) menu=$($res.menu.Count) path=$($res.pathMan.Count)" }
    }
    else {
        $onlyUser = ($res.prefix -and $res.prefixFiles.Count -eq 1 -and $res.prefixFiles[0] -eq 'my-notes.txt')
        $restClean = (($res.uninsFiles.Count -eq 0) -and ($res.reg.Count -eq 0) -and ($res.menu.Count -eq 0) -and ($res.pathMan.Count -eq 0))
        if ($onlyUser -and $restClean) { Ok "${label}: user file kept; only my-notes.txt remains; unins/reg/menu/path clean" } else { Bad "${label}: user-file residue unexpected: prefix=$($res.prefix) files=$(($res.prefixFiles) -join ',') unins=$(($res.uninsFiles | ForEach-Object { $_.name }) -join ',') reg=$($res.reg.Count) menu=$($res.menu.Count) path=$($res.pathMan.Count)" }
    }
}

try {
    # ---- baseline + fixture stage ------------------------------------------------
    if (Test-Path -LiteralPath $group) { throw "baseline not clean: Start Menu group exists ($group)" }
    $regBase = @(Get-ManReg)
    if ($regBase.Count -gt 0) { throw "baseline not clean: Man Language uninstall entry exists ($($regBase[0].display))" }
    if (Test-Path -LiteralPath $prefix) { throw "baseline not clean: prefix exists ($prefix)" }
    if (-not (Test-Path -LiteralPath $iconSrc)) { throw "canonical Man icon missing: $iconSrc" }
    New-Item -ItemType Directory -Path (Join-Path $fixtureStage 'bin'), (Join-Path $fixtureStage 'targets\x86_64'), $outDir, $logDir -Force | Out-Null
    Set-Content -LiteralPath (Join-Path $fixtureStage 'bin\lanc.exe') -Value 'MZfake fixture lanc (inno-interrupt-recovery-smoke)' -Encoding ASCII
    Set-Content -LiteralPath (Join-Path $fixtureStage 'README.md') -Value 'fixture readme' -Encoding ASCII
    Set-Content -LiteralPath (Join-Path $fixtureStage 'mans.toml') -Value 'name = "man-lang"' -Encoding ASCII
    Set-Content -LiteralPath (Join-Path $fixtureStage 'mans.lock') -Value '{"version":1}' -Encoding ASCII
    Set-Content -LiteralPath (Join-Path $fixtureStage 'LICENSE') -Value 'MITNC-1.0 fixture' -Encoding ASCII
    Set-Content -LiteralPath (Join-Path $fixtureStage 'sbom.spdx.json') -Value '{}' -Encoding ASCII
    Set-Content -LiteralPath (Join-Path $fixtureStage 'targets\x86_64\y.txt') -Value 'target' -Encoding ASCII
    Copy-Item -LiteralPath $iconSrc -Destination (Join-Path $fixtureStage 'man.ico') -Force
    $fx = @()
    foreach ($rel in @('bin/lanc.exe', 'README.md', 'mans.toml', 'mans.lock', 'LICENSE', 'sbom.spdx.json', 'man.ico', 'targets/x86_64/y.txt')) {
        $full = Join-Path $fixtureStage ($rel -replace '/', '\')
        $fx += [ordered]@{ path = $rel; bytes = (Get-Item -LiteralPath $full).Length; sha256 = (Sha $full) }
    }
    $man = [ordered]@{ schema = 1; product = 'man-lang'; version = '9.9.9'; commit = 'fixture-b04'; files = $fx } | ConvertTo-Json -Depth 6
    [IO.File]::WriteAllText((Join-Path $fixtureStage 'manifest.json'), $man, (New-Object System.Text.UTF8Encoding($false)))

    # snapshot real user PATH (HKCU Environment Path kind+value, not expanded)
    function Get-RealPathSnapshot {
        $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment')
        if ($null -eq $key) { return 'KEY-MISSING' }
        try {
            if ($key.GetValueNames() -contains 'Path') {
                return $key.GetValueKind('Path').ToString() + '|' + $key.GetValue('Path', '', [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
            }
            return 'NONE'
        } finally { $key.Close() }
    }
    $realPathBefore = Get-RealPathSnapshot

    Write-Host '== 0. compile installer (real inno.iss; TEMP stage + TEMP out) =='
    $isccArgs = "/DAppVersion=0.1.0 /DStageDir=`"$fixtureStage`" /O`"$outDir`" `"$InnoIss`""
    $p = Start-Process -FilePath $iscc -ArgumentList $isccArgs -Wait -PassThru -NoNewWindow -RedirectStandardOutput (Join-Path $logDir 'iscc.out.log') -RedirectStandardError (Join-Path $logDir 'iscc.err.log')
    $setup = Join-Path $outDir 'ManLang-Setup-0.1.0-x64.exe'
    if ($p.ExitCode -eq 0 -and (Test-Path -LiteralPath $setup)) { Ok "ISCC compile exit 0 ($((Get-Item -LiteralPath $setup).Length) bytes; inno.iss sha256 $($evidence.inno_iss_sha256))" } else { Bad "ISCC compile failed (exit $($p.ExitCode))"; throw 'compile failed' }
    $evidence.installer = [ordered]@{ path = $setup; bytes = (Get-Item -LiteralPath $setup).Length; sha256 = (Sha $setup) }
    $evidence.fixture_stage_files = $fx.Count

    # ---- Case A: registry UninstallString -> real uninstall ----------------------
    Write-Host '== A. interrupt -> reinstall -> uninstall via registry UninstallString =='
    $ia = Invoke-Interrupt $setup
    if ($ia.ok) { Ok "A: interrupted mid-install (attempts=$($ia.attempts); unins000.dat=0B; manifest absent; killed=$($ia.killed -join ','))" } else { Bad "A: could not capture interrupted state: unins=$(($ia.uninsFiles | ForEach-Object { $_.name + ':' + $_.bytes }) -join ',') manifest=$($ia.manifest)" }
    $ra = Invoke-Installer $setup $prefix
    if ($ra.exit -eq 0) { Ok 'A: reinstall exit 0' } else { Bad "A: reinstall exit $($ra.exit)" }
    $reA = Assert-ReinstallClean 'A'
    $regA = @(Get-ManReg)
    $regTargetA = if ($regA.Count -gt 0) { CleanTarget $regA[0].uninstallString } else { '' }
    if ($regTargetA -and (Test-Path -LiteralPath $regTargetA)) { Ok "A: registry UninstallString -> $(Split-Path -Leaf $regTargetA)" } else { Bad "A: registry UninstallString invalid ($regTargetA)" }
    if ($reA.exe -and ((Split-Path -Leaf $regTargetA) -ieq $reA.exe)) { Ok 'A: registry target == current (single) uninstaller' } else { Bad "A: registry target $(Split-Path -Leaf $regTargetA) != active $($reA.exe)" }
    $ua = Invoke-Uninstaller $regTargetA 'A-registry'
    if ($ua.ran -and $ua.exit -eq 0) { Ok 'A: uninstall exit 0' } else { Bad "A: uninstall failed (exit=$($ua.exit))" }
    $resA = Get-Residual
    Assert-ResidualClean 'A' $resA 'removed'
    $evidence.case_A = [ordered]@{ interrupted = $ia; reinstall_exit = $ra.exit; reinstalled = $reA; registry_target = $regTargetA; uninstall = $ua; residual = $resA }

    # ---- Case B: Start Menu Uninstall shortcut target -> real uninstall ----------
    Write-Host '== B. interrupt -> reinstall -> uninstall via Start Menu Uninstall shortcut target =='
    $ib = Invoke-Interrupt $setup
    if ($ib.ok) { Ok "B: interrupted mid-install (attempts=$($ib.attempts); unins000.dat=0B; manifest absent; killed=$($ib.killed -join ','))" } else { Bad "B: could not capture interrupted state" }
    $rb = Invoke-Installer $setup $prefix
    if ($rb.exit -eq 0) { Ok 'B: reinstall exit 0' } else { Bad "B: reinstall exit $($rb.exit)" }
    $reB = Assert-ReinstallClean 'B'
    $menuTargetB = Get-MenuUninstallTarget
    if ($menuTargetB -and (Test-Path -LiteralPath $menuTargetB)) { Ok "B: Start Menu Uninstall target -> $(Split-Path -Leaf $menuTargetB)" } else { Bad "B: Start Menu Uninstall target invalid ($menuTargetB)" }
    if ($reB.exe -and ((Split-Path -Leaf $menuTargetB) -ieq $reB.exe)) { Ok 'B: Start Menu target == current (single) uninstaller' } else { Bad "B: Start Menu target $(Split-Path -Leaf $menuTargetB) != active $($reB.exe)" }
    $ub = Invoke-Uninstaller $menuTargetB 'B-startmenu'
    if ($ub.ran -and $ub.exit -eq 0) { Ok 'B: uninstall exit 0' } else { Bad "B: uninstall failed (exit=$($ub.exit))" }
    $resB = Get-Residual
    Assert-ResidualClean 'B' $resB 'removed'
    $evidence.case_B = [ordered]@{ interrupted = $ib; reinstall_exit = $rb.exit; reinstalled = $reB; menu_target = $menuTargetB; uninstall = $ub; residual = $resB }

    # ---- fresh control ----------------------------------------------------------
    Write-Host '== C. fresh install -> uninstall control =='
    Cleanup-Test
    $rc = Invoke-Installer $setup $prefix
    if ($rc.exit -eq 0 -and (Test-Path -LiteralPath (Join-Path $prefix 'install-manifest.json'))) { Ok 'C: fresh install exit 0 + manifest written' } else { Bad "C: fresh install failed (exit=$($rc.exit))" }
    $freshUnins = @(Get-Unins)
    $freshExe = @($freshUnins | Where-Object { $_.name -match '^unins\d{3}\.exe$' })
    if ($freshExe.Count -eq 1) { Ok "C: fresh install has one uninstaller ($($freshExe[0].name))" } else { Bad "C: fresh uninstaller count $($freshExe.Count)" }
    $regC = @(Get-ManReg)
    $targetC = if ($regC.Count -gt 0) { CleanTarget $regC[0].uninstallString } else { '' }
    $uc = Invoke-Uninstaller $targetC 'C-fresh'
    if ($uc.ran -and $uc.exit -eq 0) { Ok 'C: fresh uninstall exit 0' } else { Bad "C: fresh uninstall failed (exit=$($uc.exit))" }
    $resC = Get-Residual
    Assert-ResidualClean 'C' $resC 'removed'
    $evidence.case_fresh = [ordered]@{ install_exit = $rc.exit; uninstall = $uc; residual = $resC }

    # ---- user file preserved ----------------------------------------------------
    Write-Host '== D. interrupt -> reinstall -> user file kept -> uninstall =='
    $id = Invoke-Interrupt $setup
    if ($id.ok) { Ok 'D: interrupted mid-install' } else { Bad 'D: could not capture interrupted state' }
    $rd = Invoke-Installer $setup $prefix
    if ($rd.exit -eq 0) { Ok 'D: reinstall exit 0' } else { Bad "D: reinstall exit $($rd.exit)" }
    [void](Assert-ReinstallClean 'D')
    Set-Content -LiteralPath (Join-Path $prefix 'my-notes.txt') -Value 'user notes (must be kept)' -Encoding ASCII
    $regD = @(Get-ManReg)
    $targetD = if ($regD.Count -gt 0) { CleanTarget $regD[0].uninstallString } else { '' }
    $ud = Invoke-Uninstaller $targetD 'D-userfile'
    if ($ud.ran -and $ud.exit -eq 0) { Ok 'D: uninstall exit 0' } else { Bad "D: uninstall failed (exit=$($ud.exit))" }
    $resD = Get-Residual
    Assert-ResidualClean 'D' $resD 'userfile'
    $evidence.case_userfile = [ordered]@{ interrupted = $id; reinstall_exit = $rd.exit; uninstall = $ud; residual = $resD }

    # ---- real PATH untouched ----------------------------------------------------
    $realPathAfter = Get-RealPathSnapshot
    if ($realPathAfter -eq $realPathBefore) { Ok 'REAL user PATH untouched' } else { Bad 'REAL user PATH changed!' }
    $evidence.real_path_unchanged = ($realPathAfter -eq $realPathBefore)
}
catch {
    Bad ('exception: ' + $_.Exception.Message)
    $evidence.error = [string]$_.Exception.Message
}
finally {
    Cleanup-Test
    Remove-Item Env:MAN_INNO_ENV_KEY -ErrorAction SilentlyContinue
    if (Test-Path -LiteralPath 'HKCU:\Software\ManLangB04RecoverySmoke') { Remove-Item -LiteralPath 'HKCU:\Software\ManLangB04RecoverySmoke' -Recurse -Force -ErrorAction SilentlyContinue }
    $evidence.result = if ($fail -eq 0) { 'ALL PASS' } else { 'SOME FAILED' }
    $evidence.fail = $fail
    if ($Json) {
        $jd = Split-Path -Parent $Json
        if ($jd -and -not (Test-Path -LiteralPath $jd)) { New-Item -ItemType Directory -Path $jd -Force | Out-Null }
        [IO.File]::WriteAllText($Json, ($evidence | ConvertTo-Json -Depth 12), (New-Object System.Text.UTF8Encoding($false)))
        Write-Host "json: $Json"
    }
    if ($KeepTemp) { Write-Host "kept temp: $Work" } else { Remove-Item -LiteralPath $Work -Recurse -Force -ErrorAction SilentlyContinue }
}

Write-Host ''
if ($fail -eq 0) { Write-Host 'ALL PASS'; exit 0 } else { Write-Host 'SOME FAILED'; exit 1 }
