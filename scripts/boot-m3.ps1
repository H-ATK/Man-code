# M3: build one bootable x86_64 image whose kernel is written in Man.
#
#   1. lanc      -> kernel64.elf   (Man, x86_64, linked at 0x200000)
#   2. objcopy   -> kernel64.bin   (flat blob, no ELF header)
#   3. clang     -> loader.o       (32-bit loader, .incbin kernel64.bin)
#   4. ld.lld    -> loader.elf     (ELF32 + multiboot1 header + embedded blob)
#   5. qemu      -> serial bytes   (expects "BLM")
#
# Why the two-step dance: QEMU's multiboot loader only accepts ELFCLASS32, so
# the 64-bit image can only be entered from 32-bit code that switches to long
# mode itself. See docs/l5b/boot-x86_64-design.md.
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

# The Man kernel and loader.ld must agree on this address: the loader jumps to
# the blob's link address, so a mismatch boots into garbage.
$KernelBaseHex = '0x200000'

function Find-Tool([string]$name, [string[]]$extra) {
    $cmd = Get-Command $name -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    foreach ($p in $extra) {
        if ($p -and (Test-Path $p)) { return $p }
    }
    throw "tool not found: $name (put it on PATH, see AGENTS.md environment section)"
}

function Invoke-Step([string]$what, [scriptblock]$body) {
    Write-Host "== $what =="
    & $body
    if ($LASTEXITCODE -ne 0) {
        throw "$what failed (exit code $LASTEXITCODE)"
    }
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

$clang = Find-Tool 'clang' @()
$lld = Find-Tool 'ld.lld' @()
$objcopy = Find-Tool 'llvm-objcopy' @()
$readelf = Find-Tool 'llvm-readelf' @()
$qemu = $null
if ($Run -gt 0) {
    $qemu = Find-Tool 'qemu-system-x86_64' @(
        'C:\Program Files\qemu\qemu-system-x86_64.exe',
        'C:\Program Files (x86)\qemu\qemu-system-x86_64.exe'
    )
}

New-Item -ItemType Directory -Force -Path $WorkDir | Out-Null
$kernelElf = Join-Path $WorkDir 'kernel64.elf'
$kernelBin = Join-Path $WorkDir 'kernel64.bin'
$loaderElf = Join-Path $WorkDir 'loader.elf'

# 1. Man kernel, linked at 2 MiB so it cannot collide with the 32-bit loader
#    that QEMU loads at 1 MiB.
Invoke-Step 'Man kernel -> kernel64.elf' {
    & $Lanc --freestanding --image-base $KernelBaseHex -O2 -o $kernelElf (Join-Path $Root 'boot\kernel64.man')
}

# 2. ELF64 -> flat binary. objcopy drops .bss (NOBITS); the kernel's own
#    `_start` stub zeroes it, so the blob does not need to carry it.
Invoke-Step 'ELF -> flat blob' {
    & $objcopy -O binary $kernelElf $kernelBin
}

# 3. Assemble the loader in the work dir, with the blob beside it: `.incbin`
#    is resolved at assembly time, relative to the current directory.
Copy-Item (Join-Path $Root 'boot\loader.s') (Join-Path $WorkDir 'loader.s') -Force
Copy-Item (Join-Path $Root 'boot\loader.ld') (Join-Path $WorkDir 'loader.ld') -Force
Push-Location $WorkDir
try {
    Invoke-Step 'loader.s -> loader.o' {
        & $clang -target i386-unknown-none -mno-sse -c loader.s -o loader.o
    }
    Invoke-Step 'loader.o -> loader.elf' {
        & $lld -T loader.ld -o loader.elf loader.o
    }
}
finally {
    Pop-Location
}

$binSize = (Get-Item $kernelBin).Length
$elfSize = (Get-Item $loaderElf).Length
Write-Host ""
Write-Host ("kernel64.elf : {0} bytes" -f (Get-Item $kernelElf).Length)
Write-Host ("kernel64.bin : {0} bytes" -f $binSize)
Write-Host ("loader.elf   : {0} bytes" -f $elfSize)

# Structural check: .kernel must sit exactly at the kernel's link address.
# A mismatch here is the classic "jumped into garbage" failure, and QEMU
# would only show it as a silent hang.
$sections = & $readelf -S -W $loaderElf
$kernelLine = $sections | Where-Object { $_ -match '\.kernel\b' }
if (-not $kernelLine) {
    throw "loader.elf has no .kernel section: .incbin / loader.ld did not take effect"
}
Write-Host ("  .kernel      : " + $kernelLine.Trim())

$entry = (& $readelf -h $kernelElf) | Where-Object { $_ -match 'Entry point address' }
Write-Host ("  kernel entry : " + $entry.Trim())

# The loader jumps to the blob start, NOT to the ELF entry. So the entry must
# BE the blob start: entry == image base. Anything else (an orphan section
# squeezed in front of .text) boots into garbage and looks like a silent hang.
$entryHex = ($entry -split ':')[-1].Trim()
if ([Convert]::ToInt64($entryHex, 16) -ne [Convert]::ToInt64($KernelBaseHex, 16)) {
    throw "kernel entry $entryHex != image base $KernelBaseHex : the loader would jump into garbage"
}

Write-Host ""
Write-Host "bootable image: $loaderElf"

if ($Run -le 0) {
    Write-Host "next: scripts\boot-m3.ps1 -Run 4   (expects BLM on the serial port)"
    exit 0
}

$serial = Join-Path $WorkDir 'serial.txt'
Remove-Item $serial -ErrorAction SilentlyContinue
$qemuArgs = @(
    '-kernel', ('"' + $loaderElf + '"'),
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
