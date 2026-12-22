# manual-qemu-verify.ps1 -- GL-05: verify QEMU examples (UART / inline asm / Cap MMIO) with the EXISTING lanc + QEMU.
#
# Scope: read-only w.r.t. repo source; builds temporary images under %TEMP% and boots qemu-system-x86_64
# (headless, serial to file). Does NOT run cargo/check.cmd, does NOT rebuild lanc, does NOT touch the network.
# QEMU target != real hardware / clean VM / Linux / arm64; those remain ENV_BLOCKED (recorded in JSON).
#
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-qemu-verify.ps1
#   ... -OutDir docs\l9.5 -Label gl-05-qemu-verify-2026-12-22
#   ... -Only uart -BootSeconds 6 -KeepTemp
# Exit: 0 all discovered examples passed; 1 a build/boot/assert failed; 2 environment blocked (no QEMU/lanc).
# This file is intentionally ASCII-only (Windows PowerShell 5.1 reads BOM-less .ps1 as ANSI).
param(
    [string]$Root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path,
    [string]$Lanc = "",
    [string]$Qemu = "",
    [int]$BootSeconds = 5,
    [string]$OutDir = "docs\l9.5",
    [string]$Label = "gl-05-qemu-verify-2026-12-22",
    [string]$Only = "",
    [switch]$KeepTemp,
    [switch]$FailOnBlocked,
    [switch]$SkipNewFlow
)

$ErrorActionPreference = "Continue"
$manifestPath = Join-Path $Root "docs\manual\examples\qemu\examples.json"
$examplesDir = Join-Path $Root "docs\manual\examples\qemu"

function Find-Lanc {
    if ($Lanc -and (Test-Path $Lanc)) { return (Resolve-Path $Lanc).Path }
    $cands = @(
        (Join-Path $Root "target\debug\lanc.exe"),
        (Join-Path $Root "target\debug\lanc")
    )
    foreach ($c in $cands) { if (Test-Path $c) { return (Resolve-Path $c).Path } }
    $cmd = Get-Command lanc -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    return $null
}

function Find-Qemu {
    if ($Qemu -and (Test-Path $Qemu)) { return (Resolve-Path $Qemu).Path }
    $cmd = Get-Command qemu-system-x86_64 -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    foreach ($c in @(
        "C:\Program Files\qemu\qemu-system-x86_64.exe",
        "C:\Program Files (x86)\qemu\qemu-system-x86_64.exe"
    )) { if (Test-Path $c) { return $c } }
    return $null
}

$lancPath = Find-Lanc
$qemuPath = Find-Qemu
$gitHead = ""
try { $gitHead = (& git -C $Root rev-parse --short HEAD 2>$null | Out-String).Trim() } catch { $gitHead = "" }

if (-not (Test-Path $manifestPath)) {
    Write-Host "[FAIL] manifest not found: $manifestPath"
    exit 2
}
$manifest = Get-Content $manifestPath -Raw -Encoding UTF8 | ConvertFrom-Json
$examples = @($manifest.examples)
if ($Only) { $examples = @($examples | Where-Object { $_.id -eq $Only }) }
if ($examples.Count -eq 0) {
    Write-Host "[FAIL] no examples selected (Only='$Only')"
    exit 2
}

$blocked = $false
$blockedReason = ""
if (-not $lancPath) { $blocked = $true; $blockedReason = "lanc not found (run 'cargo build -p lanc' yourself, or pass -Lanc)" }
elseif (-not $qemuPath) { $blocked = $true; $blockedReason = "qemu-system-x86_64 not found (install QEMU or pass -Qemu)" }

$qemuVersion = ""
if ($qemuPath) {
    try { $qemuVersion = (& $qemuPath --version 2>$null | Select-Object -First 1 | Out-String).Trim() } catch { $qemuVersion = "" }
}
$lancMtime = ""
if ($lancPath) { try { $lancMtime = (Get-Item $lancPath).LastWriteTime.ToString("o") } catch { $lancMtime = "" } }

$workRoot = Join-Path $env:TEMP ("man-manual-qemu-" + $PID)
New-Item -ItemType Directory -Force -Path $workRoot | Out-Null

$results = @()
$passed = 0
$failed = 0
$blockedCount = 0

