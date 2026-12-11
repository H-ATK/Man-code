# Boot the Man kernel in QEMU and check the serial port says exactly "BLM".
#
# Since M4 the whole pipeline lives in the compiler:
#
#   lanc --boot-image -o image.elf kernel.man
#
#   lanc: Man source -> IR -> 64-bit kernel linked at 0x200000
#         -> objcopy blob -> 32-bit loader (.incbin) -> ld.lld -> ELF32 image
#
# This script is only a human-facing convenience: build, run QEMU for a few
# seconds, assert BLM. The same thing is covered by `cargo test -p lanc --test boot`.
#
# Usage:
#   scripts\boot-m3.ps1                # build only
#   scripts\boot-m3.ps1 -Run 4         # build, then boot in QEMU for 4 seconds
#   scripts\boot-m3.ps1 -Lanc path\to\lanc.exe
#
# This file is intentionally ASCII-only: Windows PowerShell 5.1 reads .ps1 as
# ANSI unless it carries a UTF-8 BOM (same reason as scripts\check.ps1).

[CmdletBinding()]
param(
    [string]$Lanc,
    [string]$WorkDir = (Join-Path $env:TEMP 'lanc-boot-m3'),
    [int]$Run = 0
)

$ErrorActionPreference = 'Stop'
$Root = Split-Path -Parent $PSScriptRoot

function Find-Tool([string]$name, [string[]]$extra) {
    $cmd = Get-Command $name -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    foreach ($p in $extra) {
        if ($p -and (Test-Path $p)) { return $p }
    }
    throw "tool not found: $name (put it on PATH, see AGENTS.md environment section)"
}

if (-not $Lanc) {
    $candidate = Join-Path $Root 'target\debug\lanc.exe'
    if (Test-Path $candidate) {
        $Lanc = $candidate
    }
    else {
        $cmd = Get-Command lanc -ErrorAction SilentlyContinue
        if ($cmd) { $Lanc = $cmd.Source }
    }
}
if (-not $Lanc -or -not (Test-Path $Lanc)) {
    throw "lanc not found: run 'cargo build -p lanc' first, or pass -Lanc <path>"
}

New-Item -ItemType Directory -Force -Path $WorkDir | Out-Null
$image = Join-Path $WorkDir 'kernel.elf'
$source = Join-Path $Root 'boot\kernel64.man'

Write-Host "== lanc --boot-image =="
& $Lanc --boot-image -o $image $source
if ($LASTEXITCODE -ne 0) {
    throw "lanc --boot-image failed (exit code $LASTEXITCODE)"
}

$readelf = Find-Tool 'llvm-readelf' @()
Write-Host ""
Write-Host ("image: {0} bytes" -f (Get-Item $image).Length)
(& $readelf -h $image) | Where-Object { $_ -match 'Class|Entry point' } | ForEach-Object { Write-Host ("  " + $_.Trim()) }
(& $readelf -S -W $image) | Where-Object { $_ -match '\.kernel\b' } | ForEach-Object { Write-Host ("  " + $_.Trim()) }

if ($Run -le 0) {
    Write-Host "next: scripts\boot-m3.ps1 -Run 4   (expects BLM on the serial port)"
    exit 0
}

$qemu = Find-Tool 'qemu-system-x86_64' @(
    'C:\Program Files\qemu\qemu-system-x86_64.exe',
    'C:\Program Files (x86)\qemu\qemu-system-x86_64.exe'
)
$serial = Join-Path $WorkDir 'serial.txt'
Remove-Item $serial -ErrorAction SilentlyContinue
$qemuArgs = @(
    '-kernel', ('"' + $image + '"'),
    '-m', '128',
    '-serial', ('"file:' + $serial + '"'),
    '-display', 'none',
    '-no-reboot'
)
$proc = Start-Process -FilePath $qemu -ArgumentList $qemuArgs -PassThru
Start-Sleep -Seconds $Run
if (-not $proc.HasExited) {
    $proc.Kill()
    $proc.WaitForExit()
}

$bytes = @()
if (Test-Path $serial) {
    $bytes = [System.IO.File]::ReadAllBytes($serial)
}
$text = -join ($bytes | ForEach-Object { [char]$_ })
Write-Host ("serial: {0} byte(s) = {1}" -f $bytes.Count, $text)

if ($text -ne 'BLM') {
    Write-Host "FAILED: expected BLM (B from 32-bit, L from long mode, M from the Man kernel)"
    exit 1
}
Write-Host "OK: BLM"
exit 0