try {
    foreach ($ex in $examples) {
        $id = [string]$ex.id
        $src = Join-Path $examplesDir ([string]$ex.file)
        $elf = Join-Path $workRoot ($id + ".elf")
        $serial = Join-Path $workRoot ($id + ".serial.txt")
        $mode = [string]$ex.mode
        $modeFlag = if ($mode -eq "boot-image") { "--boot-image" } elseif ($mode -eq "freestanding") { "--freestanding" } else { "" }
        $expect = [string]$ex.expect
        $matchMode = if ($ex.match) { [string]$ex.match } else { "exact" }
        $requireAlive = $false
        if ($null -ne $ex.require_alive) { $requireAlive = [bool]$ex.require_alive }
        $bootSec = $BootSeconds
        if ($null -ne $ex.boot_seconds) { $bootSec = [int]$ex.boot_seconds }

        $r = [ordered]@{
            id = $id; title = [string]$ex.title; file = [string]$ex.file; mode = $mode
            expect = $expect; match = $matchMode; build_exit = -1; boot_seconds = $bootSec
            serial_text = ""; serial_bytes = 0; alive = $false; pass = $false; status = "PENDING"
            elapsed_build_s = 0; error = ""
        }

        if ($blocked) {
            $r.status = "ENV_BLOCKED"
            $r.error = $blockedReason
            $blockedCount += 1
            $results += [pscustomobject]$r
            Write-Host ("[BLOCKED] {0}: {1}" -f $id, $blockedReason)
            continue
        }
        if (-not (Test-Path $src)) {
            $r.status = "FAIL"; $r.error = "source not found: $src"
            $failed += 1; $results += [pscustomobject]$r
            Write-Host ("[FAIL] {0}: source not found" -f $id)
            continue
        }
        if ($modeFlag -eq "") {
            $r.status = "FAIL"; $r.error = "unknown mode: $mode"
            $failed += 1; $results += [pscustomobject]$r
            Write-Host ("[FAIL] {0}: unknown mode {1}" -f $id, $mode)
            continue
        }

        # 1) build image with existing lanc
        $sw = [System.Diagnostics.Stopwatch]::StartNew()
        $buildOut = (& $lancPath $modeFlag -o $elf $src 2>&1 | Out-String).Trim()
        $buildExit = $LASTEXITCODE
        $sw.Stop()
        $r.build_exit = $buildExit
        $r.elapsed_build_s = [math]::Round($sw.Elapsed.TotalSeconds, 2)
        if ($buildExit -ne 0 -or -not (Test-Path $elf)) {
            $r.status = "FAIL"; $r.error = "build failed (exit $buildExit): " + ($buildOut -replace "\r?\n", " | ")
            $failed += 1; $results += [pscustomobject]$r
            Write-Host ("[FAIL] {0}: build exit {1}: {2}" -f $id, $buildExit, $r.error.Substring(0, [Math]::Min(160, $r.error.Length)))
            continue
        }

        # 2) boot QEMU headless; capture serial
        Remove-Item $serial -ErrorAction SilentlyContinue
        $qargs = @("-kernel", ('"' + $elf + '"'), "-m", "128", "-serial", ('"file:' + $serial + '"'), "-display", "none", "-no-reboot")
        $proc = $null
        try {
            $proc = Start-Process -FilePath $qemuPath -ArgumentList $qargs -PassThru -WindowStyle Hidden
            Start-Sleep -Seconds $bootSec
            $alive = $false
            if ($null -ne $proc) { $alive = -not $proc.HasExited }
            $r.alive = $alive
            if ($null -ne $proc -and -not $proc.HasExited) {
                try { $proc.Kill() } catch { }
                try { [void]$proc.WaitForExit(5000) } catch { }
            }
        } catch {
            $r.error = "qemu start failed: " + $_.Exception.Message
        } finally {
            if ($null -ne $proc -and -not $proc.HasExited) { try { $proc.Kill() } catch { } }
        }

        $text = ""
        if (Test-Path $serial) {
            $bytes = [System.IO.File]::ReadAllBytes($serial)
            $r.serial_bytes = $bytes.Count
            $text = [System.Text.Encoding]::ASCII.GetString($bytes)
        }
        $r.serial_text = $text
        $matched = $false
        if ($matchMode -eq "prefix") { $matched = $text.StartsWith($expect) }
        elseif ($matchMode -eq "contains") { $matched = ($text.IndexOf($expect) -ge 0) }
        else { $matched = ($text -eq $expect) }
        $shapeOk = $true; $shapeErr = ""
        if ($null -ne $ex.counts) {
            foreach ($p in $ex.counts.PSObject.Properties) {
                $n = ([regex]::Matches($text, [regex]::Escape([string]$p.Name))).Count
                if ($n -ne [int]$p.Value) { $shapeOk = $false; $shapeErr += "count($($p.Name))=$n(want $($p.Value)) " }
            }
        }
        if ($null -ne $ex.order) {
            $arr = @($ex.order)
            if ($arr.Count -ge 2) {
                $ia = $text.IndexOf([string]$arr[0]); $ib = $text.IndexOf([string]$arr[1])
                if ($ia -lt 0 -or $ib -lt 0 -or $ia -ge $ib) { $shapeOk = $false; $shapeErr += "order($($arr[0])->$($arr[1])) failed " }
            }
        }
        $aliveOk = (-not $requireAlive) -or $r.alive
        if ($matched -and $shapeOk -and $aliveOk -and $r.error -eq "") {
            $r.pass = $true; $r.status = "PASS"; $passed += 1
            Write-Host ("[PASS] {0,-10} {1,-12} build={2}s boot={3}s serial=`"{4}`" alive={5}" -f $id, $mode, $r.elapsed_build_s, $bootSec, $text, $r.alive)
        } else {
            $r.pass = $false; $r.status = "FAIL"; $failed += 1
            if ($r.error -eq "") {
                if (-not $matched) { $r.error = "serial mismatch: expected $matchMode '$expect', got '$text'" }
                elseif (-not $shapeOk) { $r.error = "shape check failed: $shapeErr (serial '$text')" }
                elseif (-not $aliveOk) { $r.error = "QEMU exited before check (triple fault?); serial '$text'" }
            }
            Write-Host ("[FAIL] {0,-10} {1,-12} serial=`"{2}`" alive={3} err={4}" -f $id, $mode, $text, $r.alive, $r.error)
        }
        $results += [pscustomobject]$r
    }

    # ---- new_flow: lanc new -> replace src/main.man -> lanc build --freestanding -> QEMU ----
    $newFlowResult = $null
    if (-not $SkipNewFlow -and -not $blocked -and $null -ne $manifest.new_flow) {
        $nf = $manifest.new_flow
        $nfId = [string]$nf.id
        $nfName = [string]$nf.name
        $nfExpect = [string]$nf.expect
        $nfMatch = if ($nf.match) { [string]$nf.match } else { "exact" }
        $nfBoot = if ($null -ne $nf.boot_seconds) { [int]$nf.boot_seconds } else { $BootSeconds }
        $nfBase = Join-Path $examplesDir ([string]$nf.base_example)
        $nfDir = Join-Path $workRoot "newflow"
        New-Item -ItemType Directory -Force -Path $nfDir | Out-Null
        $r = [ordered]@{
            id = $nfId; title = [string]$nf.title; file = ("(lanc new " + $nfName + ")"); mode = "new+build"
            expect = $nfExpect; match = $nfMatch; build_exit = -1; boot_seconds = $nfBoot
            serial_text = ""; serial_bytes = 0; alive = $false; pass = $false; status = "PENDING"
            elapsed_build_s = 0; error = ""
        }
        $prevLoc = (Get-Location).Path
        $nfText = ""
        try {
            Set-Location $nfDir
            $newOut = (& $lancPath new $nfName 2>&1 | Out-String).Trim()
            $newExit = $LASTEXITCODE
            if ($newExit -ne 0 -or -not (Test-Path (Join-Path $nfName "src\main.man"))) {
                throw "lanc new failed (exit $newExit): $newOut"
            }
            Copy-Item $nfBase (Join-Path $nfName "src\main.man") -Force
            Set-Location (Join-Path $nfDir $nfName)
            $sw = [System.Diagnostics.Stopwatch]::StartNew()
            $bOut = (& $lancPath build --freestanding 2>&1 | Out-String).Trim()
            $bExit = $LASTEXITCODE
            $sw.Stop()
            $r.build_exit = $bExit
            $r.elapsed_build_s = [math]::Round($sw.Elapsed.TotalSeconds, 2)
            if ($bExit -ne 0) { throw "lanc build --freestanding failed (exit $bExit): $bOut" }
            $elf = Get-ChildItem "target" -Filter "*.elf" -ErrorAction SilentlyContinue | Select-Object -First 1
            if ($null -eq $elf) { throw "no target/*.elf after lanc build --freestanding" }
            $serial = Join-Path $nfDir "newflow.serial.txt"
            Remove-Item $serial -ErrorAction SilentlyContinue
            $qargs = @("-kernel", ('"' + $elf.FullName + '"'), "-m", "128", "-serial", ('"file:' + $serial + '"'), "-display", "none", "-no-reboot")
            $proc = Start-Process -FilePath $qemuPath -ArgumentList $qargs -PassThru -WindowStyle Hidden
            Start-Sleep -Seconds $nfBoot
            $r.alive = -not $proc.HasExited
            if ($r.alive) {
                try { $proc.Kill() } catch { }
                try { [void]$proc.WaitForExit(5000) } catch { }
            }
            if (Test-Path $serial) {
                $bytes = [System.IO.File]::ReadAllBytes($serial)
                $r.serial_bytes = $bytes.Count
                $nfText = [System.Text.Encoding]::ASCII.GetString($bytes)
                $r.serial_text = $nfText
            }
        } catch {
            $r.error = $_.Exception.Message
        } finally {
            Set-Location $prevLoc
        }
        $nfMatched = $false
        if ($nfMatch -eq "prefix") { $nfMatched = $nfText.StartsWith($nfExpect) }
        elseif ($nfMatch -eq "contains") { $nfMatched = ($nfText.IndexOf($nfExpect) -ge 0) }
        else { $nfMatched = ($nfText -eq $nfExpect) }
        if ($r.error -eq "" -and $nfMatched -and $r.alive) {
            $r.pass = $true; $r.status = "PASS"; $passed += 1
            Write-Host ("[PASS] {0,-10} {1,-12} build={2}s boot={3}s serial=`"{4}`" alive={5}" -f $nfId, "new+build", $r.elapsed_build_s, $nfBoot, $nfText, $r.alive)
        } else {
            $r.pass = $false; $r.status = "FAIL"; $failed += 1
            if ($r.error -eq "") { $r.error = "new_flow check failed: expect '$nfExpect', serial '$nfText', alive=$($r.alive)" }
            Write-Host ("[FAIL] {0,-10} {1,-12} serial=`"{2}`" err={3}" -f $nfId, "new+build", $nfText, $r.error)
        }
        $results += [pscustomobject]$r
        $newFlowResult = $r
    }
} finally {
    if (-not $KeepTemp) { Remove-Item -Recurse -Force $workRoot -ErrorAction SilentlyContinue }
}

$total = $results.Count
$nfStatus = if ($null -ne $newFlowResult) { $newFlowResult.status } else { "SKIP" }
$summary = [ordered]@{ total = $total; examples = ($total - $(if ($null -ne $newFlowResult) { 1 } else { 0 })); passed = $passed; failed = $failed; blocked = $blockedCount; new_flow = $nfStatus }

Write-Host ""
Write-Host ("== manual-qemu-verify: total={0} passed={1} failed={2} blocked={3} new_flow={4} ==" -f $total, $passed, $failed, $blockedCount, $nfStatus)
if ($blocked) { Write-Host ("ENV_BLOCKED: " + $blockedReason) }

$exitCode = 0
if ($blockedCount -gt 0) { $exitCode = if ($FailOnBlocked) { 1 } else { 2 } }
elseif ($failed -gt 0) { $exitCode = 1 }

if ($OutDir) {
    $dir = if ([IO.Path]::IsPathRooted($OutDir)) { $OutDir } else { Join-Path $Root $OutDir }
    if (-not (Test-Path $dir)) { [void](New-Item -ItemType Directory -Force -Path $dir) }
    $obj = [ordered]@{
        kind = "man-manual-qemu-verify/1"
        generated_at = (Get-Date).ToString("o")
        git_head = $gitHead
        root = $Root
        manifest = "docs/manual/examples/qemu/examples.json"
        scope = "GL-05 QEMU examples (UART / inline asm / Cap MMIO / interrupt / ring3 UART driver) + lanc new -> lanc build --freestanding -> QEMU flow; built with existing lanc, booted on qemu-system-x86_64; QEMU target only, NOT real hardware/clean VM/Linux/arm64; no cargo/check/network; not a Gate-L/GL-05 pass declaration"
        lanc = $lancPath
        lanc_mtime = $lancMtime
        qemu = $qemuPath
        qemu_version = $qemuVersion
        boot_seconds = $BootSeconds
        examples = $results
        new_flow = $newFlowResult
        summary = $summary
        env_boundaries = [ordered]@{
            verified_here = "x86_64 freestanding images under QEMU (serial COM1): 5 examples (uart/asm/cap_mmio/interrupt/user_uart) + lanc new -> lanc build --freestanding -> QEMU new_flow"
            env_blocked = @(
                "real x86_64 hardware / UEFI (no board/serial hardware attached)",
                "clean Windows VM",
                "Linux host (no WSL/Docker/Linux VM locally; CI Linux full is a separate track)",
                "arm64 / RISC-V targets, Fedora/RHEL, offline, rollback/upgrade"
            )
            not_claimed = @(
                "Gate-L passed", "GL-05 closed", "read-only docs can write code", "QEMU == real hardware",
                "page tables / MMIO mapping / validate / IOMMU (GAP-07 remaining)",
                "interrupts / timers / UART driver in user mode"
            )
        }
        exit_code = $exitCode
    }
    $jsonPath = Join-Path $dir ($Label + ".json")
    [IO.File]::WriteAllText($jsonPath, ($obj | ConvertTo-Json -Depth 10), (New-Object Text.UTF8Encoding($false)))
    Write-Host ("WROTE " + $jsonPath)
}

exit $exitCode
